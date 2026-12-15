//! Local HDR reflections. A color cube and a tangent plane cube share an
//! origin. All six faces update together so moving objects never straddle
//! two different capture times.
use crate::pipeline::{BASE, COAT, DEPTH, HDR, bind, copyable_target, target};
use crate::profile::{Stage, Timings};
use glam::{Mat4, Vec3, Vec4};
use wgpu::*;

pub(crate) const SIZE: u32 = 512;
const LEVELS: u32 = SIZE.ilog2() + 1;
pub const FACES: usize = 6;
const FILTER: &str = include_str!("shaders/reflection_filter.wgsl");

pub fn views(center: Vec3) -> [Mat4; FACES] {
    // As in the main view, the near plane maps to 1 and the far plane to 0.
    let projection = Mat4::perspective_lh(std::f32::consts::FRAC_PI_2, 1., 90., 0.025);
    [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ]
    .map(|axis| {
        let up = if axis.y != 0. {
            Vec3::Z * -axis.y
        } else {
            Vec3::Y
        };
        projection * Mat4::look_to_lh(center, axis, up)
    })
}

pub struct Surfaces {
    pub colors: [TextureView; 4],
    pub depth: TextureView,
    pub gbuffer: BindGroup,
}

pub struct Reflections {
    pub color: TextureView,
    pub planes: TextureView,
    pub nearest: Sampler,
    pub faces: [[TextureView; 2]; FACES],
    pub surfaces: [Surfaces; FACES],
    filter: ComputePipeline,
    mips: Vec<BindGroup>,
    pub schedule: Schedule,
}
impl Reflections {
    pub fn new(device: &Device, linear: &Sampler, gbuffer: &BindGroupLayout) -> Self {
        let readback = if cfg!(test) {
            TextureUsages::COPY_SRC
        } else {
            TextureUsages::empty()
        };
        let color = device.create_texture(&TextureDescriptor {
            label: Some("Local reflection radiance and coverage"),
            size: Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: FACES as u32,
            },
            mip_level_count: LEVELS,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: HDR,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::STORAGE_BINDING
                | readback,
            view_formats: &[],
        });
        let planes = copyable_target(
            device,
            "Local reflection planes",
            SIZE,
            SIZE,
            FACES as u32,
            HDR,
            readback,
        );
        let cube = |tex: &Texture| {
            tex.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::Cube),
                ..Default::default()
            })
        };
        let faces = std::array::from_fn(|face| {
            [&color, &planes].map(|tex| {
                tex.create_view(&TextureViewDescriptor {
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: face as u32,
                    array_layer_count: Some(1),
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
        });
        let filter = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Filter local reflections"),
            module: &device.create_shader_module(ShaderModuleDescriptor {
                label: Some("Reflection filter"),
                source: ShaderSource::Wgsl(FILTER.into()),
            }),
            layout: None,
            entry_point: Some("blur"),
            compilation_options: Default::default(),
            cache: None,
        });
        let layout = filter.get_bind_group_layout(0);
        let mip = |level, dimension| {
            color.create_view(&TextureViewDescriptor {
                dimension: Some(dimension),
                base_mip_level: level,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let mips = (1..LEVELS)
            .map(|level| {
                bind(
                    device,
                    &layout,
                    &[
                        BindingResource::TextureView(&mip(level - 1, TextureViewDimension::Cube)),
                        BindingResource::Sampler(linear),
                        BindingResource::TextureView(&mip(level, TextureViewDimension::D2Array)),
                    ],
                )
            })
            .collect();
        let surfaces = std::array::from_fn(|_| {
            let image = |format| {
                target(device, "Reflection surface", SIZE, SIZE, 1, format)
                    .create_view(&Default::default())
            };
            let colors = [BASE, HDR, HDR, COAT].map(image);
            let depth = image(DEPTH);
            let inputs = bind(
                device,
                gbuffer,
                &[&colors[0], &colors[1], &colors[2], &depth, &colors[3]]
                    .map(BindingResource::TextureView),
            );
            Surfaces {
                colors,
                depth,
                gbuffer: inputs,
            }
        });
        Self {
            color: cube(&color),
            planes: cube(&planes),
            faces,
            surfaces,
            nearest: device.create_sampler(&SamplerDescriptor::default()),
            filter,
            mips,
            schedule: Schedule::default(),
        }
    }

    pub fn filter(&self, encoder: &mut CommandEncoder, timings: &mut Timings<'_>) {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Local reflection mips"),
            timestamp_writes: timings.compute(Stage::ReflectionFilter),
        });
        pass.set_pipeline(&self.filter);
        for (i, group) in self.mips.iter().enumerate() {
            let groups = (SIZE >> (i + 1)).div_ceil(8);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(groups, groups, FACES as u32);
        }
    }
}

#[derive(Default)]
pub struct Schedule {
    sun: Vec4,
    pending: bool,
}
impl Schedule {
    // Refresh immediately after motion stops. For a slow continuous change
    // in the sun direction only render when the accumulated difference matters.
    pub fn needs_update(&mut self, geometry: bool, sun: Vec4, moving: bool, refine: bool) -> bool {
        let needed = geometry
            || self.sun.distance(sun) > 0.035
            || (!moving && (self.sun != sun || (refine && self.pending)));
        if needed {
            self.pending = geometry || moving || self.sun != sun;
            self.sun = sun;
        }
        needed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_follows_motion_then_sleeps() {
        let mut schedule = Schedule::default();
        let sun = Vec4::Y;
        assert!(schedule.needs_update(true, sun, false, false));
        assert!(!schedule.needs_update(false, sun, false, false));
        assert!(schedule.needs_update(false, sun, false, true));
        assert!(!schedule.needs_update(false, sun, false, true));
        let shifted = sun + 0.01 * Vec4::X;
        assert!(!schedule.needs_update(false, shifted, true, false));
        assert!(schedule.needs_update(false, shifted, false, false));
        assert!(schedule.needs_update(false, shifted, false, true));
        assert!(schedule.needs_update(false, Vec4::X, true, false));
        assert!(schedule.needs_update(true, Vec4::X, false, false));
    }
    #[test]
    fn cube_face_orientation_matches_filter() {
        let origin = Vec3::new(-3., 2., 0.7);
        let (u, v) = (0.4, 0.6);
        let directions = [
            [1., -v, -u],
            [-1., -v, u],
            [u, 1., v],
            [u, -1., -v],
            [u, -v, 1.],
            [-u, -v, -1.],
        ];
        for (clip, ray) in views(origin).into_iter().zip(directions) {
            let point = clip.project_point3(origin + Vec3::from(ray));
            assert!((point.x - u).abs() < 1e-5 && (point.y + v).abs() < 1e-5);
            assert!((0.0..1.0).contains(&point.z));
            let farther = clip.project_point3(origin + Vec3::from(ray) * 50.);
            assert!(farther.z > 0. && farther.z < point.z);
        }
    }
    #[test]
    fn filter_uses_webgpu_core() {
        let m = naga::front::wgsl::parse_str(FILTER)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(FILTER)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&m)
        .unwrap();
    }
}
