//! Angular cloud lighting shared by the primary camera, glossy surfaces and
//! the sun. Regenerate a staggered subset of directions as the wind moves.
use crate::pipeline::{HDR, bind};
use crate::profile::{Stage, Timings};
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};
use wgpu::{BindingResource as R, *};

const WIDTH: u32 = 2048;
const HEIGHT: u32 = 640;
const MIPS: u32 = 7;
const VOLUME: u32 = 128;
const NOISE: &str = include_str!("shaders/cloud_noise.wgsl");
const INTEGRATE: &str = include_str!("shaders/clouds.wgsl");
const FILTER: &str = include_str!("shaders/cloud_filter.wgsl");
const RESOLVE: &str = include_str!("shaders/cloud_resolve.wgsl");

fn kernel(device: &Device, code: &'static str, entry: &str) -> ComputePipeline {
    device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: Some(entry),
        layout: None,
        module: &device.create_shader_module(ShaderModuleDescriptor {
            label: Some(entry),
            source: ShaderSource::Wgsl(code.into()),
        }),
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    })
}
pub fn noise(device: &Device, queue: &Queue) -> TextureView {
    let field = device
        .create_texture(&TextureDescriptor {
            label: Some("Periodic cloud noise"),
            size: Extent3d {
                width: VOLUME,
                height: VOLUME,
                depth_or_array_layers: VOLUME,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D3,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default());
    let bake = kernel(device, NOISE, "bake");
    let group = bind(
        device,
        &bake.get_bind_group_layout(0),
        &[R::TextureView(&field)],
    );
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Bake cloud noise once"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&bake);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(VOLUME / 4, VOLUME / 4, VOLUME / 4);
    }
    queue.submit([encoder.finish()]);
    field
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Update {
    wind_eye: Vec4,
    sun: Vec4,
    tile: [u32; 4],
    extent: [u32; 4],
}

#[derive(Default)]
struct Timeline {
    previous: [f64; 16],
    latest: [f64; 16],
}
impl Timeline {
    fn advance(&mut self, tile: [u32; 4], time: f64) -> [f32; 16] {
        if tile[0] == 1 {
            self.previous.fill(time);
            self.latest.fill(time);
        } else {
            let i = (tile[3] * 4 + tile[2]) as usize;
            self.previous[i] = self.latest[i];
            self.latest[i] = time;
        }
        let common = self.latest.iter().copied().fold(time, f64::min);
        std::array::from_fn(|i| {
            let dt = self.latest[i] - self.previous[i];
            if dt <= 0. {
                1.
            } else {
                ((common - self.previous[i]) / dt).clamp(0., 1.) as f32
            }
        })
    }
}

/// Clock, sun and eye are the only changing inputs to each cloud ray.
/// Once every cell holds the same sample on both sides of its time interval,
/// repeating it would only rewrite identical history, radiance and mipmaps.
#[derive(Default)]
struct StableTiles {
    time: f64,
    count: u8,
}
impl StableTiles {
    fn reuse(&mut self, time: f64, same_view: bool, full: bool) -> bool {
        if full {
            self.time = time;
            self.count = 32;
        } else if !same_view || time != self.time {
            self.time = time;
            self.count = 1;
        } else if self.count < 32 {
            self.count += 1;
        } else {
            return true;
        }
        false
    }
}

pub struct Clouds {
    pub view: TextureView,
    integrate: ComputePipeline,
    field: BindGroup,
    resolve: ComputePipeline,
    samples: BindGroup,
    weights: Buffer,
    times: Timeline,
    filter: ComputePipeline,
    mips: Vec<BindGroup>,
    params: Buffer,
    pub active: bool,
    pub seconds: f64,
    pub invalid: bool,
    center: Vec3,
    sun: Vec4,
    phase: u32,
    last_light: f64,
    stationary: StableTiles,
}
fn tile(phase: u32, full: bool) -> [u32; 4] {
    if full {
        return [1, 1, 0, 0];
    }
    // Bayer order visits each 4x4 cell once per cycle.
    let p = [0, 10, 2, 8, 5, 15, 7, 13, 1, 11, 3, 9, 4, 14, 6, 12][(phase % 16) as usize];
    [4, 4, p % 4, p / 4]
}
impl Clouds {
    pub fn new(device: &Device, noise: &TextureView, linear: &Sampler) -> Self {
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Cloud radiance and solar transmission"),
            size: Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: MIPS,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: HDR,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let slice = |level| {
            texture.create_view(&TextureViewDescriptor {
                base_mip_level: level,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let params = device.create_buffer(&BufferDescriptor {
            label: Some("Wind and sun"),
            size: size_of::<Update>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let integrate = kernel(device, INTEGRATE, "integrate");
        let wrap = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            address_mode_w: AddressMode::Repeat,
            ..Default::default()
        });
        let history = device.create_buffer(&BufferDescriptor {
            label: Some("Two half-float cloud samples per direction"),
            size: u64::from(WIDTH * HEIGHT) * 16,
            usage: BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let field = bind(
            device,
            &integrate.get_bind_group_layout(0),
            &[
                params.as_entire_binding(),
                R::TextureView(noise),
                R::Sampler(&wrap),
                history.as_entire_binding(),
            ],
        );
        let resolve = kernel(device, RESOLVE, "resolve");
        let weights = device.create_buffer(&BufferDescriptor {
            label: Some("Wind interpolation weights"),
            size: 64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let samples = bind(
            device,
            &resolve.get_bind_group_layout(0),
            &[
                weights.as_entire_binding(),
                history.as_entire_binding(),
                R::TextureView(&slice(0)),
            ],
        );
        let filter = kernel(device, FILTER, "reduce");
        let layout = filter.get_bind_group_layout(0);
        let mips = (1..MIPS)
            .map(|level| {
                bind(
                    device,
                    &layout,
                    &[
                        R::TextureView(&slice(level - 1)),
                        R::Sampler(linear),
                        R::TextureView(&slice(level)),
                    ],
                )
            })
            .collect();
        Self {
            view: texture.create_view(&Default::default()),
            integrate,
            field,
            resolve,
            samples,
            weights,
            times: Timeline::default(),
            filter,
            mips,
            params,
            active: true,
            seconds: 0.,
            invalid: true,
            center: Vec3::ZERO,
            sun: Vec4::ZERO,
            phase: 0,
            last_light: 0.,
            stationary: StableTiles::default(),
        }
    }
    // The sun disk and surface shading see the cloud texture every frame.
    // Cached lighting needs a slower refresh without rebuilding geometry.
    pub fn relight(&mut self, reset: bool) -> bool {
        if !self.active {
            return false;
        }
        if reset || self.invalid || (self.seconds - self.last_light).abs() >= 1. {
            self.last_light = self.seconds;
            return true;
        }
        false
    }
    pub fn draw(
        &mut self,
        encoder: &mut CommandEncoder,
        timings: &mut Timings<'_>,
        queue: &Queue,
        focus: Vec3,
        sun: Vec4,
        dt: f32,
    ) {
        let time = self.seconds;
        let seconds = time as f32;
        self.seconds += f64::from(dt.clamp(0., 0.25));
        if !self.active {
            return;
        }
        let full =
            self.invalid || sun.distance(self.sun) > 0.1 || self.center.distance(focus) > 40.;
        if self
            .stationary
            .reuse(time, self.sun == sun && self.center == focus, full)
        {
            self.phase = self.phase.wrapping_add(1);
            return;
        }
        self.invalid = false;
        self.sun = sun;
        self.center = focus;
        if full {
            self.phase = 0;
        }
        let tile = tile(self.phase, full);
        let blend = self.times.advance(tile, time);
        queue.write_buffer(&self.weights, 0, bytemuck::bytes_of(&blend));
        self.phase = self.phase.wrapping_add(1);
        let update = Update {
            wind_eye: Vec4::new(
                focus.x * 0.001 - seconds * 0.012,
                focus.z * 0.001 + seconds * 0.004,
                0.,
                seconds * 0.0008,
            ),
            sun,
            tile,
            extent: [WIDTH, HEIGHT, 0, 0],
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&update));
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Volume clouds and filtering"),
            timestamp_writes: timings.compute(Stage::Clouds),
        });
        pass.set_pipeline(&self.integrate);
        pass.set_bind_group(0, &self.field, &[]);
        pass.dispatch_workgroups(WIDTH.div_ceil(8 * tile[0]), HEIGHT.div_ceil(8 * tile[1]), 1);
        pass.set_pipeline(&self.resolve);
        pass.set_bind_group(0, &self.samples, &[]);
        pass.dispatch_workgroups(WIDTH.div_ceil(8), HEIGHT.div_ceil(8), 1);
        pass.set_pipeline(&self.filter);
        for (i, group) in self.mips.iter().enumerate() {
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(
                (WIDTH >> (i + 1)).div_ceil(8),
                (HEIGHT >> (i + 1)).div_ceil(8),
                1,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_cloud_directions_are_refreshed() {
        assert_eq!(tile(0, true), [1, 1, 0, 0]);
        let mut seen = [false; 16];
        for i in 0..16 {
            let [sx, sy, x, y] = tile(i, false);
            assert!(x < sx && y < sy);
            seen[(x + y * sx) as usize] = true;
        }
        assert!(seen.into_iter().all(|s| s));
    }
    #[test]
    fn paused_clouds_wait_for_both_samples_of_every_tile_and_resume_in_phase() {
        let mut stable = StableTiles::default();
        assert!(!stable.reuse(0., false, true));
        assert!(stable.reuse(0., true, false));
        for i in 0..32 {
            assert!(!stable.reuse(0.1, i != 0, false));
        }
        assert!(stable.reuse(0.1, true, false));
        assert!(!stable.reuse(0.1, false, false));
        assert!(!stable.reuse(0.1, true, true));
        assert!(!stable.reuse(0.2, true, false));
    }
    #[test]
    fn cloud_shaders_validate_on_webgpu() {
        for code in [NOISE, INTEGRATE, RESOLVE, FILTER] {
            let m = naga::front::wgsl::parse_str(code)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(code)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&m)
            .unwrap();
        }
    }
    #[test]
    fn wind_resolves_to_one_instant_even_at_variable_fps() {
        let mut timeline = Timeline::default();
        let mut time = 17.5;
        for i in 0..75 {
            time += if i % 3 == 0 { 0.024 } else { 0.012 };
            let weights = timeline.advance(tile(i, i == 0 || i == 39), time);
            let expected = timeline.latest.iter().copied().fold(time, f64::min);
            for (j, weight) in weights.iter().enumerate() {
                let blended = timeline.previous[j]
                    + (timeline.latest[j] - timeline.previous[j]) * f64::from(*weight);
                assert!((blended - expected).abs() < 1e-6);
            }
        }
    }
}
