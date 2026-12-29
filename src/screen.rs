//! Full-resolution screen lighting and the display transform.
//! The histories carry scene-linear RGB and linear depth in alpha. All
//! resources, including the exposure state, stay on the GPU between frames.

use glam::{Mat4, Vec3};
use wgpu::{self as gpu, BindingResource, TextureFormat, TextureView};

use crate::pipeline::{HDR, bind, target};
use crate::profile::{Stage, Timings};
macro_rules! shader {
    ($name:literal) => {
        concat!(
            include_str!("screen/common.wgsl"),
            "\n",
            include_str!(concat!("screen/", $name, ".wgsl"))
        )
    };
}
const INDIRECT: &str = shader!("indirect");
const TEMPORAL: &str = shader!("temporal");
const FOCUS: &str = shader!("focus");
const METER: &str = shader!("meter");
const BLOOM: &str = shader!("bloom");
// Metal penceresinin sol üst köşesi 3B görüntünün başlangıcı olmayabilir.
// UV, set_viewport alanına göre yereldir. Tamsayı boyutlu 1:1 alanda piksel
// merkezleri i + 0,5 değerine düşer. Oyuncu doğrudan ekran koordinatını okur.
macro_rules! display {
    ($pixel:literal) => {
        concat!(
            shader!("display"),
            "\nfn source_pixel(pixel: Pixel, size: vec2i) -> vec2i { return vec2i(",
            $pixel,
            "); }\n"
        )
    };
}
#[cfg(all(target_os = "macos", feature = "editor"))]
const DISPLAY: &str = display!("pixel.uv * vec2f(size)");
#[cfg(not(all(target_os = "macos", feature = "editor")))]
const DISPLAY: &str = display!("pixel.coord.xy");

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct View {
    vp: [f32; 16],
    inv_vp: [f32; 16],
    sky_to_previous: [f32; 16],
    eye_focal: [f32; 4],
    options: [f32; 4],
    lens: [f32; 4],
    grade: [f32; 4],
    style: [[f32; 4]; 5],
}

// Large-format lens, 36 mm image height. Default aperture f/1.2. The circle at infinity
// is scaled by (focus / depth - 1) by the gather shader.
fn lens(focal_px: f32, height: f32, focus: f32, f_stop: f32) -> [f32; 4] {
    let focal_m = 0.036 * focal_px / height;
    let radius = 0.5 * focal_px * focal_m / (f_stop * (focus - focal_m).max(0.001));
    [focus, radius, (height * 0.015).min(16.), 0.]
}

struct Output {
    bright: gpu::BindGroup,
    display: gpu::BindGroup,
}

struct History {
    color: TextureView,
    meter: gpu::BindGroup,
    near_bounds: gpu::BindGroup,
    focus: gpu::BindGroup,
    direct: Output,
}

struct Inputs {
    sources: [TextureView; 6],
    indirect: [gpu::BindGroup; 2],
    temporal: [gpu::BindGroup; 2],
}

pub struct Screen {
    view: gpu::Buffer,
    sampler: gpu::Sampler,
    encode_srgb: bool,
    lit: TextureView,
    history: [History; 2],
    glow: [TextureView; 3],
    inputs: Option<Inputs>,
    indirect: gpu::RenderPipeline,
    temporal: gpu::RenderPipeline,
    near_bounds: gpu::RenderPipeline,
    near_tiles: TextureView,
    focus: gpu::RenderPipeline,
    focused: Output,
    meter: gpu::ComputePipeline,
    bright: gpu::RenderPipeline,
    down: gpu::RenderPipeline,
    blur: [gpu::BindGroup; 2],
    display: gpu::RenderPipeline,
    #[cfg(all(target_os = "macos", feature = "editor"))]
    last_display: Option<(bool, usize)>,
}

fn fullscreen<'a>(
    encoder: &'a mut gpu::CommandEncoder,
    timings: &mut Timings<'_>,
    stage: Stage,
    label: &'static str,
    pipeline: &gpu::RenderPipeline,
    inputs: &gpu::BindGroup,
    output: &TextureView,
) -> gpu::RenderPass<'a> {
    let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
        label: Some(label),
        timestamp_writes: timings.render(stage),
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
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, inputs, &[]);
    pass
}

impl Screen {
    pub fn new(device: &gpu::Device, width: u32, height: u32, format: TextureFormat) -> Self {
        use BindingResource::{Sampler, TextureView as Tex};
        let image = |label: &'static str, divisor| {
            target(
                device,
                label,
                width.div_ceil(divisor),
                height.div_ceil(divisor),
                1,
                HDR,
            )
            .create_view(&Default::default())
        };
        let view = device.create_buffer(&gpu::BufferDescriptor {
            label: Some("Screen camera"),
            size: size_of::<View>() as u64,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let exposure = device.create_buffer(&gpu::BufferDescriptor {
            label: Some("Adapted exposure"),
            size: size_of::<f32>() as u64,
            usage: gpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&gpu::SamplerDescriptor {
            label: Some("Screen bilinear"),
            mag_filter: gpu::FilterMode::Linear,
            min_filter: gpu::FilterMode::Linear,
            ..Default::default()
        });
        let module = |name, code: &'static str| {
            device.create_shader_module(gpu::ShaderModuleDescriptor {
                label: Some(name),
                source: gpu::ShaderSource::Wgsl(code.into()),
            })
        };
        let pipeline = |name, shader: &gpu::ShaderModule, target| {
            device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
                label: Some(name),
                layout: None,
                vertex: gpu::VertexState {
                    module: shader,
                    entry_point: Some("fullscreen"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(gpu::FragmentState {
                    module: shader,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: &[Some(gpu::ColorTargetState {
                        format: target,
                        blend: None,
                        write_mask: gpu::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let indirect = pipeline("indirect", &module("Indirect light", INDIRECT), HDR);
        let temporal = pipeline("temporal", &module("Temporal resolve", TEMPORAL), HDR);
        let optics = module("Depth of field", FOCUS);
        let near_bounds = pipeline("near_bounds", &optics, HDR);
        let focus = pipeline("focus", &optics, HDR);
        let near_tiles = image("Foreground blur radius", 16);
        let meter = device.create_compute_pipeline(&gpu::ComputePipelineDescriptor {
            label: Some("Exposure meter"),
            layout: None,
            module: &module("Exposure meter", METER),
            entry_point: Some("meter"),
            compilation_options: Default::default(),
            cache: None,
        });
        let bloom = module("Bloom", BLOOM);
        let bright = pipeline("bright", &bloom, HDR);
        let down = pipeline("down", &bloom, HDR);
        let display = pipeline("display", &module("AgX", DISPLAY), format);
        let lit = crate::pipeline::copyable_target(
            device,
            "Indirect light and reflections",
            width,
            height,
            1,
            HDR,
            gpu::TextureUsages::COPY_SRC,
        )
        .create_view(&Default::default());
        let glow = [4, 8, 16].map(|d| image("Bloom level", d));
        let blur = [0, 1].map(|i| {
            bind(
                device,
                &down.get_bind_group_layout(0),
                &[Tex(&glow[i]), Sampler(&sampler)],
            )
        });
        let output = |color: &TextureView| {
            let bright = bind(
                device,
                &bright.get_bind_group_layout(0),
                &[
                    Tex(color),
                    Sampler(&sampler),
                    exposure.as_entire_binding(),
                    view.as_entire_binding(),
                ],
            );
            let display = bind(
                device,
                &display.get_bind_group_layout(0),
                &[
                    view.as_entire_binding(),
                    Tex(color),
                    Sampler(&sampler),
                    exposure.as_entire_binding(),
                    Tex(&glow[0]),
                    Tex(&glow[1]),
                    Tex(&glow[2]),
                ],
            );
            Output { bright, display }
        };
        let focused = output(&lit);
        let history = std::array::from_fn(|_| {
            let color = image("Temporal history", 1);
            let meter = bind(
                device,
                &meter.get_bind_group_layout(0),
                &[
                    view.as_entire_binding(),
                    Tex(&color),
                    exposure.as_entire_binding(),
                ],
            );
            let near_bounds = bind(
                device,
                &near_bounds.get_bind_group_layout(0),
                &[view.as_entire_binding(), Tex(&color)],
            );
            let focus = bind(
                device,
                &focus.get_bind_group_layout(0),
                &[view.as_entire_binding(), Tex(&color), Tex(&near_tiles)],
            );
            History {
                direct: output(&color),
                color,
                meter,
                near_bounds,
                focus,
            }
        });
        Self {
            view,
            sampler,
            encode_srgb: !format.is_srgb(),
            lit,
            history,
            glow,
            inputs: None,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            last_display: None,
            indirect,
            temporal,
            near_bounds,
            near_tiles,
            focus,
            focused,
            meter,
            bright,
            down,
            blur,
            display,
        }
    }

    /// Only the previous resolve is still live before TAA. Lighting can
    /// borrow the other surface for the ambient term until SSR consumes it.
    pub fn ambient_target(&self, frame: u32) -> &TextureView {
        &self.history[(frame & 1) as usize].color
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        encoder: &mut gpu::CommandEncoder,
        timings: &mut Timings<'_>,
        hdr: &TextureView,
        albedo: &TextureView,
        layers: &TextureView,
        normal: &TextureView,
        depth: &TextureView,
        velocity: &TextureView,
        output: &TextureView,
        #[cfg(all(target_os = "macos", feature = "editor"))] editor_origin: [u32; 2],
        view_proj: Mat4,
        sky_to_previous: Mat4,
        camera_cut: bool,
        eye: Vec3,
        focus_distance: Option<f32>,
        camera: crate::game::CameraSettings,
        frame: u32,
        dt: f32,
        forward: impl FnOnce(&mut gpu::CommandEncoder, &mut Timings<'_>, &TextureView),
    ) {
        use BindingResource::{Sampler, TextureView as Tex};
        let sources = [hdr, albedo, layers, normal, depth, velocity];
        let changed = self
            .inputs
            .as_ref()
            .is_none_or(|inputs| inputs.sources.each_ref() != sources);
        if changed {
            let indirect = [0, 1].map(|i| {
                bind(
                    device,
                    &self.indirect.get_bind_group_layout(0),
                    &[
                        self.view.as_entire_binding(),
                        Tex(hdr),
                        Tex(normal),
                        Tex(depth),
                        Tex(albedo),
                        Tex(&self.history[i].color),
                        Sampler(&self.sampler),
                        Tex(layers),
                    ],
                )
            });
            let temporal = [0, 1].map(|i| {
                bind(
                    device,
                    &self.temporal.get_bind_group_layout(0),
                    &[
                        self.view.as_entire_binding(),
                        Tex(&self.lit),
                        Tex(&self.history[1 - i].color),
                        Tex(velocity),
                        Sampler(&self.sampler),
                    ],
                )
            });
            self.inputs = Some(Inputs {
                sources: sources.map(Clone::clone),
                indirect,
                temporal,
            });
        }
        let inputs = self.inputs.as_ref().unwrap();
        let focal = view_proj.row(1).truncate().length() * self.lit.texture().height() as f32 * 0.5;
        let mut optics = lens(
            focal,
            self.lit.texture().height() as f32,
            focus_distance.unwrap_or(1.),
            camera.f_stop.unwrap_or(1.2),
        );
        optics[3] = f32::from(camera_cut);
        queue.write_buffer(
            &self.view,
            0,
            bytemuck::bytes_of(&View {
                vp: view_proj.to_cols_array(),
                inv_vp: view_proj.inverse().to_cols_array(),
                sky_to_previous: sky_to_previous.to_cols_array(),
                eye_focal: eye.extend(focal).to_array(),
                lens: optics,
                grade: [
                    camera.exposure_ev.exp2(),
                    f32::from(camera.natural()),
                    0.,
                    0.,
                ],
                style: camera.style().map_or([[0.; 4]; 5], |s| s.uniform()),
                options: [
                    (frame % 1024) as f32,
                    dt.clamp(0.0, 0.25),
                    f32::from(self.encode_srgb),
                    f32::from(changed || frame == 0),
                ],
            }),
        );

        let parity = (frame & 1) as usize;
        let dst = &self.history[parity];
        fullscreen(
            encoder,
            timings,
            Stage::Indirect,
            "SSGI, AO and SSR",
            &self.indirect,
            &inputs.indirect[parity],
            &self.lit,
        )
        .draw(0..3, 0..1);
        // Glass sees the opaque scene including its AO and reflections.
        // Composite before TAA, exposure, bloom and focus.
        forward(encoder, timings, &self.lit);
        fullscreen(
            encoder,
            timings,
            Stage::Taa,
            "TAA",
            &self.temporal,
            &inputs.temporal[parity],
            &dst.color,
        )
        .draw(0..3, 0..1);
        {
            let mut pass = encoder.begin_compute_pass(&gpu::ComputePassDescriptor {
                label: Some("Auto exposure"),
                timestamp_writes: timings.compute(Stage::Exposure),
            });
            pass.set_pipeline(&self.meter);
            pass.set_bind_group(0, &dst.meter, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        // TAA has consumed the indirect buffer. Reuse it as the lens target
        // so the history and exposure meter always see the sharp image.
        let display = if focus_distance.is_some() {
            fullscreen(
                encoder,
                timings,
                Stage::Focus,
                "Near blur tiles",
                &self.near_bounds,
                &dst.near_bounds,
                &self.near_tiles,
            )
            .draw(0..3, 0..1);
            fullscreen(
                encoder,
                timings,
                Stage::Focus,
                "Depth of field",
                &self.focus,
                &dst.focus,
                &self.lit,
            )
            .draw(0..3, 0..1);
            &self.focused
        } else {
            &dst.direct
        };
        fullscreen(
            encoder,
            timings,
            Stage::Bloom,
            "Bright pass",
            &self.bright,
            &display.bright,
            &self.glow[0],
        )
        .draw(0..3, 0..1);
        for i in 0..2 {
            fullscreen(
                encoder,
                timings,
                Stage::Bloom,
                "Blur",
                &self.down,
                &self.blur[i],
                &self.glow[i + 1],
            )
            .draw(0..3, 0..1);
        }
        #[cfg(all(target_os = "macos", feature = "editor"))]
        {
            self.last_display = Some((focus_distance.is_some(), parity));
        }
        self.present(
            encoder,
            timings,
            &display.display,
            output,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            editor_origin,
        );
    }

    /// Only on a UI repaint. Read the last finished HDR, focus, bloom and
    /// exposure in place. No drawable copy, GPU readback, or history advance.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn redisplay(
        &self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        output: &TextureView,
        origin: [u32; 2],
    ) -> bool {
        let Some((focused, i)) = self.last_display else {
            return false;
        };
        let group = if focused {
            &self.focused
        } else {
            &self.history[i].direct
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        self.present(
            &mut encoder,
            &mut Timings::begin(None, device, queue),
            &group.display,
            output,
            origin,
        );
        queue.submit([encoder.finish()]);
        true
    }

    fn present(
        &self,
        encoder: &mut gpu::CommandEncoder,
        timings: &mut Timings<'_>,
        group: &gpu::BindGroup,
        output: &TextureView,
        #[cfg(all(target_os = "macos", feature = "editor"))] editor_origin: [u32; 2],
    ) {
        let mut pass = fullscreen(
            encoder,
            timings,
            Stage::Display,
            "AgX display",
            &self.display,
            group,
            output,
        );
        // Yalnız son geçişi kaydır. Geçmişler ve tüm 3B geçişler yerel kalır.
        #[cfg(all(target_os = "macos", feature = "editor"))]
        {
            let extent = self.lit.texture().size();
            let surface = output.texture().size();
            if extent != surface {
                let (w, h) = (extent.width, extent.height);
                let [x, y] = editor_origin;
                let x = x.min(surface.width.saturating_sub(w));
                let y = y.min(surface.height.saturating_sub(h));
                pass.set_viewport(x as f32, y as f32, w as f32, h as f32, 0., 1.);
                pass.set_scissor_rect(x, y, w, h);
            }
        }
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lens_tracks_projection_focus_and_pixel_density() {
        let [focus, radius, limit, _] = lens(1500., 1080., 5., 1.2);
        assert_eq!(lens(1500., 1080., 5., 2.4)[1], radius * 0.5);
        assert_eq!(focus, 5.);
        assert!((radius - 6.313131).abs() < 0.001);
        assert_eq!(limit, 16.);
        // Same field of view at half resolution.
        assert_eq!(lens(750., 540., 5., 1.2)[1], radius * 0.5);
        assert!(lens(1500., 1080., 10., 1.2)[1] < radius);
        assert!(lens(1500., 1080., 0.05, 1.2)[1].is_finite());
    }

    #[test]
    fn wgsl_validates_with_webgpu_baseline() {
        for code in [INDIRECT, TEMPORAL, FOCUS, METER, BLOOM, DISPLAY] {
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
}
