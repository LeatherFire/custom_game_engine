//! macOS MetalFX Frame Interpolation (Frame Generation).
//!
//! Uses Apple's `MTLFXFrameInterpolator` (macOS 26+) dynamically loaded at
//! runtime so older macOS versions gracefully report unsupported without
//! changing `Cargo.toml`, `Cargo.lock`, or non-macOS / WebGPU builds.

use crate::pipeline::{VELOCITY, bind};
use glam::Mat4;
use std::{
    ffi::{CStr, c_char, c_int, c_void},
    ptr::null_mut,
    sync::OnceLock,
    time::Instant,
};
use wgpu::{self as gpu, BindingResource, TextureFormat, TextureUsages, TextureView};

/// Minimum viewport dimension accepted before initializing `MTLFXFrameInterpolator`.
/// MetalFX allocates downsampled internal pyramids and aborts on tiny dimensions.
const MIN_DIM: u32 = 128;

const RTLD_LAZY: c_int = 0x1;

// Metal pixel format constants (from `<Metal/MTLPixelFormat.h>`).
const MTL_PIXEL_FORMAT_RG16_FLOAT: usize = 65;
const MTL_PIXEL_FORMAT_RGBA8_UNORM: usize = 70;
const MTL_PIXEL_FORMAT_RGBA8_UNORM_SRGB: usize = 71;
const MTL_PIXEL_FORMAT_BGRA8_UNORM: usize = 80;
const MTL_PIXEL_FORMAT_BGRA8_UNORM_SRGB: usize = 81;
const MTL_PIXEL_FORMAT_RGBA16_FLOAT: usize = 115;
const MTL_PIXEL_FORMAT_DEPTH32_FLOAT: usize = 252;

const MOTION_WGSL: &str = r#"
struct Uniforms {
    sky_to_previous: mat4x4<f32>,
};
struct Pixel {
    @builtin(position) coord: vec4f,
    @location(0) uv: vec2f,
};
@group(0) @binding(0) var<uniform> params: Uniforms;
@group(0) @binding(1) var depth_tex: texture_depth_2d;
@group(0) @binding(2) var vel_tex: texture_2d<f32>;

@vertex
fn fullscreen(@builtin(vertex_index) index: u32) -> Pixel {
    let xy = vec2f(f32((index << 1u) & 2u), f32(index & 2u));
    var out: Pixel;
    out.coord = vec4f(xy * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    out.uv = xy;
    return out;
}

@fragment
fn complete_motion(pixel: Pixel) -> @location(0) vec2f {
    let xy = vec2i(pixel.coord.xy);
    let depth = textureLoad(depth_tex, xy, 0);
    if (depth > 0.0) {
        return textureLoad(vel_tex, xy, 0).xy;
    }
    let h = params.sky_to_previous * vec4f(pixel.uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    if (h.w <= 0.0) {
        return vec2f(0.0);
    }
    let prev_uv = h.xy / h.w * vec2f(0.5, -0.5) + 0.5;
    return pixel.uv - prev_uv;
}
"#;

const BLIT_WGSL: &str = r#"
struct Pixel {
    @builtin(position) coord: vec4f,
    @location(0) uv: vec2f,
};
@group(0) @binding(0) var src_tex: texture_2d<f32>;

@vertex
fn fullscreen(@builtin(vertex_index) index: u32) -> Pixel {
    let xy = vec2f(f32((index << 1u) & 2u), f32(index & 2u));
    var out: Pixel;
    out.coord = vec4f(xy * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    out.uv = xy;
    return out;
}

@fragment
fn blit(pixel: Pixel) -> @location(0) vec4f {
    let size = vec2i(textureDimensions(src_tex));
    let at = clamp(vec2i(pixel.uv * vec2f(size)), vec2i(0), size - vec2i(1));
    return textureLoad(src_tex, at, 0);
}
"#;

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn objc_msgSend();
    fn objc_release(obj: *mut c_void);
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

struct AutoreleasePool(*mut c_void);
impl AutoreleasePool {
    fn new() -> Self {
        // SAFETY: Standard Objective-C autorelease pool push paired with pop on Drop.
        Self(unsafe { objc_autoreleasePoolPush() })
    }
}
impl Drop for AutoreleasePool {
    fn drop(&mut self) {
        // SAFETY: Paired with `objc_autoreleasePoolPush` in `AutoreleasePool::new`.
        unsafe { objc_autoreleasePoolPop(self.0) };
    }
}

struct ObjPtr(*mut c_void);
// SAFETY: Owned Objective-C MetalFX interpolator is only accessed via `&mut self`
// on the renderer thread and never shared concurrently across threads.
unsafe impl Send for ObjPtr {}

impl ObjPtr {
    fn raw(&self) -> *mut c_void {
        self.0
    }
}
impl Drop for ObjPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `ObjPtr` owns a +1 retained Objective-C object.
            unsafe { objc_release(self.0) };
            self.0 = null_mut();
        }
    }
}

#[inline]
unsafe fn sel(name: &CStr) -> *mut c_void {
    unsafe { sel_registerName(name.as_ptr()) }
}

// On ARM64 macOS, `objc_msgSend` MUST be invoked via a function pointer with
// the exact ABI signature of the Objective-C method.
#[inline]
unsafe fn msg_ptr_0(obj: *mut c_void, selector: &CStr) -> *mut c_void {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector))
    }
}

#[inline]
unsafe fn msg_ptr_1(obj: *mut c_void, selector: &CStr, a: *mut c_void) -> *mut c_void {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector), a)
    }
}

// objc/objc.h uses C bool on Apple Silicon and signed char on Intel Macs.
#[cfg(target_arch = "aarch64")]
type ObjcBool = bool;
#[cfg(not(target_arch = "aarch64"))]
type ObjcBool = i8;

#[inline]
unsafe fn msg_bool_1_ptr(obj: *mut c_void, selector: &CStr, a: *mut c_void) -> bool {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> ObjcBool =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector), a) != ObjcBool::from(false)
    }
}

#[inline]
unsafe fn msg_void_0(obj: *mut c_void, selector: &CStr) {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector));
    }
}

#[inline]
unsafe fn msg_void_1_ptr(obj: *mut c_void, selector: &CStr, a: *mut c_void) {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector), a);
    }
}

#[inline]
unsafe fn msg_void_1_usize(obj: *mut c_void, selector: &CStr, a: usize) {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector), a);
    }
}

#[inline]
unsafe fn msg_void_1_f32(obj: *mut c_void, selector: &CStr, a: f32) {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, f32) =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector), a);
    }
}

#[inline]
unsafe fn msg_void_1_bool(obj: *mut c_void, selector: &CStr, a: bool) {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, ObjcBool) =
            std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(selector), ObjcBool::from(a));
    }
}

fn descriptor_class() -> *mut c_void {
    static CLASS: OnceLock<usize> = OnceLock::new();
    let addr = *CLASS.get_or_init(|| {
        // SAFETY: Dynamically loads the system MetalFX framework if present.
        // Never fails process startup on older macOS releases.
        unsafe {
            let _ = dlopen(
                c"/System/Library/Frameworks/MetalFX.framework/MetalFX".as_ptr(),
                RTLD_LAZY,
            );
            objc_getClass(c"MTLFXFrameInterpolatorDescriptor".as_ptr()) as usize
        }
    });
    addr as *mut c_void
}

fn mtl_pixel_format(format: TextureFormat) -> Option<usize> {
    match format {
        TextureFormat::Rgba8Unorm => Some(MTL_PIXEL_FORMAT_RGBA8_UNORM),
        TextureFormat::Rgba8UnormSrgb => Some(MTL_PIXEL_FORMAT_RGBA8_UNORM_SRGB),
        TextureFormat::Bgra8Unorm => Some(MTL_PIXEL_FORMAT_BGRA8_UNORM),
        TextureFormat::Bgra8UnormSrgb => Some(MTL_PIXEL_FORMAT_BGRA8_UNORM_SRGB),
        TextureFormat::Rgba16Float => Some(MTL_PIXEL_FORMAT_RGBA16_FLOAT),
        _ => None,
    }
}

/// Extract the raw `id<MTLTexture>` pointer from a `wgpu::Texture`.
fn raw_mtl_texture(texture: &gpu::Texture) -> Option<*mut c_void> {
    // SAFETY: `wgpu::hal::metal::Texture::raw_handle()` returns `&metal::Texture`,
    // whose `Deref` target (`&metal::TextureRef`) is guaranteed by `foreign-types`
    // to have its reference address equal to the underlying `id<MTLTexture>` pointer.
    unsafe {
        let hal_tex = texture.as_hal::<gpu::hal::api::Metal>()?;
        let mtl_tex = hal_tex.raw_handle();
        let raw_ref: &_ = &**mtl_tex;
        Some((raw_ref as *const _ as *mut c_void).cast())
    }
}

/// Returns true if this Metal device and macOS version support `MTLFXFrameInterpolator`.
pub fn is_supported(device: &gpu::Device) -> bool {
    let cls = descriptor_class();
    if cls.is_null() {
        return false;
    }
    let _pool = AutoreleasePool::new();
    // SAFETY: `raw_device()` locks `metal::Device` whose deref address is `id<MTLDevice>`.
    unsafe {
        let Some(hal_dev) = device.as_hal::<gpu::hal::api::Metal>() else {
            return false;
        };
        let guard = hal_dev.raw_device().lock();
        let dev_ptr = (&**guard) as *const _ as *mut c_void;
        if dev_ptr.is_null() {
            return false;
        }
        msg_bool_1_ptr(cls, c"supportsDevice:", dev_ptr)
    }
}

fn create_interpolator(
    device: &gpu::Device,
    width: u32,
    height: u32,
    format: TextureFormat,
) -> Option<ObjPtr> {
    if width < MIN_DIM || height < MIN_DIM {
        return None;
    }
    let color_fmt = mtl_pixel_format(format)?;
    let cls = descriptor_class();
    if cls.is_null() {
        return None;
    }
    let _pool = AutoreleasePool::new();
    // SAFETY: Descriptor and interpolator creation follow standard Objective-C
    // ownership rules (`alloc`/`init` and `newFrameInterpolatorWithDevice:` return +1).
    unsafe {
        let hal_dev = device.as_hal::<gpu::hal::api::Metal>()?;
        let guard = hal_dev.raw_device().lock();
        let dev_ptr = (&**guard) as *const _ as *mut c_void;
        if dev_ptr.is_null() || !msg_bool_1_ptr(cls, c"supportsDevice:", dev_ptr) {
            return None;
        }
        let alloc = msg_ptr_0(cls, c"alloc");
        if alloc.is_null() {
            return None;
        }
        let desc = ObjPtr(msg_ptr_0(alloc, c"init"));
        if desc.raw().is_null() {
            return None;
        }
        msg_void_1_usize(desc.raw(), c"setColorTextureFormat:", color_fmt);
        msg_void_1_usize(desc.raw(), c"setOutputTextureFormat:", color_fmt);
        msg_void_1_usize(
            desc.raw(),
            c"setDepthTextureFormat:",
            MTL_PIXEL_FORMAT_DEPTH32_FLOAT,
        );
        msg_void_1_usize(
            desc.raw(),
            c"setMotionTextureFormat:",
            MTL_PIXEL_FORMAT_RG16_FLOAT,
        );
        msg_void_1_usize(desc.raw(), c"setInputWidth:", width as usize);
        msg_void_1_usize(desc.raw(), c"setInputHeight:", height as usize);
        msg_void_1_usize(desc.raw(), c"setOutputWidth:", width as usize);
        msg_void_1_usize(desc.raw(), c"setOutputHeight:", height as usize);

        let interp = msg_ptr_1(desc.raw(), c"newFrameInterpolatorWithDevice:", dev_ptr);
        if interp.is_null() {
            return None;
        }
        Some(ObjPtr(interp))
    }
}

pub struct FrameGen {
    interpolator: ObjPtr,
    width: u32,
    height: u32,
    format: TextureFormat,
    frames: [gpu::Texture; 2],
    frame_views: [TextureView; 2],
    interpolated: gpu::Texture,
    motion: gpu::Texture,
    motion_view: TextureView,
    motion_uniform: gpu::Buffer,
    motion_pipeline: gpu::RenderPipeline,
    motion_bind: Option<([TextureView; 2], gpu::BindGroup)>,
    blit_pipeline: gpu::RenderPipeline,
    blit_interp: gpu::BindGroup,
    blit_frames: [gpu::BindGroup; 2],
    curr: usize,
    // After a reset the first MetalFX output can still be the current color.
    // Feed two real frames before we start scheduling interpolation pairs.
    history: u8,
    pending_real: bool,
    last_render: Option<Instant>,
}

impl Drop for FrameGen {
    fn drop(&mut self) {
        // Clear retained texture slots on the Objective-C interpolator before release.
        let _pool = AutoreleasePool::new();
        let fi = self.interpolator.raw();
        if !fi.is_null() {
            // SAFETY: Valid `MTLFXFrameInterpolator` pointer cleared before drop.
            unsafe {
                msg_void_1_ptr(fi, c"setColorTexture:", null_mut());
                msg_void_1_ptr(fi, c"setPrevColorTexture:", null_mut());
                msg_void_1_ptr(fi, c"setDepthTexture:", null_mut());
                msg_void_1_ptr(fi, c"setMotionTexture:", null_mut());
                msg_void_1_ptr(fi, c"setOutputTexture:", null_mut());
            }
        }
    }
}

impl FrameGen {
    pub fn new(
        device: &gpu::Device,
        queue: &gpu::Queue,
        width: u32,
        height: u32,
        format: TextureFormat,
    ) -> Option<Self> {
        let interpolator = create_interpolator(device, width, height, format)?;
        let make_color = |label| {
            device.create_texture(&gpu::TextureDescriptor {
                label: Some(label),
                size: gpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: gpu::TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT
                    | TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_SRC
                    | TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let frames = [
            make_color("MetalFX FG real frame A"),
            make_color("MetalFX FG real frame B"),
        ];
        let frame_views = [
            frames[0].create_view(&Default::default()),
            frames[1].create_view(&Default::default()),
        ];
        let interpolated = make_color("MetalFX FG interpolated frame");
        let interpolated_view = interpolated.create_view(&Default::default());
        // Mark `interpolated` initialized in wgpu-core's lazy TextureInitTracker
        // once at creation. MetalFX writes into it through raw Metal HAL, so
        // without this one-time clear wgpu would zero-fill it right before the
        // first blit and flash black for one frame.
        {
            let mut encoder = device.create_command_encoder(&gpu::CommandEncoderDescriptor {
                label: Some("MetalFX FG init interpolated"),
            });
            encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                label: Some("MetalFX FG init interpolated"),
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: &interpolated_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
                        store: gpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            queue.submit([encoder.finish()]);
        }
        let motion = device.create_texture(&gpu::TextureDescriptor {
            label: Some("MetalFX FG motion"),
            size: gpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: gpu::TextureDimension::D2,
            format: VELOCITY,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let motion_view = motion.create_view(&Default::default());
        let motion_uniform = device.create_buffer(&gpu::BufferDescriptor {
            label: Some("MetalFX FG sky motion"),
            size: size_of::<[f32; 16]>() as u64,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let motion_module = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("MetalFX FG motion shader"),
            source: gpu::ShaderSource::Wgsl(MOTION_WGSL.into()),
        });
        let motion_pipeline = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label: Some("MetalFX FG motion"),
            layout: None,
            vertex: gpu::VertexState {
                module: &motion_module,
                entry_point: Some("fullscreen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(gpu::FragmentState {
                module: &motion_module,
                entry_point: Some("complete_motion"),
                compilation_options: Default::default(),
                targets: &[Some(gpu::ColorTargetState {
                    format: VELOCITY,
                    blend: None,
                    write_mask: gpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let blit_module = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("MetalFX FG blit shader"),
            source: gpu::ShaderSource::Wgsl(BLIT_WGSL.into()),
        });
        let blit_pipeline = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label: Some("MetalFX FG blit"),
            layout: None,
            vertex: gpu::VertexState {
                module: &blit_module,
                entry_point: Some("fullscreen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(gpu::FragmentState {
                module: &blit_module,
                entry_point: Some("blit"),
                compilation_options: Default::default(),
                targets: &[Some(gpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: gpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let blit_layout = blit_pipeline.get_bind_group_layout(0);
        let blit_interp = bind(
            device,
            &blit_layout,
            &[BindingResource::TextureView(&interpolated_view)],
        );
        let blit_frames = [
            bind(
                device,
                &blit_layout,
                &[BindingResource::TextureView(&frame_views[0])],
            ),
            bind(
                device,
                &blit_layout,
                &[BindingResource::TextureView(&frame_views[1])],
            ),
        ];

        Some(Self {
            interpolator,
            width,
            height,
            format,
            frames,
            frame_views,
            interpolated,
            motion,
            motion_view,
            motion_uniform,
            motion_pipeline,
            motion_bind: None,
            blit_pipeline,
            blit_interp,
            blit_frames,
            curr: 0,
            history: 0,
            pending_real: false,
            last_render: None,
        })
    }

    pub fn matches(&self, width: u32, height: u32, format: TextureFormat) -> bool {
        self.width == width && self.height == height && self.format == format
    }

    pub fn has_pending_real(&self) -> bool {
        self.pending_real
    }

    /// Discard any pending real frame without clearing history (e.g. after an
    /// interactive gizmo drag so the viewport reflects edits immediately).
    pub fn cancel_pending(&mut self) {
        if self.pending_real {
            self.pending_real = false;
            self.curr = 1 - self.curr;
        }
    }

    /// Reset temporal history completely (scene change, camera reset, mode switch).
    pub fn reset_history(&mut self) {
        self.history = 0;
        self.pending_real = false;
        self.last_render = None;
    }

    /// The offscreen color view that `Screen::draw` renders the real frame into.
    pub fn current_target_view(&self) -> &TextureView {
        &self.frame_views[self.curr]
    }

    /// Populate sky motion vectors into `self.motion` inside the main render encoder.
    pub fn encode_motion(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        encoder: &mut gpu::CommandEncoder,
        depth: &TextureView,
        velocity: &TextureView,
        sky_to_previous: Mat4,
    ) {
        let sources = [depth, velocity];
        let changed = self
            .motion_bind
            .as_ref()
            .is_none_or(|(cached, _)| cached.each_ref() != sources);
        if changed {
            let group = bind(
                device,
                &self.motion_pipeline.get_bind_group_layout(0),
                &[
                    self.motion_uniform.as_entire_binding(),
                    BindingResource::TextureView(depth),
                    BindingResource::TextureView(velocity),
                ],
            );
            self.motion_bind = Some(([depth.clone(), velocity.clone()], group));
        }
        queue.write_buffer(
            &self.motion_uniform,
            0,
            bytemuck::bytes_of(&sky_to_previous.to_cols_array()),
        );
        let group = &self.motion_bind.as_ref().unwrap().1;
        let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
            label: Some("MetalFX FG motion completion"),
            color_attachments: &[Some(gpu::RenderPassColorAttachment {
                view: &self.motion_view,
                depth_slice: None,
                resolve_target: None,
                ops: gpu::Operations {
                    load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
                    store: gpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.motion_pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Run `MTLFXFrameInterpolator` on wgpu's Metal command queue, then blit
    /// either the interpolated frame (normal sequence) or the real frame (on reset/cut)
    /// into `output` at `origin`.
    #[allow(clippy::too_many_arguments)]
    pub fn finish_real_frame(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        depth: &gpu::Texture,
        output: &TextureView,
        origin: [u32; 2],
        fov_degrees: f32,
        dt: f32,
        cut: bool,
    ) {
        let now = Instant::now();
        let wall_dt = self
            .last_render
            .replace(now)
            .map(|prev| (now - prev).as_secs_f32())
            .unwrap_or(dt);
        let delta_time = if dt > 1e-4 {
            dt.clamp(1. / 240., 0.25)
        } else {
            wall_dt.clamp(1. / 240., 0.25)
        };

        let reset = cut || self.history == 0;
        let ok = self.encode_metal_interpolator(queue, depth, fov_degrees, delta_time, reset);

        if ok && !reset && self.history == 2 {
            // Phase A: present the MetalFX-synthesized intermediate frame (N - 0.5)
            // now, and hold real frame N in `frames[self.curr]` for Phase B.
            self.blit(device, queue, output, origin, true);
            self.pending_real = true;
        } else {
            // First frame, scene cut, or fallback: present real frame N directly,
            // then advance slot so it becomes `prevColorTexture` on the next frame.
            self.blit(device, queue, output, origin, false);
            self.history = if !ok {
                0
            } else if reset {
                1
            } else {
                2
            };
            self.pending_real = false;
            self.curr = 1 - self.curr;
        }
    }

    /// Phase B: present the held real frame N directly without re-rendering 3D,
    /// then swap ping-pong buffers so real frame N becomes `prevColorTexture`.
    pub fn present_pending(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        output: &TextureView,
        origin: [u32; 2],
    ) -> bool {
        if !self.pending_real {
            return false;
        }
        self.blit(device, queue, output, origin, false);
        self.pending_real = false;
        self.curr = 1 - self.curr;
        true
    }

    fn encode_metal_interpolator(
        &mut self,
        queue: &gpu::Queue,
        depth: &gpu::Texture,
        fov_degrees: f32,
        delta_time: f32,
        reset: bool,
    ) -> bool {
        let Some(curr_tex) = raw_mtl_texture(&self.frames[self.curr]) else {
            return false;
        };
        let prev_idx = if reset { self.curr } else { 1 - self.curr };
        let Some(prev_tex) = raw_mtl_texture(&self.frames[prev_idx]) else {
            return false;
        };
        let Some(out_tex) = raw_mtl_texture(&self.interpolated) else {
            return false;
        };
        let Some(depth_tex) = raw_mtl_texture(depth) else {
            return false;
        };
        let Some(motion_tex) = raw_mtl_texture(&self.motion) else {
            return false;
        };

        let _pool = AutoreleasePool::new();
        // SAFETY: Submits one `MTLCommandBuffer` onto wgpu's own `MTLCommandQueue`
        // immediately after wgpu committed the real-frame render pass. FIFO queue
        // ordering + Metal private-texture hazard tracking synchronize reads/writes.
        unsafe {
            let Some(hal_queue) = queue.as_hal::<gpu::hal::api::Metal>() else {
                return false;
            };
            let raw_queue_guard = hal_queue.as_raw().lock();
            let raw_queue = (&**raw_queue_guard) as *const _ as *mut c_void;
            if raw_queue.is_null() {
                return false;
            }
            let cb = msg_ptr_0(raw_queue, c"commandBuffer");
            if cb.is_null() {
                return false;
            }

            let fi = self.interpolator.raw();
            msg_void_1_ptr(fi, c"setColorTexture:", curr_tex);
            msg_void_1_ptr(fi, c"setPrevColorTexture:", prev_tex);
            msg_void_1_ptr(fi, c"setDepthTexture:", depth_tex);
            msg_void_1_ptr(fi, c"setMotionTexture:", motion_tex);
            msg_void_1_ptr(fi, c"setOutputTexture:", out_tex);
            // Luma stores `current_uv - previous_uv`. MetalFX expects pixel delta
            // pointing from current pixel to previous pixel (`prev_px - curr_px`).
            msg_void_1_f32(fi, c"setMotionVectorScaleX:", -(self.width as f32));
            msg_void_1_f32(fi, c"setMotionVectorScaleY:", -(self.height as f32));
            msg_void_1_f32(fi, c"setDeltaTime:", delta_time);
            msg_void_1_f32(fi, c"setNearPlane:", 0.05);
            msg_void_1_f32(fi, c"setFarPlane:", 500.0);
            msg_void_1_f32(fi, c"setFieldOfView:", fov_degrees.clamp(5., 120.));
            msg_void_1_f32(
                fi,
                c"setAspectRatio:",
                self.width as f32 / self.height as f32,
            );
            msg_void_1_f32(fi, c"setJitterOffsetX:", 0.0);
            msg_void_1_f32(fi, c"setJitterOffsetY:", 0.0);
            msg_void_1_bool(fi, c"setDepthReversed:", true);
            msg_void_1_bool(fi, c"setShouldResetHistory:", reset);

            msg_void_1_ptr(fi, c"encodeToCommandBuffer:", cb);
            msg_void_0(cb, c"commit");
            true
        }
    }

    fn blit(
        &self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        output: &TextureView,
        origin: [u32; 2],
        use_interpolated: bool,
    ) {
        let group = if use_interpolated {
            &self.blit_interp
        } else {
            &self.blit_frames[self.curr]
        };
        let mut encoder = device.create_command_encoder(&gpu::CommandEncoderDescriptor {
            label: Some(if use_interpolated {
                "MetalFX FG present interpolated"
            } else {
                "MetalFX FG present real"
            }),
        });
        {
            let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                label: Some("MetalFX FG blit"),
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: output,
                    depth_slice: None,
                    resolve_target: None,
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
                        store: gpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.blit_pipeline);
            pass.set_bind_group(0, group, &[]);
            let surface = output.texture().size();
            if surface.width != self.width || surface.height != self.height {
                let x = origin[0].min(surface.width.saturating_sub(self.width));
                let y = origin[1].min(surface.height.saturating_sub(self.height));
                pass.set_viewport(
                    x as f32,
                    y as f32,
                    self.width as f32,
                    self.height as f32,
                    0.,
                    1.,
                );
                pass.set_scissor_rect(x, y, self.width, self.height);
            }
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgsl_validates_with_webgpu_baseline() {
        for code in [MOTION_WGSL, BLIT_WGSL] {
            let shader = naga::front::wgsl::parse_str(code)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(code)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&shader)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(code)));
        }
    }

    #[test]
    fn metalfx_interpolates_moving_scene_and_toggles_cleanly() {
        let instance = gpu::Instance::new(&gpu::InstanceDescriptor {
            backends: gpu::Backends::METAL,
            ..Default::default()
        });
        let (width, height) = (320, 180);
        let mut engine = pollster::block_on(crate::Engine::new(&instance, None, width, height))
            .expect("Metal engine");
        if !engine.frame_generation_supported() {
            engine.set_frame_generation(true);
            assert!(!engine.frame_generation());
            assert!(!engine.has_pending_generated_frame());
            eprintln!("MetalFX frame interpolation unsupported, checked fallback only");
            return;
        }
        assert!(!engine.frame_generation());

        let target = engine.device.create_texture(&gpu::TextureDescriptor {
            label: Some("FG test output"),
            size: gpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: gpu::TextureDimension::D2,
            format: engine.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());

        let read_pixels = |engine: &crate::Engine| -> Vec<u8> {
            let row_bytes = (width * 4).next_multiple_of(256);
            let staging = engine.device.create_buffer(&gpu::BufferDescriptor {
                label: None,
                size: u64::from(row_bytes * height),
                usage: gpu::BufferUsages::COPY_DST | gpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = engine.device.create_command_encoder(&Default::default());
            enc.copy_texture_to_buffer(
                target.as_image_copy(),
                gpu::TexelCopyBufferInfo {
                    buffer: &staging,
                    layout: gpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row_bytes),
                        rows_per_image: Some(height),
                    },
                },
                target.size(),
            );
            engine.queue.submit([enc.finish()]);
            let slice = staging.slice(..);
            slice.map_async(gpu::MapMode::Read, |_| {});
            engine.device.poll(gpu::PollType::Wait).unwrap();
            let mapped = slice.get_mapped_range();
            let mut out = Vec::with_capacity((width * height * 4) as usize);
            for y in 0..height as usize {
                let start = y * row_bytes as usize;
                out.extend_from_slice(&mapped[start..start + (width * 4) as usize]);
            }
            drop(mapped);
            staging.unmap();
            out
        };

        // Build a simple cube + sphere + ground + sun scene and smoothly orbit the camera.
        let mut cmd = crate::game::Commands::default();
        cmd.reset();
        cmd.camera([0., 1.8, 5.5], [0., 0.9, 0.], 45.);
        cmd.spawn(crate::game::Object::ground());
        cmd.spawn(
            crate::game::Object::cube()
                .at([-1.2, 0.9, 0.])
                .size([1.8; 3]),
        );
        cmd.spawn(
            crate::game::Object::sphere()
                .at([1.2, 0.9, 0.])
                .size([1.8; 3]),
        );
        engine.apply_commands(&mut cmd).unwrap();

        engine.set_frame_generation(true);
        assert!(engine.frame_generation());

        // Reset + prime. Neither warm-up frame may be submitted twice.
        engine
            .render(&view, &[], [0., 0., 0., 0.06], 1. / 60.)
            .unwrap();
        assert!(!engine.has_pending_generated_frame());
        engine
            .render(&view, &[], [0., 0., 0., 0.06], 1. / 60.)
            .unwrap();
        assert!(!engine.has_pending_generated_frame());

        // Subsequent moving frames alternate Phase A (interpolated) -> Phase B (real).
        let mut prev_real = read_pixels(&engine);
        let mut saw_distinct_interp = false;
        for step in 0..6 {
            engine
                .render(&view, &[], [0., 0., 0., 0.06], 1. / 60.)
                .unwrap();
            assert!(engine.has_pending_generated_frame());
            let interp = read_pixels(&engine);

            assert!(engine.present_pending_frame(&view).unwrap());
            assert!(!engine.has_pending_generated_frame());
            let real = read_pixels(&engine);

            let diff = |a: &[u8], b: &[u8]| -> f64 {
                a.iter()
                    .zip(b)
                    .map(|(x, y)| f64::from(x.abs_diff(*y)))
                    .sum::<f64>()
                    / a.len() as f64
            };
            if step == 2
                && let Some(root) = std::env::var_os("LUMA_FG_CAPTURE")
            {
                let root = std::path::Path::new(&root);
                std::fs::create_dir_all(root).unwrap();
                for (name, pixels) in [
                    ("previous", &prev_real),
                    ("between", &interp),
                    ("current", &real),
                ] {
                    let mut rgba = pixels.to_vec();
                    if matches!(
                        engine.format,
                        TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb
                    ) {
                        for p in rgba.chunks_exact_mut(4) {
                            p.swap(0, 2);
                        }
                    }
                    image::save_buffer(
                        root.join(format!("{name}.png")),
                        &rgba,
                        width,
                        height,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                }
            }
            let d_prev_real = diff(&prev_real, &real);
            let d_interp_prev = diff(&interp, &prev_real);
            let d_interp_real = diff(&interp, &real);
            eprintln!(
                "FG step {step}: prev↔real={d_prev_real:.3}, interp↔prev={d_interp_prev:.3}, interp↔real={d_interp_real:.3}"
            );
            assert!(d_prev_real > 0.5, "camera orbit should move pixels");
            assert!(
                d_interp_prev < 20.0 && d_interp_real < 20.0,
                "first interpolated frame must not flash black or diverge (step {step})"
            );
            if d_interp_prev > 0.25 && d_interp_real > 0.25 {
                saw_distinct_interp = true;
            }
            prev_real = real;
        }
        assert!(
            saw_distinct_interp,
            "MetalFX should synthesize an intermediate frame distinct from both prev and curr"
        );

        engine
            .render(&view, &[], [0., 0., 0., 0.06], 1. / 60.)
            .unwrap();
        assert!(engine.has_pending_generated_frame());
        engine.reset_frame_history();
        assert!(!engine.present_pending_frame(&view).unwrap());
        engine
            .render(&view, &[], [0., 0., 0., 0.06], 1. / 60.)
            .unwrap();
        assert!(!engine.has_pending_generated_frame());

        // Turning FG off frees MetalFX cleanly and returns to direct rendering.
        engine.set_frame_generation(false);
        assert!(!engine.frame_generation());
        assert!(!engine.has_pending_generated_frame());
        engine
            .render(&view, &[], [0., 0., 0., 0.], 1. / 60.)
            .unwrap();
        assert!(!engine.has_pending_generated_frame());

        // Editor sub-viewport test (when compiled with editor feature): ensure
        // MetalFX FG preserves its enabled flag across viewport resize and stays
        // strictly bounded inside the sub-viewport rectangle.
        #[cfg(feature = "editor")]
        {
            engine.set_frame_generation(true);
            let (surf_w, surf_h) = (448, 256);
            let vp = [64, 32, 320, 180];
            engine.set_editor_viewport(vp);
            assert!(engine.frame_generation());
            let ed_target = engine.device.create_texture(&gpu::TextureDescriptor {
                label: Some("FG editor test output"),
                size: gpu::Extent3d {
                    width: surf_w,
                    height: surf_h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: gpu::TextureDimension::D2,
                format: engine.format,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let ed_view = ed_target.create_view(&Default::default());
            for _ in 0..3 {
                engine
                    .render(&ed_view, &[], [0., 0., 0., 0.05], 1. / 60.)
                    .unwrap();
                if engine.has_pending_generated_frame() {
                    assert!(engine.present_pending_frame(&ed_view).unwrap());
                }
            }
            let row_bytes = (surf_w * 4).next_multiple_of(256);
            let staging = engine.device.create_buffer(&gpu::BufferDescriptor {
                label: None,
                size: u64::from(row_bytes * surf_h),
                usage: gpu::BufferUsages::COPY_DST | gpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = engine.device.create_command_encoder(&Default::default());
            enc.copy_texture_to_buffer(
                ed_target.as_image_copy(),
                gpu::TexelCopyBufferInfo {
                    buffer: &staging,
                    layout: gpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row_bytes),
                        rows_per_image: Some(surf_h),
                    },
                },
                ed_target.size(),
            );
            engine.queue.submit([enc.finish()]);
            let slice = staging.slice(..);
            slice.map_async(gpu::MapMode::Read, |_| {});
            engine.device.poll(gpu::PollType::Wait).unwrap();
            let mapped = slice.get_mapped_range();
            let px = |x: u32, y: u32| -> [u8; 4] {
                let off = (y * row_bytes + x * 4) as usize;
                [
                    mapped[off],
                    mapped[off + 1],
                    mapped[off + 2],
                    mapped[off + 3],
                ]
            };
            // Outside viewport is cleared transparent for egui panels; inside is opaque.
            assert_eq!(px(8, 8), [0, 0, 0, 0]);
            assert_eq!(px(vp[0] + vp[2] / 2, vp[1] + vp[3] / 2)[3], 255);
            drop(mapped);
            staging.unmap();
        }
    }
}
