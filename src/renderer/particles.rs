//! Optional effects. One bounded instance buffer for the entire view. No
//! geometry in the shadow atlas, probes or reflection faces. Composited in
//! scene-linear HDR, after glass, before temporal filtering and exposure.
use super::*;
use crate::physics::{Particle, ParticleKind};
const MAX: usize = 768;
const CODE: &str = include_str!("../shaders/impact.wgsl");

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sprite {
    center: Vec4,
    axes: Vec4,
    data: Vec4,
}

pub(super) struct Particles {
    buffer: Buffer,
    group: BindGroup,
    pipeline: RenderPipeline,
    sprites: Vec<Sprite>,
}
impl Particles {
    pub fn new(device: &Device, depth: &TextureView) -> Self {
        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Impact plume"),
            source: ShaderSource::Wgsl(CODE.into()),
        });
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Impact plume"),
            layout: None,
            vertex: VertexState {
                module: &module,
                entry_point: Some("vertex"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("plume"),
                targets: &[Some(ColorTargetState {
                    format: HDR,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::COLOR,
                })],
                compilation_options: Default::default(),
            }),
            multiview: None,
            cache: None,
        });
        let buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Visible impacts"),
            size: (MAX * size_of::<Sprite>()) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = bind(
            device,
            &pipeline.get_bind_group_layout(0),
            &[buffer.as_entire_binding(), R::TextureView(depth)],
        );
        Self {
            buffer,
            group,
            pipeline,
            sprites: Vec::with_capacity(MAX),
        }
    }
    pub fn update<'a>(
        &mut self,
        queue: &Queue,
        particles: impl Iterator<Item = &'a Particle>,
        frame: &Frame,
        origin: DVec3,
    ) {
        use ParticleKind::*;
        self.sprites.clear();
        let clip = frame.clip;
        let sx = clip.row(0).truncate().length();
        let sy = clip.row(1).truncate().length();
        for a in particles {
            let center = clip * (a.position - origin).as_vec3().extend(1.);
            if center.w <= 0.05 || center.w > 500. {
                continue;
            }
            let age = a.progress();
            let (kind, radius) = match a.kind {
                Smoke => (0., a.scale * (0.36 + 1.8 * age.sqrt())),
                Fire => (1., a.scale * (0.4 + age.sqrt())),
                Flash => (2., a.scale * (0.58 + 0.52 * age)),
                Spark => (3., a.scale),
            };
            let extent = radius.min(center.w * 1.6);
            let mut x = Vec4::new(extent * sx, 0., 0., extent * sy);
            if a.kind == Spark {
                let tail = clip * a.velocity.as_vec3().extend(0.);
                let dir = Vec3::new(
                    (tail.x - center.x * tail.w / center.w) / sx,
                    (tail.y - center.y * tail.w / center.w) / sy,
                    0.,
                );
                let unit = dir.normalize_or(Vec3::Y);
                let streak = (dir.length() * 0.016).clamp(0.021, 0.32);
                x = Vec4::new(
                    unit.x * streak * sx,
                    unit.y * streak * sy,
                    -unit.y * radius * sx,
                    unit.x * radius * sy,
                );
            }
            let pad = x.abs();
            if center.x.abs() > center.w + pad.x + pad.z
                || center.y.abs() > center.w + pad.y + pad.w
            {
                continue;
            }
            self.sprites.push(Sprite {
                center,
                axes: x,
                data: Vec4::new(age, a.phase, kind, radius),
            });
            if self.sprites.len() == MAX {
                break;
            }
        }
        if !self.sprites.is_empty() {
            self.sprites
                .sort_unstable_by(|a, b| b.center.w.total_cmp(&a.center.w));
            queue.write_buffer(&self.buffer, 0, cast_slice(&self.sprites));
        }
    }
    pub fn draw(&self, encoder: &mut CommandEncoder, timings: &mut Timings<'_>, lit: &TextureView) {
        if self.sprites.is_empty() {
            return;
        }
        let mut rp = pass(
            encoder,
            "Soft particles",
            &[lit],
            None,
            true,
            timings.render(Stage::Transparency),
        );
        rp.set_pipeline(&self.pipeline);
        rp.set_bind_group(0, &self.group, &[]);
        rp.draw(0..6, 0..self.sprites.len() as u32);
    }
}
#[test]
fn damage_plume_webgpu_core() {
    let module =
        naga::front::wgsl::parse_str(CODE).unwrap_or_else(|e| panic!("{}", e.emit_to_string(CODE)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
}
