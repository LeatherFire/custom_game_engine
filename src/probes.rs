//! Diffuse probe field for Metal and browser WebGPU. The ray pass traverses
//! a rasterized scene cache, so it needs no native ray tracing extensions.
mod samples;
use crate::pipeline::{HDR, Pipelines, bind, pass};
use crate::profile::{Stage, Timings};
use glam::{Mat4, Vec3, Vec4};
use wgpu::{BindingResource as R, *};

macro_rules! surface_shader {
    ($path:literal) => {
        concat!(
            include_str!("shaders/frame.wgsl"),
            "\n",
            include_str!("shaders/probe_grid.wgsl"),
            "\n",
            include_str!("shaders/probe_sample.wgsl"),
            "\n",
            include_str!("shaders/cloud_sample.wgsl"),
            "\n",
            include_str!("shaders/local_shadow.wgsl"),
            "\n",
            include_str!("shaders/probe_lighting.wgsl"),
            "\n",
            include_str!($path)
        )
    };
}
const SURFACES: &str = concat!(
    include_str!("shaders/dents.wgsl"),
    include_str!("shaders/fracture.wgsl"),
    include_str!("shaders/geometry.wgsl"),
    include_str!("shaders/swell.wgsl"),
    include_str!("shaders/coast.wgsl"),
    "\n",
    surface_shader!("shaders/probe_surface.wgsl")
);
const RELIGHT: &str = surface_shader!("shaders/probe_relight.wgsl");
const TRACE: &str = concat!(
    include_str!("shaders/probe_grid.wgsl"),
    "\n",
    include_str!("shaders/probe_trace.wgsl")
);
// The same dimensions are checked against probe_grid.wgsl in the unit tests.
pub(crate) const GRID: [u32; 3] = [20, 10, 20];
const TILE: u32 = 8;
pub(crate) const SPACING: f32 = 0.8;
const STRIDE: u32 = 4;
const REFINEMENTS: u32 = 7;

/// Entering cells are those outside the old volume after translation, or
/// inside the additional half-open edit box in current grid coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) struct Patch {
    pub shift: glam::IVec3,
    pub lo: glam::IVec3,
    pub hi: glam::IVec3,
}

pub struct Probes {
    pub irradiance: TextureView,
    pub distances: TextureView,
    raster: RenderPipeline,
    intact_raster: RenderPipeline,
    record: RenderPipeline,
    terrain_raster: RenderPipeline,
    terrain_record: RenderPipeline,
    fill: (RenderPipeline, RenderPipeline),
    renewal: Buffer,
    samples: samples::Samples,
    // Snapshot once per frame: a callback arriving after the draw decision
    // can affect the next frame only.
    confirmed: Option<(samples::Extent, Option<Patch>)>,
    slide: ComputePipeline,
    relight: ComputePipeline,
    raster_bindings: BindGroup,
    cells: Buffer,
    dummy: TextureView,
    trace: ComputePipeline,
    trace_bindings: BindGroup,
    params: Buffer,
    schedule: Schedule,
}

pub fn origin(focus: Vec3, enabled: bool) -> Vec4 {
    let center = (focus / SPACING).round();
    let first = (center - Vec3::new(9.5, 3.5, 9.5)) * SPACING;
    first.extend(if enabled { SPACING } else { 0. })
}

// Frustum culling for the field itself, independently of camera visibility.
pub fn bounds(grid: Vec4) -> Mat4 {
    let first = grid.truncate() - Vec3::splat(0.45 * SPACING);
    let extent = Vec3::from_array(GRID.map(|n| n as f32)) * SPACING;
    Mat4::from_translation(Vec3::new(-1., -1., 0.))
        * Mat4::from_scale(Vec3::new(2., 2., 1.) / extent)
        * Mat4::from_translation(-first)
}

#[derive(Default)]
struct Schedule {
    origin: Option<Vec4>,
    age: u32,
    cycle: u32,
    changed: bool,
}
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Update {
    phase: u32,
    stride: u32,
    offset: u32,
    blend: f32,
}
impl Schedule {
    // First use and grid changes need full coverage. Thereafter a quarter
    // of the field is refreshed at a time. Static scenes converge and sleep.
    fn next(&mut self, grid: Vec4, reset: bool, dirty: bool) -> Option<Update> {
        if reset || self.origin != Some(grid) {
            self.origin = Some(grid);
            self.age = 0;
            self.cycle = 0;
            self.changed = false;
            return Some(Update {
                phase: 0,
                stride: 1,
                offset: 0,
                blend: 1.,
            });
        }
        if dirty {
            self.age = 0;
            self.changed = true;
        }
        if self.age >= STRIDE * REFINEMENTS {
            return None;
        }
        let update = Update {
            phase: self.cycle / STRIDE + 1,
            stride: STRIDE,
            offset: self.cycle % STRIDE,
            // Minimize stale light after movement. Keep the full first
            // sample when refining a freshly initialized field.
            blend: 1. / (if self.changed { 1.08 } else { 2. } + (self.age / STRIDE) as f32),
        };
        self.cycle = self.cycle.wrapping_add(1);
        self.age += 1;
        Some(update)
    }
}

use crate::renderer::shadow_maps::DepthSource;
fn lighting(
    device: &Device,
    layout: &BindGroupLayout,
    cells: &Buffer,
    renewal: &Buffer,
    irradiance: &TextureView,
    distances: &TextureView,
    source: DepthSource<'_>,
) -> BindGroup {
    let DepthSource {
        atlas,
        compare,
        linear,
        panorama,
        clouds,
    } = source;
    bind(
        device,
        layout,
        &[
            cells.as_entire_binding(),
            R::TextureView(atlas),
            R::Sampler(compare),
            R::Sampler(linear),
            R::TextureView(panorama),
            R::TextureView(irradiance),
            R::TextureView(distances),
            R::TextureView(clouds),
            renewal.as_entire_binding(),
        ],
    )
}

impl Probes {
    pub(crate) fn bind_atlas(&mut self, device: &Device, source: DepthSource<'_>) {
        self.raster_bindings = lighting(
            device,
            &self.relight.get_bind_group_layout(2),
            &self.cells,
            &self.renewal,
            &self.irradiance,
            &self.distances,
            source,
        );
    }

    pub fn new(device: &Device, pipes: &Pipelines, source: DepthSource<'_>) -> Self {
        let volume = u64::from(GRID.iter().product::<u32>());
        let extent = Extent3d {
            width: GRID[0] * GRID[1] * TILE,
            height: GRID[2] * TILE,
            depth_or_array_layers: 1,
        };
        let atlas = |label| {
            device
                .create_texture(&TextureDescriptor {
                    label: Some(label),
                    size: extent,
                    dimension: TextureDimension::D2,
                    sample_count: 1,
                    mip_level_count: 1,
                    format: HDR,
                    usage: TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let irradiance = atlas("Probe irradiance + sky access");
        let distances = atlas("Probe visibility moments");
        let buffer = |label, size, usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let cells = buffer(
            "GI surface cache",
            volume * 1000 * 4,
            BufferUsages::STORAGE
                | BufferUsages::COPY_DST
                | if cfg!(test) {
                    BufferUsages::COPY_SRC
                } else {
                    BufferUsages::empty()
                },
        );
        let history = buffer(
            "GI temporal field",
            volume * u64::from(TILE * TILE) * 32,
            BufferUsages::STORAGE,
        );
        let params = buffer(
            "GI update schedule",
            size_of::<Update>() as u64,
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );
        let renewal = buffer(
            "GI entering cells",
            48,
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );
        let shader = |label, src: &'static str| {
            device.create_shader_module(ShaderModuleDescriptor {
                label: Some(label),
                source: ShaderSource::Wgsl(src.into()),
            })
        };
        let trace = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Probe ray integration"),
            layout: None,
            module: &shader("Probe tracing", TRACE),
            entry_point: Some("trace"),
            compilation_options: Default::default(),
            cache: None,
        });
        let trace_bindings = bind(
            device,
            &trace.get_bind_group_layout(0),
            &[
                params.as_entire_binding(),
                cells.as_entire_binding(),
                history.as_entire_binding(),
                R::TextureView(&irradiance),
                R::TextureView(&distances),
            ],
        );
        use BindingType as B;
        let stages = ShaderStages::FRAGMENT | ShaderStages::COMPUTE;
        let image = (
            stages,
            B::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
        );
        let layout = crate::pipeline::layout(
            device,
            "GI capture resources",
            &[
                (
                    stages,
                    B::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                (
                    stages,
                    B::Texture {
                        sample_type: TextureSampleType::Depth,
                        view_dimension: TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                ),
                (stages, B::Sampler(SamplerBindingType::Comparison)),
                (stages, B::Sampler(SamplerBindingType::Filtering)),
                image,
                image,
                image,
                image,
                (
                    stages,
                    B::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        );
        let raster_bindings = lighting(
            device,
            &layout,
            &cells,
            &renewal,
            &irradiance,
            &distances,
            source,
        );
        let samples = samples::Samples::new(device);
        let relight_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("GI relight layout"),
            bind_group_layouts: &[&pipes.frame, &samples.layout, &layout],
            push_constant_ranges: &[],
        });
        let relight_shader = shader("GI relight", RELIGHT);
        let make_relight = |entry| {
            device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some("Relight retained GI samples"),
                layout: Some(&relight_layout),
                module: &relight_shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let relight = make_relight("relight");
        let slide = make_relight("slide");
        let module = shader("GI capture", SURFACES);
        // The pass only needs raster coverage. WebGPU requires an attachment.
        let dummy = device
            .create_texture(&TextureDescriptor {
                label: Some("GI raster footprint"),
                size: Extent3d {
                    width: GRID[0] * 20,
                    height: GRID[0] * 20,
                    depth_or_array_layers: 1,
                },
                format: TextureFormat::R8Unorm,
                dimension: TextureDimension::D2,
                mip_level_count: 1,
                sample_count: 1,
                usage: TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let make_raster = |entry, groups: &[&BindGroupLayout]| {
            let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("GI capture layout"),
                bind_group_layouts: groups,
                push_constant_ranges: &[],
            });
            let mut desc = RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                vertex: VertexState {
                    module: &module,
                    entry_point: Some("project_surface"),
                    buffers: crate::vertices::Inputs::Surface.layouts(),
                    compilation_options: Default::default(),
                },
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    targets: &[Some(TextureFormat::R8Unorm.into())],
                    compilation_options: Default::default(),
                }),
                multiview: None,
                cache: None,
            };
            let standard = device.create_render_pipeline(&desc);
            let intact =
                (entry == "cache_surface").then(|| crate::pipeline::intact_pipeline(device, &desc));
            desc.vertex.buffers = crate::vertices::Inputs::terrain_layouts();
            (standard, device.create_render_pipeline(&desc), intact)
        };
        let groups = [&pipes.frame, &pipes.materials, &layout, &samples.layout];
        let (raster, terrain_raster, intact_raster) = make_raster("cache_surface", &groups[..3]);
        let (fill, terrain_fill, _) = make_raster("fill_surface", &groups[..3]);
        let (record, terrain_record, _) = make_raster("record_surface", &groups);
        Self {
            irradiance,
            distances,
            raster,
            intact_raster: intact_raster.unwrap(),
            record,
            terrain_raster,
            terrain_record,
            fill: (fill, terrain_fill),
            renewal,
            raster_bindings,
            samples,
            confirmed: None,
            slide,
            relight,
            cells,
            dummy,
            trace,
            trace_bindings,
            params,
            schedule: Schedule::default(),
        }
    }
    pub fn needs_grid(&self, grid: Vec4) -> bool {
        self.schedule.origin != Some(grid)
    }
    pub fn start_of_cycle(&self) -> bool {
        self.schedule.cycle.is_multiple_of(STRIDE)
    }

    // Once every probe has seen the current geometry, inject a second
    // diffuse bounce. Never read the previous scene's field after a reset.
    pub fn second_bounce(&self) -> bool {
        self.schedule.age == STRIDE
    }
    pub fn reset_samples(&mut self) {
        self.samples.reset();
        self.confirmed = None;
    }

    #[cfg(test)]
    pub fn begin_frame(&mut self, device: &Device, changed: bool) {
        self.prepare(device, changed, None);
    }

    pub fn prepare(
        &mut self,
        device: &Device,
        changed: bool,
        patch: Option<Patch>,
    ) -> Option<samples::Receipt> {
        let receipt = self.samples.begin_frame(device, changed, patch);
        self.confirmed = self.samples.ready();
        receipt
    }

    pub fn patch(&self) -> Option<Patch> {
        self.confirmed?.1
    }

    pub fn set_renewal(&self, queue: &Queue, patch: Option<Patch>, recording: bool) {
        let mode = match (patch, recording) {
            (Some(_), true) => 1,
            (Some(_), false) => 2,
            _ => 0,
        };
        let end = self.confirmed.map_or(0, |(extent, _)| extent.end);
        let patch = patch.unwrap_or_default();
        let data = [
            patch.shift.extend(end as i32),
            patch.lo.extend(mode),
            patch.hi.extend(0),
        ];
        queue.write_buffer(&self.renewal, 0, bytemuck::cast_slice(&data));
    }

    pub fn can_relight(&self) -> bool {
        self.confirmed.is_some()
    }

    #[cfg(test)]
    pub fn delay_patch(&mut self) -> impl FnOnce() + use<> {
        self.samples.delay_patch()
    }

    #[cfg(test)]
    pub fn test_cells(&self) -> &Buffer {
        &self.cells
    }

    pub fn clear_surfaces(&self, encoder: &mut CommandEncoder) {
        encoder.clear_buffer(&self.cells, 0, None);
    }

    pub fn sample_count(&self) -> u64 {
        self.confirmed
            .map_or(0, |(extent, _)| u64::from(extent.count))
    }

    #[cfg(feature = "live-check")]
    pub fn receipt(&self) -> [u32; 2] {
        self.samples.receipt()
    }

    pub fn sample_bytes(&self) -> u64 {
        self.samples.bytes()
    }

    pub fn relight(
        &self,
        encoder: &mut CommandEncoder,
        timings: &mut Timings<'_>,
        frame: &BindGroup,
    ) {
        let (extent, patch) = self.confirmed.expect("validated sample list");
        let group = self.samples.group();
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Relight GI surfaces"),
            timestamp_writes: timings.compute(Stage::GiRelight),
        });
        pass.set_pipeline(if patch.is_some() {
            &self.slide
        } else {
            &self.relight
        });
        pass.set_bind_group(0, frame, &[]);
        pass.set_bind_group(1, group, &[]);
        pass.set_bind_group(2, &self.raster_bindings, &[]);
        pass.dispatch_workgroups(extent.end.div_ceil(64), 1, 1);
    }

    pub fn record(
        &mut self,
        device: &Device,
        triangles: u64,
        live: bool,
    ) -> Option<samples::Receipt> {
        self.samples.record(device, triangles, live)
    }

    pub fn fill_pipelines(&self) -> (&RenderPipeline, &RenderPipeline) {
        (&self.fill.0, &self.fill.1)
    }

    pub fn capture_pipelines(&self, recording: bool) -> (&RenderPipeline, &RenderPipeline) {
        if recording {
            (&self.record, &self.terrain_record)
        } else {
            (&self.raster, &self.terrain_raster)
        }
    }

    pub fn live_pipelines(&self, dented: bool) -> (&RenderPipeline, &RenderPipeline) {
        let raster = if dented {
            &self.raster
        } else {
            &self.intact_raster
        };
        (raster, &self.terrain_raster)
    }

    pub fn capture<'a>(
        &'a self,
        encoder: &'a mut CommandEncoder,
        timestamp_writes: Option<RenderPassTimestampWrites<'_>>,
        frame: &BindGroup,
        recording: Option<&samples::Receipt>,
    ) -> RenderPass<'a> {
        let mut rp = pass(
            encoder,
            "Capture GI surfaces",
            &[&self.dummy],
            None,
            false,
            timestamp_writes,
        );
        rp.set_pipeline(self.capture_pipelines(recording.is_some()).0);
        if let Some(list) = recording {
            rp.set_bind_group(3, &list.group, &[]);
        }
        rp.set_bind_group(0, frame, &[]);
        rp.set_bind_group(2, &self.raster_bindings, &[]);
        rp
    }
    pub fn update(
        &mut self,
        encoder: &mut CommandEncoder,
        timings: &mut Timings<'_>,
        queue: &Queue,
        grid: Vec4,
        reset: bool,
        dirty: bool,
    ) {
        let Some(update) = self.schedule.next(grid, reset, dirty) else {
            return;
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&update));
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Trace diffuse probes"),
            timestamp_writes: timings.compute(Stage::GiTrace),
        });
        pass.set_pipeline(&self.trace);
        pass.set_bind_group(0, &self.trace_bindings, &[]);
        pass.dispatch_workgroups(GRID[0] / update.stride, GRID[1], GRID[2]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unchanged_camera_region_keeps_registered_probes() {
        let grid = origin(Vec3::ZERO, true);
        assert_eq!(grid, origin(Vec3::splat(0.3), true));
        assert_eq!(origin(Vec3::ZERO, false).w, 0.);
        let clip = bounds(grid);
        let corner = grid.truncate() - Vec3::splat(SPACING * 0.45);
        assert!(
            clip.transform_point3(corner)
                .abs_diff_eq(Vec3::new(-1., -1., 0.), 1e-5)
        );
        let opposite = corner + Vec3::from_array(GRID.map(|n| n as f32)) * SPACING;
        assert!(clip.transform_point3(opposite).abs_diff_eq(Vec3::ONE, 1e-5));
    }
    #[test]
    fn probe_shaders_fit_baseline() {
        for source in [SURFACES, RELIGHT, TRACE] {
            let module = naga::front::wgsl::parse_str(source)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
            assert!(source.contains(&format!(
                "const GRID = vec3u({}, {}, {});",
                GRID[0], GRID[1], GRID[2]
            )));
            assert!(source.contains(&format!("const TILE = {TILE}u;")));
        }
    }
    #[test]
    fn refreshes_all_columns_then_sleeps_until_a_change() {
        let grid = origin(Vec3::ZERO, true);
        let mut plan = Schedule::default();
        assert_eq!(plan.next(grid, true, true).unwrap().stride, 1);
        let mut visits = [0; GRID[0] as usize];
        while let Some(step) = plan.next(grid, false, false) {
            for x in (step.offset..GRID[0]).step_by(step.stride as usize) {
                visits[x as usize] += 1;
            }
        }
        assert!(visits.iter().all(|&count| count == REFINEMENTS));
        assert!(plan.next(grid, false, true).is_some());
        assert_eq!(
            plan.next(origin(Vec3::X, true), false, true).unwrap().blend,
            1.
        );
        assert_eq!(plan.next(grid, true, false).unwrap().stride, 1);
    }
}
