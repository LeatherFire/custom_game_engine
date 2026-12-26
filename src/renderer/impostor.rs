//! Camera-only, relightable tree impostors. One lazy GPU bake per eligible
//! model, regardless of the number, orientation or tint of its instances.
use super::{Frame, InstanceData};
use crate::{assets::Geometry, mesh::Mesh, pipeline::*, vertices::Inputs, wind::Plant};
use bytemuck::{Zeroable, bytes_of, cast_slice};
use glam::{Mat4, Vec3, Vec4};
use std::{ops::Range, sync::OnceLock};
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    *,
};

const VIEWS: u32 = 32;
const ROWS: u32 = 3;
const TILE: [u32; 2] = [80, 160];
const MIPS: u32 = 4;
const PITCH: f32 = 9_f32.to_radians();
const STRIPS: u32 = 8;
const GRID: Vec4 = Vec4::new(VIEWS as f32, ROWS as f32, PITCH, STRIPS as f32);

pub(crate) struct Tree {
    bounds: Vec4,
    atlas: OnceLock<BindGroup>,
}

impl Tree {
    pub fn new(plant: Option<(Plant, f32)>, meshes: &[Mesh]) -> Option<Box<Self>> {
        let (Plant::Tree, top) = plant? else {
            return None;
        };
        // The compact atlas cannot represent transmission, emissive maps
        // or a second specular lobe. Keep these models on ordinary LOD.
        if meshes.iter().any(|m| {
            let mat = &m.material;
            mat.transmission != 0.
                || mat.alpha_cutoff == -2.
                || mat.diffuse_transmission > 0.
                || mat.coat[0] != 0.
                || mat.emissive != [0.; 3]
                || mat.emissive_map.is_some()
        }) || meshes.iter().map(|m| m.indices.len()).sum::<usize>() < 3 * 512
        {
            return None;
        }
        let mut bottom = top;
        let mut radius = 0_f32;
        for v in meshes.iter().flat_map(|m| &m.vertices) {
            let [x, y, z] = v.position;
            bottom = bottom.min(y);
            radius = radius.max(x * x + z * z);
        }
        let radius = radius.sqrt();
        let half = (top - bottom) * 0.5;
        if !half.is_finite() || radius < half * 0.025 || radius > half || half <= 1e-5 {
            return None;
        }
        // Conservative orthographic half-extents for all capture angles.
        let bounds = Vec4::new(
            radius * 1.04,
            (half + radius * PITCH.sin()) * 1.025,
            (radius + half * PITCH.sin()) * 1.01,
            bottom + half,
        );
        Some(Box::new(Self {
            bounds,
            atlas: OnceLock::new(),
        }))
    }

    pub fn fraction(&self, pixels: f32, eye: Vec3, model: Mat4, id: u32) -> f32 {
        if pixels >= 94. {
            return 0.;
        }
        // Scene transforms are yaw and scale. Sheared, mirrored or stretched
        // trees need a different normal transform and projection footprint.
        let scales = Vec3::new(
            model.x_axis.length(),
            model.y_axis.length(),
            model.z_axis.length(),
        );
        if scales.min_element() <= 0.
            || scales.max_element() > scales.min_element() * 1.001
            || model.y_axis.y <= 0.
            || model.determinant() <= 0.
        {
            return 0.;
        }
        let delta = eye - model.transform_point3(Vec3::Y * self.bounds.w);
        let slope = delta.normalize_or_zero().y.abs();
        let phase = id.wrapping_mul(0x9e3779b9) as f32 / u32::MAX as f32;
        let smooth = |x: f32| {
            let u = x.clamp(0., 1.);
            u * u * (3. - 2. * u)
        };
        let near = 84. + 10. * phase;
        let far = 63. + 6. * phase;
        smooth((near - pixels) / (near - far))
            * smooth((PITCH.sin() - slope) / (PITCH.sin() - 0.10))
    }

    /// Enclose the entire support strip for every azimuth, the maximum
    /// vertical tilt, wind and the fragment shader's ray depth correction.
    /// During a fade the caller also includes the original tree bounds.
    pub(super) fn occlusion_bounds(&self) -> (Vec3, Vec3) {
        let b = self.bounds;
        let center = Vec3::Y * b.w;
        let radius = b.x.hypot(b.y * PITCH.sin());
        let support = Vec3::new(radius, b.y, radius);
        let wind = Plant::Tree.padding(center - support, center + support);
        // The normalised depth channel is filtered with coverage. Include
        // room for UNORM rounding and the small allowed scale mismatch.
        let extent = support + wind + Vec3::splat(1.05 * b.z);
        (center - extent, center + extent)
    }

    fn bake(
        &self,
        device: &Device,
        queue: &Queue,
        pipes: &Pipelines,
        meshes: &[Geometry],
    ) -> BindGroup {
        #[cfg(target_os = "macos")]
        let _bake = crate::load::span(|r, d| {
            r.atlases += 1;
            r.bake += d;
        });
        let uniform = |bytes: &[u8], usage| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some("Tree capture constants"),
                contents: bytes,
                usage,
            })
        };
        let frame = Frame {
            viewport: self.bounds,
            grid: GRID,
            ..Frame::zeroed()
        };
        let rest = InstanceData {
            model: Mat4::IDENTITY,
            previous: Mat4::IDENTITY,
            tint: Vec4::ONE,
            params: Vec4::new(1., 1., 0., 0.),
            ..InstanceData::zeroed()
        };
        let instance = uniform(bytes_of(&rest), BufferUsages::STORAGE);
        let lights = uniform(bytes_of(&super::GpuLights::zeroed()), BufferUsages::UNIFORM);
        let view = bind(
            device,
            &pipes.frame,
            &[
                uniform(bytes_of(&frame), BufferUsages::UNIFORM).as_entire_binding(),
                instance.as_entire_binding(),
                instance.as_entire_binding(),
                lights.as_entire_binding(),
            ],
        );
        // Shader binding zero shares the six-vec4 Material layout.
        let params = uniform(
            cast_slice(&[
                self.bounds,
                GRID,
                Vec4::ZERO,
                Vec4::ZERO,
                Vec4::ZERO,
                Vec4::ZERO,
            ]),
            BufferUsages::UNIFORM,
        );
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
        let (width, height) = (TILE[0] * VIEWS, TILE[1] * ROWS);
        let maps = TREE_MAPS.map(|format| {
            device.create_texture(&TextureDescriptor {
                label: Some("Tree impostor material"),
                size: Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                dimension: TextureDimension::D2,
                format,
                mip_level_count: MIPS,
                sample_count: 1,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        });
        let views = |level, count| {
            maps.each_ref().map(|t| {
                t.create_view(&TextureViewDescriptor {
                    base_mip_level: level,
                    mip_level_count: Some(count),
                    ..Default::default()
                })
            })
        };
        let bindings = |[a, b, c]: &[TextureView; 3]| {
            bind(
                device,
                &pipes.tree_layout,
                &[
                    params.as_entire_binding(),
                    BindingResource::Sampler(&sampler),
                    BindingResource::TextureView(a),
                    BindingResource::TextureView(b),
                    BindingResource::TextureView(c),
                ],
            )
        };
        let depth = target(device, "Tree capture depth", width, height, 1, DEPTH)
            .create_view(&Default::default());
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let targets = views(0, 1);
            let mut rp = pass(
                &mut encoder,
                "Bake tree views",
                &targets.each_ref(),
                Some((&depth, DepthMode::Perspective)),
                false,
                None,
            );
            rp.set_pipeline(&pipes.tree_bake);
            rp.set_bind_group(0, &view, &[]);
            for mesh in meshes {
                mesh.vertex.bind(&mut rp, Inputs::Surface);
                rp.set_bind_group(1, &mesh.material, &[]);
                rp.set_index_buffer(mesh.index.slice(..), mesh.index_format);
                rp.draw_indexed(0..mesh.count, 0, 0..VIEWS * ROWS);
            }
        }
        for mip in 1..MIPS {
            let targets = views(mip, 1);
            let input = bindings(&views(mip - 1, 1));
            let mut rp = pass(
                &mut encoder,
                "Filter tree atlas",
                &targets.each_ref(),
                None,
                false,
                None,
            );
            rp.set_pipeline(&pipes.tree_mips);
            rp.set_bind_group(0, &view, &[]);
            rp.set_bind_group(1, &input, &[]);
            rp.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
        bindings(&views(0, MIPS))
    }
}

pub(super) struct Group<'a> {
    pub meshes: &'a [Geometry],
    pub tree: &'a Tree,
    pub items: Vec<(u32, InstanceData)>,
}

pub(super) struct Draw<'a> {
    meshes: &'a [Geometry],
    atlas: &'a BindGroup,
    cards: Range<u32>,
    fading: Range<u32>,
}

impl<'a> Group<'a> {
    pub fn prepare(
        mut self,
        device: &Device,
        queue: &Queue,
        pipes: &Pipelines,
        instances: &mut Vec<InstanceData>,
    ) -> Draw<'a> {
        let atlas = self
            .tree
            .atlas
            .get_or_init(|| self.tree.bake(device, queue, pipes, self.meshes));
        // The first subrange is shared by the complementary mesh draw.
        self.items
            .sort_unstable_by_key(|(id, item)| (item.params.z <= -1., *id));
        let start = instances.len() as u32;
        let n = self.items.partition_point(|(_, item)| item.params.z > -1.) as u32;
        instances.extend(self.items.into_iter().map(|(_, item)| item));
        Draw {
            meshes: self.meshes,
            atlas,
            cards: start..instances.len() as u32,
            fading: start..start + n,
        }
    }
}

fn last_level(mesh: &Geometry) -> Range<u32> {
    mesh.lod.as_ref().map_or(0..mesh.count, |levels| {
        levels[crate::lod::STEPS - 1].clone()
    })
}

impl Draw<'_> {
    pub fn record(&self, pass: &mut RenderPass, pipes: &Pipelines) {
        if !self.fading.is_empty() {
            pass.set_pipeline(&pipes.tree_fade);
            for m in self.meshes {
                m.vertex.bind(pass, Inputs::Surface);
                pass.set_bind_group(1, &m.material, &[]);
                pass.set_index_buffer(m.index.slice(..), m.index_format);
                pass.draw_indexed(last_level(m), 0, self.fading.clone());
            }
        }
        pass.set_pipeline(&pipes.tree_draw);
        pass.set_bind_group(1, self.atlas, &[]);
        pass.draw(0..6 * STRIPS, self.cards.clone());
    }

    pub fn count(&self, counts: &mut [u32; 2], triangles: &mut (u64, u64)) {
        let n = self.cards.len() as u32;
        let fading = self.fading.len() as u32;
        counts[0] += n - fading;
        counts[1] += fading;
        triangles.0 += u64::from(n) * u64::from(STRIPS * 2);
        for m in self.meshes {
            triangles.0 += u64::from(fading) * (last_level(m).len() / 3) as u64;
            triangles.1 += u64::from(n) * u64::from(m.count / 3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pine() -> Tree {
        Tree {
            bounds: Vec4::new(3., 10., 5., 8.),
            atlas: OnceLock::new(),
        }
    }

    #[test]
    fn continuous_transition_is_staggered_and_reversible() {
        let tree = pine();
        let eye = Vec3::new(0., 8., 150.);
        let weight = |p, id| tree.fraction(p, eye, Mat4::IDENTITY, id);
        assert_eq!(weight(60., 1), 1.);
        assert_eq!(weight(100., 1), 0.);
        assert_ne!(weight(76., 1), weight(76., 2));
        let mut last = 1.;
        for step in 0..=400 {
            let w = weight(60. + step as f32 * 0.1, 5);
            assert!(w <= last && last - w < 0.01);
            last = w;
        }
        assert_eq!(last, 0.);
    }

    #[test]
    fn steep_or_stretched_tree_keeps_its_mesh() {
        let t = pine();
        let eye = Vec3::new(0., 8., 100.);
        let weight = |angle: f32| {
            t.fraction(
                30.,
                eye + Vec3::Y * 100. * angle.to_radians().tan(),
                Mat4::IDENTITY,
                1,
            )
        };
        assert_eq!(weight(0.), 1.);
        assert_eq!(weight(12.), 0.);
        assert_eq!(weight(-12.), 0.);
        assert!((0.05..0.95).contains(&weight(7.)));
        for s in [Vec3::new(1., 1.5, 1.), Vec3::new(-1., 1., 1.), Vec3::ZERO] {
            assert_eq!(t.fraction(30., eye, Mat4::from_scale(s), 1), 0.);
        }
    }

    #[test]
    fn capture_tiles_contain_the_whole_pine_at_each_inclination() {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/nature/pine.glb"
        ))
        .unwrap();
        let mut parts = crate::mesh::load(&bytes, |_| None).unwrap();
        let top = parts
            .iter()
            .flat_map(|m| &m.vertices)
            .map(|v| v.position[1])
            .fold(0., f32::max);
        let plant = Some((Plant::Tree, top));
        let tree = Tree::new(plant, &parts).unwrap();
        assert!(tree.atlas.get().is_none());
        assert!(TILE.iter().all(|x| x.is_multiple_of(1 << (MIPS - 1))));
        let b = tree.bounds;
        for v in parts.iter().flat_map(|m| &m.vertices) {
            let [x, y, z] = v.position;
            let r = x.hypot(z);
            let dy = (y - b.w).abs();
            assert!(r < b.x && dy + r * PITCH.sin() < b.y && r + dy * PITCH.sin() < b.z);
        }
        assert!(Tree::new(Some((Plant::Frond, top)), &parts).is_none());
        parts[0].material.transmission = 0.5;
        assert!(Tree::new(plant, &parts).is_none());
        parts[0].material.transmission = 0.;
        parts[0].material.alpha_cutoff = -2.;
        assert!(Tree::new(plant, &parts).is_none());
    }
}
