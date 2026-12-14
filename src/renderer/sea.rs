//! World-fixed shallow patch. The sea state persists across camera cuts and is
//! only allocated while a scene with a compatible bed has water enabled.
use super::{Stage, Timings, bind};
use glam::{Mat4, Vec3, Vec4};
use std::{num::NonZeroU64, sync::Arc};
use wgpu::{util::DeviceExt, *};

const NX: u32 = 385;
const NZ: u32 = 241;
const CELLS: u32 = NX * NZ;
const APRON: u32 = 128;
const STEPS: usize = 12;
const STRIDE: usize = 256;

pub(crate) fn bed(points: impl ExactSizeIterator<Item = [f32; 3]>) -> Result<Arc<[f32]>, String> {
    if points.len() != CELLS as usize {
        return Err("LUMA_sea requires a 385 x 241 grid".into());
    }
    points
        .enumerate()
        .map(|(i, [x, y, z])| {
            let col = (i as u32 % NX) as f32;
            let row = (i as u32 / NX) as f32;
            if x != col * 0.125 - 24. || z != row * 0.125 - 18. || !y.is_finite() {
                return Err("LUMA_sea expects finite, row-major 12.5 cm elevations".into());
            }
            // Deep water is driven analytically. Bound the characteristic speed
            // here, and treat ground higher than the possible flood as solid.
            Ok(y.clamp(-1.65, 3.))
        })
        .collect()
}

pub(super) fn visible(clip: Mat4, eye_y: f32) -> bool {
    // A wide horizon box can intersect each frustum plane individually
    // even when all four corner rays point above the highest wave.
    if eye_y > 1.45 {
        let inv = clip.inverse();
        if [-1., 1.].into_iter().all(|x| {
            [-1., 1.]
                .into_iter()
                .all(|y| inv.project_point3(Vec3::new(x, y, 0.)).y > 1.45)
        }) {
            return false;
        }
    }
    super::visible(
        clip,
        Vec3::new(-550., -0.8, -550.),
        Vec3::new(550., 1.45, 12.),
    )
}

pub(super) struct Sea {
    pub bed: Arc<[f32]>,
    pub state: Buffer,
    pipeline: ComputePipeline,
    groups: Vec<BindGroup>,
    clock: Buffer,
    indices: Buffer,
    count: u32,
    ticks: u64,
    fraction: f64,
    wind: f32,
    steps: usize,
}

impl Sea {
    pub fn new(device: &Device, bed: &Arc<[f32]>, wind: bool) -> Self {
        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Coastal shallow water"),
            source: ShaderSource::Wgsl(crate::pipeline::SURF.into()),
        });
        let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Coastal flux and foam"),
            layout: None,
            module: &module,
            entry_point: Some("advance_surf"),
            compilation_options: Default::default(),
            cache: None,
        });
        let clock = device.create_buffer(&BufferDescriptor {
            label: Some("Fixed surf steps"),
            size: (STEPS * STRIDE) as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // See SeaCell. Seed the rest state once, never read back during play.
        let data: Vec<[f32; 12]> = bed
            .iter()
            .map(|&y| [(-y).max(0.), 0., 0., 0., y, 0., 0., 0., 0., 0., 0., 1.])
            .collect();
        let state = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Breaking crests and shoals"),
            contents: bytemuck::cast_slice(&data),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        });
        let scratch = device.create_buffer(&BufferDescriptor {
            label: Some("Shallow water half step"),
            size: state.size(),
            usage: BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let layout = pipeline.get_bind_group_layout(0);
        let groups = (0..STEPS)
            .map(|i| {
                let (src, dst) = if i % 2 == 0 {
                    (&state, &scratch)
                } else {
                    (&scratch, &state)
                };
                bind(
                    device,
                    &layout,
                    &[
                        BindingResource::Buffer(BufferBinding {
                            buffer: &clock,
                            offset: (i * STRIDE) as u64,
                            size: NonZeroU64::new(16),
                        }),
                        src.as_entire_binding(),
                        dst.as_entire_binding(),
                    ],
                )
            })
            .collect();

        // One continuous surface. Outside the solver, stretch cells towards
        // the horizon without adding a second mesh or a T-junction.
        let width = NX + 2 * APRON;
        let mut grid = Vec::<u32>::with_capacity(((width - 1) * (NZ + APRON - 1) * 6) as usize);
        for row in 0..NZ + APRON - 1 {
            for col in 0..width - 1 {
                let i = row * width + col;
                grid.extend([i, i + width, i + 1, i + 1, i + width, i + width + 1]);
            }
        }
        let indices = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Sea grid"),
            contents: bytemuck::cast_slice(&grid),
            usage: BufferUsages::INDEX,
        });
        Self {
            bed: bed.clone(),
            state,
            pipeline,
            groups,
            clock,
            indices,
            count: grid.len() as u32,
            ticks: 0,
            fraction: 0.,
            wind: f32::from(wind),
            steps: 0,
        }
    }

    pub fn advance(&mut self, queue: &Queue, dt: f32, wind: bool) -> Vec4 {
        // Use pairs so rendering always sees the same buffer. Cap catch-up
        // after a pause. Never enlarge an individual numerical step.
        self.fraction += f64::from(dt.clamp(0., 0.1)) * 60.;
        let frames = (self.fraction + 1e-6).floor();
        self.fraction = (self.fraction - frames).max(0.);
        self.steps = (frames as usize * 2).clamp(if self.ticks == 0 { 2 } else { 0 }, STEPS);
        let mut bytes = [[0f32; STRIDE / 4]; STEPS];
        for (i, slot) in bytes.iter_mut().enumerate().take(self.steps) {
            let seed = self.ticks == 0;
            self.ticks += 1;
            self.wind += (f32::from(wind) - self.wind) * 0.009;
            slot[..4].copy_from_slice(&[
                self.ticks as f32 / 120.,
                self.wind,
                f32::from(seed),
                f32::from(i == 0),
            ]);
        }
        if self.steps != 0 {
            queue.write_buffer(&self.clock, 0, bytemuck::cast_slice(&bytes[..self.steps]));
        }
        Vec4::new(
            self.ticks as f32 / 120.,
            self.wind,
            1.,
            self.steps as f32 / 120.,
        )
    }

    pub fn simulate(&self, encoder: &mut CommandEncoder, timings: &mut Timings) {
        if self.steps == 0 {
            return;
        }
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Breaking waves, run-up and drying"),
            timestamp_writes: timings.compute(Stage::Surf),
        });
        pass.set_pipeline(&self.pipeline);
        for group in self.groups.iter().take(self.steps) {
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(NX.div_ceil(8), NZ.div_ceil(8), 1);
        }
    }
    pub fn draw(&self, pass: &mut RenderPass, spray: &RenderPipeline) {
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
        pass.set_pipeline(spray);
        pass.draw(0..6, 0..CELLS);
    }
}
