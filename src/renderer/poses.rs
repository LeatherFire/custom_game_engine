//! One palette per instance and rig. Only mutable streams are per-instance.
//! Every view uses the same vertex buffers, including retained shadow updates.
use super::Geometry;
use crate::{
    mesh::Vertex,
    pipeline::bind,
    profile::{Stage, Timings},
    scene::Playback,
    skin::{Key, Pose, Rig, Skin},
};
use glam::{Mat4, Vec3};
use hecs::Entity;
use std::{collections::HashMap, sync::Arc};
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    *,
};

pub(super) struct Footing<'a>(
    pub &'a crate::physics::Physics,
    pub &'a crate::scene::Object,
);

struct JointBounds {
    index: usize,
    center: Vec3,
    radius: Vec3,
}

pub(crate) struct Source {
    rig: Arc<Rig>,
    influences: Buffer,
    bounds: Vec<JointBounds>,
    count: u32,
}

impl Source {
    pub fn new(device: &Device, skin: Skin, vertices: &[Vertex]) -> Result<Box<Self>, String> {
        let count = u32::try_from(vertices.len()).map_err(|_| "Too many skinned vertices")?;
        let limits = device.limits();
        let max = limits.max_storage_buffer_binding_size as usize;
        if skin.weights.len() != vertices.len()
            || size_of_val(vertices) > max
            || skin.rig.joint_count() * 64 > max
            || count.div_ceil(64) > limits.max_compute_workgroups_per_dimension
        {
            return Err("Skin is incomplete or exceeds GPU buffer limits".into());
        }
        let far = Vec3::splat(f32::INFINITY);
        let mut ranges = vec![(far, -far); skin.rig.joint_count()];
        for (v, w) in vertices.iter().zip(&skin.weights) {
            let p = Vec3::from(v.position);
            for (joint, weight) in w.joints.into_iter().zip(w.weights) {
                if weight > 0. {
                    let (lo, hi) = &mut ranges[joint as usize];
                    *lo = lo.min(p);
                    *hi = hi.max(p);
                }
            }
        }
        let bounds = ranges
            .into_iter()
            .enumerate()
            .filter_map(|(index, (lo, hi))| {
                lo.is_finite().then_some(JointBounds {
                    index,
                    center: (lo + hi) * 0.5,
                    radius: (hi - lo) * 0.5,
                })
            })
            .collect();
        let influences = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Joint indices and weights"),
            contents: bytemuck::cast_slice(&skin.weights),
            usage: BufferUsages::STORAGE,
        });
        Ok(Box::new(Self {
            rig: skin.rig,
            influences,
            bounds,
            count,
        }))
    }

    // Positive normalized weights keep each vertex in the convex hull of its
    // joint transforms. Bound that hull without mapping the GPU output.
    fn extent(&self, palette: &[Mat4]) -> (Vec3, Vec3) {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for b in &self.bounds {
            let m = palette[b.index];
            let center = m.transform_point3(b.center);
            let radius = m.x_axis.truncate().abs() * b.radius.x
                + m.y_axis.truncate().abs() * b.radius.y
                + m.z_axis.truncate().abs() * b.radius.z;
            lo = lo.min(center - radius);
            hi = hi.max(center + radius);
        }
        let margin = (lo.abs().max(hi.abs()) + Vec3::ONE) * 1e-5;
        (lo - margin, hi + margin)
    }
}

struct Palette {
    rig: Arc<Rig>,
    matrices: Vec<Mat4>,
    buffer: Buffer,
}

struct Part {
    index: usize,
    palette: usize,
    group: BindGroup,
    groups: u32,
}

struct Instance {
    meshes: Vec<Geometry>,
    palettes: Vec<Palette>,
    parts: Vec<Part>,
    key: Option<Key>,
    changed: bool,
}

impl Instance {
    fn new(device: &Device, pipeline: &ComputePipeline, meshes: &[Geometry]) -> Self {
        let layout = pipeline.get_bind_group_layout(0);
        let mut palettes: Vec<Palette> = Vec::new();
        let mut parts = Vec::new();
        let meshes = meshes
            .iter()
            .enumerate()
            .map(|(index, m)| {
                let mut copy = m.instance_part();
                if let Some(s) = &m.skin {
                    let palette = palettes
                        .iter()
                        .position(|p| Arc::ptr_eq(&p.rig, &s.rig))
                        .unwrap_or_else(|| {
                            let buffer = device.create_buffer(&BufferDescriptor {
                                label: Some("Joint matrices"),
                                size: (s.rig.joint_count() * 64) as u64,
                                usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                                mapped_at_creation: false,
                            });
                            palettes.push(Palette {
                                rig: s.rig.clone(),
                                matrices: Vec::new(),
                                buffer,
                            });
                            palettes.len() - 1
                        });
                    let pose = device.create_buffer(&BufferDescriptor {
                        label: Some("Posed vertices and previous positions"),
                        size: u64::from(s.count) * 52,
                        usage: BufferUsages::STORAGE
                            | BufferUsages::VERTEX
                            | if cfg!(test) {
                                BufferUsages::COPY_SRC
                            } else {
                                BufferUsages::empty()
                            },
                        mapped_at_creation: false,
                    });
                    let group = bind(
                        device,
                        &layout,
                        &[
                            m.vertex.storage.as_entire_binding(),
                            s.influences.as_entire_binding(),
                            palettes[palette].buffer.as_entire_binding(),
                            pose.as_entire_binding(),
                        ],
                    );
                    copy.vertex.pose = Some(pose);
                    parts.push(Part {
                        index,
                        palette,
                        group,
                        groups: s.count.div_ceil(64),
                    });
                }
                copy
            })
            .collect();
        Self {
            meshes,
            palettes,
            parts,
            key: None,
            changed: false,
        }
    }

    fn update(
        &mut self,
        queue: &Queue,
        source: &[Geometry],
        playback: Option<&mut Playback>,
        footing: Option<Footing<'_>>,
        paused: bool,
    ) -> Result<bool, String> {
        let mut playback = playback;
        if let Some(p) = &mut playback {
            p.prepare_frame(self.palettes.iter().map(|p| p.rig.as_ref()), paused)?;
        }
        let key = playback.as_deref().map(Playback::key).unwrap_or_default();
        self.changed = self.key.as_ref() != Some(&key);
        for part in &self.parts {
            self.meshes[part.index].vertex.history = self.changed && self.key.is_some();
        }
        if self.changed {
            for (i, p) in self.palettes.iter_mut().enumerate() {
                let pose = playback
                    .as_ref()
                    .map_or_else(Pose::default, |a| a.pose(i, 0.));
                p.rig.evaluate(pose, &mut p.matrices)?;
                if let Some(Footing(world, object)) = &footing {
                    // Rotate in model space, add the precise world offset only
                    // after conversion. All passes consume this same palette.
                    crate::skin::footing::plant(&mut p.matrices, |foot| {
                        let delta = object.transform.transform_vector3(foot).as_dvec3();
                        let point = object.position + glam::DVec3::new(delta.x, 0., delta.z);
                        world.floor_y(point).map(|y| (y - object.position.y) as f32)
                    });
                }
                queue.write_buffer(&p.buffer, 0, bytemuck::cast_slice(&p.matrices));
            }
            for part in &self.parts {
                let m = &mut self.meshes[part.index];
                let s = source[part.index].skin.as_ref().unwrap();
                (m.min, m.max) = s.extent(&self.palettes[part.palette].matrices);
            }
            self.key = Some(key);
        }
        Ok(self.changed)
    }
}

#[derive(Default)]
pub(crate) struct Poses {
    kernel: Option<ComputePipeline>,
    paused: bool,
    instances: HashMap<Entity, Instance>,
}

impl Poses {
    pub fn stats(&self, assets: &crate::assets::Assets) -> [u64; 5] {
        let mut stats = [self.instances.len() as u64, 0, 0, 0, 0];
        for s in assets
            .meshes
            .values()
            .flatten()
            .filter_map(|m| m.skin.as_ref())
        {
            stats[2] += s.influences.size();
        }
        for instance in self.instances.values() {
            for p in &instance.palettes {
                stats[1] += p.rig.joint_count() as u64;
                stats[3] += p.buffer.size();
            }
            for pose in instance
                .meshes
                .iter()
                .filter_map(|m| m.vertex.pose.as_ref())
            {
                stats[4] += pose.size();
            }
        }
        stats
    }

    pub fn begin(&mut self, scene: &crate::scene::Scene) {
        self.paused = scene.ui.paused;
        if scene.reset {
            self.instances.clear();
        } else if scene.models_changed {
            self.instances.retain(|e, _| scene.world.contains(*e));
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        entity: Entity,
        meshes: &[Geometry],
        playback: Option<&mut Playback>,
        footing: Option<Footing<'_>>,
    ) -> Result<bool, String> {
        if !meshes.iter().any(|m| m.skin.is_some()) {
            return if playback.is_some() {
                Err("Animation requires a skinned glTF model".into())
            } else {
                Ok(false)
            };
        }
        let pipeline = self.kernel.get_or_insert_with(|| {
            let module = device.create_shader_module(ShaderModuleDescriptor {
                label: Some("Skinning"),
                source: ShaderSource::Wgsl(include_str!("../shaders/skin.wgsl").into()),
            });
            device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some("Skinning"),
                layout: None,
                module: &module,
                entry_point: Some("skin"),
                compilation_options: Default::default(),
                cache: None,
            })
        });
        let instance = self
            .instances
            .entry(entity)
            .or_insert_with(|| Instance::new(device, pipeline, meshes));
        instance.update(queue, meshes, playback, footing, self.paused)
    }

    pub fn meshes(&self, entity: Entity) -> Option<&Vec<Geometry>> {
        if self.instances.is_empty() {
            return None;
        }
        self.instances.get(&entity).map(|p| &p.meshes)
    }

    pub fn dispatch(&self, encoder: &mut CommandEncoder, timings: &mut Timings) {
        if !self.instances.values().any(|p| p.changed) {
            return;
        }
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Shared skinning"),
            timestamp_writes: timings.compute(Stage::Skin),
        });
        pass.set_pipeline(self.kernel.as_ref().unwrap());
        for instance in self.instances.values().filter(|p| p.changed) {
            for part in &instance.parts {
                pass.set_bind_group(0, &part.group, &[]);
                pass.dispatch_workgroups(part.groups, 1, 1);
            }
        }
    }
}
