//! Three independently seeded, periodic deep-water spectra. Only the seeds
//! cross the CPU/GPU boundary. Rows, columns, slopes and foam stay on the GPU.
use super::{Stage, Timings, bind};
use wgpu::{util::DeviceExt, *};

const N: u32 = 256;
const BANDS: u32 = 3;
const LEVELS: u32 = N.ilog2() + 1;
const SAMPLES: u32 = N * N * BANDS;
pub(super) const WIDTH: [f32; 3] = [271., 49., 7.45];
pub(crate) const FFT: &str = include_str!("../shaders/fft.wgsl");
pub(crate) const MAP: &str = concat!(
    include_str!("../shaders/ocean_bands.wgsl"),
    include_str!("../shaders/ocean_map.wgsl")
);
pub(crate) const MIP: &str = include_str!("../shaders/ocean_mip.wgsl");

// Each entry represents a travelling mode, its negative is independent.
// Normalize by band so that changing fetch or heading does not change RMS.
fn modes(heading: f32) -> Vec<[f32; 4]> {
    use std::f32::consts::TAU;
    let mut rng = 0x95b2_1fd1u32;
    let mut random = || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        ((rng >> 8) as f32 + 0.5) / 16777216.
    };
    let mut out = vec![[0.; 4]; SAMPLES as usize];
    for (band, layer) in out.chunks_mut((N * N) as usize).enumerate() {
        let scale = TAU / WIDTH[band];
        let signed = |x: usize| ((x + 128) % 256) as f32 - 128.;
        let peak = [38., 5.4, 0.76][band];
        let rms = [0.419, 0.096, 0.0135][band];
        let widths = [0.48, 0.50, 0.51][band];
        let angle = if band == 0 { 0.19 } else { heading };
        let (sin, cos) = angle.sin_cos();
        let mut energy = 0.;
        for (i, m) in layer.iter_mut().enumerate() {
            let x = signed(i % 256) * scale;
            let z = signed(i / 256) * scale;
            let k = x.hypot(z);
            if k == 0. || i % 256 == 128 || i / 256 == 128 {
                continue;
            }
            let wavelength = TAU / k;
            if wavelength < [9., 1.48, 0.15][band] || wavelength > [138., 13., 1.94][band] {
                continue;
            }
            let along = (sin * x + cos * z) / k;
            let spread = ([11.2, 9.5, 3.1][band] * (along - 1.)).exp();
            // Log-normal energy per octave. A ring contains ~k² samples.
            let q = (wavelength / peak).ln() / widths;
            let amp = (-0.25 * q * q).exp() * spread.sqrt() / k;
            let r = (-2. * random().ln()).sqrt() * amp;
            let (s, c) = (TAU * random()).sin_cos();
            *m = [r * c, r * s, x, z];
            energy += 2. * r * r;
        }
        let gain = rms / energy.sqrt();
        for m in layer {
            m[0] *= gain;
            m[1] *= gain;
        }
    }
    out
}

pub(crate) fn layout(device: &Device) -> BindGroupLayout {
    use ShaderStages as S;
    crate::pipeline::layout(
        device,
        "Ocean field",
        &[
            (
                S::VERTEX_FRAGMENT,
                BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2Array,
                    multisampled: false,
                },
            ),
            (
                S::VERTEX_FRAGMENT,
                BindingType::Sampler(SamplerBindingType::Filtering),
            ),
        ],
    )
}
type Kernel = (ComputePipeline, BindGroup);
pub(super) struct Ocean {
    pub field: TextureView,
    pub sampler: Sampler,
    pub draw: BindGroup,
    clock: Buffer,
    horizontal: Kernel,
    vertical: Kernel,
    compose: Kernel,
    reduce: ComputePipeline,
    levels: Vec<BindGroup>,
}
impl Ocean {
    pub fn new(device: &Device, heading: f32) -> Self {
        use BindingResource as R;
        let storage = |label, size, usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let input = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Directional wave spectra"),
            contents: bytemuck::cast_slice(&modes(heading)),
            usage: BufferUsages::STORAGE,
        });
        let clock = storage(
            "Ocean time",
            16,
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );
        let scratch = storage("Ocean row transforms", input.size(), BufferUsages::STORAGE);
        let values = storage("Ocean displacement", input.size(), BufferUsages::STORAGE);
        let history = storage(
            "Whitecap and surface history",
            SAMPLES as u64 * 16,
            BufferUsages::STORAGE,
        );
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Displacement, slopes, variance and whitecaps"),
            size: Extent3d {
                width: N,
                height: N,
                depth_or_array_layers: 3 * BANDS,
            },
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::STORAGE_BINDING
                | TextureUsages::COPY_SRC,
            sample_count: 1,
            mip_level_count: LEVELS,
            view_formats: &[],
        });
        let field = texture.create_view(&Default::default());
        let view = |level| {
            texture.create_view(&TextureViewDescriptor {
                base_mip_level: level,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
        let draw = bind(
            device,
            &layout(device),
            &[R::TextureView(&field), R::Sampler(&sampler)],
        );
        let kernel = |src: &'static str, entry| {
            let module = device.create_shader_module(ShaderModuleDescriptor {
                label: Some(entry),
                source: ShaderSource::Wgsl(src.into()),
            });
            device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some(entry),
                layout: None,
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let h = kernel(FFT, "horizontal");
        let hg = bind(
            device,
            &h.get_bind_group_layout(0),
            &[
                clock.as_entire_binding(),
                input.as_entire_binding(),
                scratch.as_entire_binding(),
            ],
        );
        let v = kernel(FFT, "vertical");
        let vg = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Ocean column transforms"),
            layout: &v.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 2,
                    resource: scratch.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: values.as_entire_binding(),
                },
            ],
        });
        let c = kernel(MAP, "compose");
        let cg = bind(
            device,
            &c.get_bind_group_layout(0),
            &[
                clock.as_entire_binding(),
                values.as_entire_binding(),
                history.as_entire_binding(),
                R::TextureView(&view(0)),
            ],
        );
        let reduce = kernel(MIP, "reduce_map");
        let levels = (1..LEVELS)
            .map(|i| {
                bind(
                    device,
                    &reduce.get_bind_group_layout(0),
                    &[R::TextureView(&view(i - 1)), R::TextureView(&view(i))],
                )
            })
            .collect();
        Self {
            field,
            sampler,
            draw,
            clock,
            horizontal: (h, hg),
            vertical: (v, vg),
            compose: (c, cg),
            reduce,
            levels,
        }
    }
    pub fn advance(&self, queue: &Queue, seconds: f32, wind: f32, dt: f32) {
        queue.write_buffer(
            &self.clock,
            0,
            bytemuck::cast_slice(&[seconds, wind, dt, 0.]),
        );
    }
    pub fn simulate(&self, encoder: &mut CommandEncoder, timings: &mut Timings) {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Spectral ocean and whitecaps"),
            timestamp_writes: timings.compute(Stage::Ocean),
        });
        for (pipeline, group) in [&self.horizontal, &self.vertical] {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(N, BANDS, 1);
        }
        pass.set_pipeline(&self.compose.0);
        pass.set_bind_group(0, &self.compose.1, &[]);
        pass.dispatch_workgroups(N / 8, N / 8, BANDS);
        pass.set_pipeline(&self.reduce);
        for (i, group) in self.levels.iter().enumerate() {
            let n = (N >> (i + 1)).div_ceil(8);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(n, n, BANDS * 3);
        }
    }
}

#[cfg(test)]
#[path = "ocean_test.rs"]
mod tests;
