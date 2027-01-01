//! L09 · Fixed-resolution spot and cube faces in a retained depth layer.
//! Logical face indices stay contiguous in the light buffer. The underlying
//! tiles may be scattered, so retiring one lamp never moves its neighbours.
use super::*;
use crate::scene::{LightKind, LocalLight};

pub(super) const CAPACITY: usize = 16;
const SIDE: u32 = 4;
const RES: u32 = MAP_SIZE / SIDE;
const _: () = assert!(CAPACITY == (SIDE * SIDE) as usize && RES == 512);

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
pub(super) struct Projection {
    // Light-relative perspective, and the tile centre / half span in UV.
    matrix: Mat4,
    tile: Vec4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Key {
    id: u32,
    face: u8,
}
#[derive(Clone, Copy, Debug)]
struct Face {
    key: Key,
    // Matrices used to cull and draw opaque and masked geometry.
    clip: Mat4,
    tile: usize,
}

#[derive(Default)]
pub(super) struct Plan {
    faces: Vec<Face>,
}

// Keep exact geometry handles. IDs, bounding boxes, instance order or memory
// addresses alone cannot prove identical depth after a reload or a move.
#[derive(PartialEq)]
struct Caster {
    vertices: Buffer,
    pose: Option<Buffer>,
    index: Buffer,
    mask: Option<BindGroup>,
    transform: Mat4,
    height: f32,
    bend: Vec4,
}
impl Caster {
    fn from(mesh: &Geometry, item: InstanceData) -> Self {
        Self {
            vertices: mesh.vertex.storage.clone(),
            pose: mesh.vertex.pose.clone(),
            index: mesh.index.clone(),
            mask: mesh
                .masked
                .then(|| mesh.leaf_mask.as_ref().unwrap_or(&mesh.material).clone()),
            transform: item.model,
            height: item.tint.w,
            bend: item.wind,
        }
    }
}
struct Saved {
    key: Key,
    clip: Mat4,
    casters: Vec<Caster>,
    // Caster::bend already records the first dent. Only damaged casters
    // can also change depth via the otherwise unused history slot.
    second_dents: Vec<(usize, Vec4, f32, Option<MarkBlock>)>,
    wind: bool,
}
struct Update<'a> {
    face: Face,
    batches: Vec<Batch<'a>>,
}
#[derive(Default)]
pub(super) struct Work<'a> {
    updates: Vec<Update<'a>>,
    total: usize,
}
impl Work<'_> {
    pub(super) fn view_count(&self) -> usize {
        self.updates.len()
    }
    pub(super) fn upload(&self, queue: &Queue, views: &[(Buffer, BindGroup)], frame: &Frame) {
        for (update, (uniform, _)) in self.updates.iter().zip(views) {
            if !update.batches.is_empty() {
                let local = Frame {
                    clip: update.face.clip,
                    ..*frame
                };
                queue.write_buffer(uniform, 0, bytes_of(&local));
            }
        }
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub(super) struct Record {
    pub id: u32,
    pub faces: u32,
    pub drawn: u32,
}

pub(super) struct Atlas {
    depth: TextureView,
    clear: RenderPipeline,
    cache: [Option<Saved>; CAPACITY],
    wind_enabled: bool,
    pub records: Vec<Record>,
}

fn projection(light: &LocalLight, face: u8) -> (Mat4, f32) {
    let (dir, tan) = match light.kind {
        LightKind::Point => (
            [
                Vec3::X,
                Vec3::NEG_X,
                Vec3::Y,
                Vec3::NEG_Y,
                Vec3::Z,
                Vec3::NEG_Z,
            ][face as usize],
            1.,
        ),
        LightKind::Spot => (light.direction, light.outer_angle.tan()),
    };
    // Include an overlap beyond the cone / cube border. No tap of the
    // filtered compare can reach another lamp, even along the diagonal.
    let tan = tan * RES as f32 / (RES - 8) as f32;
    let far = light.range.max(1e-4);
    let near = (far * 0.0025).clamp(0.00001, 0.02).min(far * 0.125);
    let view = Mat4::look_to_rh(Vec3::ZERO, dir, up(dir));
    (
        Mat4::perspective_rh(tan.atan() * 2., 1., near, far) * view,
        2. * tan / RES as f32,
    )
}

fn tile_xy(tile: usize) -> (u32, u32) {
    ((tile as u32 % SIDE) * RES, (tile as u32 / SIDE) * RES)
}

impl Atlas {
    #[cfg(test)]
    pub(super) fn discard(&mut self) {
        self.cache.fill_with(|| None);
    }
    pub(super) fn new(device: &Device, depth: TextureView) -> Self {
        let clear = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Clear one local shadow tile"),
            layout: None,
            vertex: VertexState {
                module: &device.create_shader_module(ShaderModuleDescriptor {
                    label: Some("Local shadow depth reset"),
                    source: ShaderSource::Wgsl(include_str!("../shaders/shadow_clear.wgsl").into()),
                }),
                entry_point: Some("reset_tile"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: Some(DepthStencilState {
                format: DEPTH,
                depth_write_enabled: true,
                depth_compare: CompareFunction::Always,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: None,
            multiview: None,
            cache: None,
        });
        Self {
            depth,
            clear,
            wind_enabled: false,
            cache: std::array::from_fn(|_| None),
            records: Vec::new(),
        }
    }

    pub(super) fn assign(&mut self, lights: &[&LocalLight], gpu: &mut GpuLights) -> Plan {
        self.records.clear();
        let mut plan = Plan::default();
        // Only lights in the existing nearest-64 set compete for shadows.
        // No partial point cubes. Later spots can still fit leftover slots.
        let mut requested: Vec<_> = lights
            .iter()
            .enumerate()
            .filter(|(_, l)| l.shadow)
            .collect();
        requested.sort_unstable_by_key(|(_, l)| l.id);
        let mut accepted = Vec::new();
        let mut n = 0;
        for (index, l) in requested {
            let faces = if l.kind == LightKind::Point { 6 } else { 1 };
            if n + faces > CAPACITY {
                continue;
            }
            n += faces;
            self.records.push(Record {
                id: l.id,
                faces: faces as u32,
                drawn: 0,
            });
            accepted.push((index, l, faces));
        }
        // Retire stale owners before allocating any of the new faces.
        for entry in &mut self.cache {
            if entry.as_ref().is_some_and(|s| {
                !self
                    .records
                    .iter()
                    .any(|r| r.id == s.key.id && u32::from(s.key.face) < r.faces)
            }) {
                *entry = None;
            }
        }
        let mut used: [bool; CAPACITY] = std::array::from_fn(|i| self.cache[i].is_some());
        for (index, l, faces) in accepted {
            let item = &mut gpu.items[index];
            item.cone_pad.y = (plan.faces.len() + 1) as f32;
            for face in 0..faces as u8 {
                let key = Key { id: l.id, face };
                let tile = self
                    .cache
                    .iter()
                    .position(|s| s.as_ref().is_some_and(|s| s.key == key))
                    .or_else(|| used.iter().position(|x| !*x))
                    .expect("slot reserved");
                used[tile] = true;
                let (matrix, pitch) = projection(l, face);
                item.cone_pad.z = pitch;
                let (x, y) = tile_xy(tile);
                let half = 0.5 * RES as f32;
                gpu.shadow_clip[plan.faces.len()] = Projection {
                    matrix,
                    tile: Vec4::new(x as f32 + half, y as f32 + half, half, 1.) / MAP_SIZE as f32,
                };
                let clip = matrix * Mat4::from_translation(-item.pos_inv_range.truncate());
                plan.faces.push(Face { key, clip, tile });
            }
        }
        plan
    }

    /// Build an exact caster list only when depth could change. Original
    /// meshes are used even if hidden or simplified for the active camera.
    pub(super) fn prepare<'a>(
        &mut self,
        plan: Plan,
        objects: impl Iterator<Item = (&'a Geometry, InstanceData)> + Clone,
        instances: &mut Vec<InstanceData>,
        changed: bool,
        wind_enabled: bool,
    ) -> Work<'a> {
        let changed = changed || self.wind_enabled != wind_enabled;
        self.wind_enabled = wind_enabled;
        let mut work = Work {
            total: plan.faces.len(),
            updates: Vec::new(),
        };
        for face in plan.faces {
            let entry = &mut self.cache[face.tile];
            let same = entry
                .as_ref()
                .filter(|s| s.key == face.key && s.clip == face.clip);
            if !changed && same.is_some_and(|s| !s.wind) {
                continue;
            }
            let start = instances.len();
            let mut batches: Vec<Batch> = Vec::new();
            let mut casters = Vec::new();
            let mut second_dents = Vec::new();
            let mut pose_changed = false;
            let mut wind = false;
            for (mesh, item) in objects.clone() {
                let pad = if item.tint.w != 0. {
                    mesh.wind_padding
                } else {
                    item.dent_padding()
                };
                if !visible(face.clip * item.model, mesh.min - pad, mesh.max + pad) {
                    continue;
                }
                wind |= item.tint.w != 0.;
                pose_changed |= mesh.vertex.history;
                if item.wind.w < 0. && (item.previous_wind.w < 0. || item.previous.y_axis.w != 0.) {
                    second_dents.push((
                        casters.len(),
                        item.previous_wind,
                        item.previous.y_axis.w,
                        item.mark_block(instances).copied(),
                    ));
                }
                casters.push(Caster::from(mesh, item));
                let at = instances.len() as u32;
                if let Some(b) = batches.last_mut()
                    && std::ptr::eq(b.mesh, mesh)
                {
                    b.instances.end += 1;
                } else {
                    batches.push(Batch {
                        mesh,
                        indices: 0..mesh.count,
                        instances: at..at + 1,
                    });
                }
                instances.push(item);
            }
            if !pose_changed
                && same.is_some_and(|s| s.casters == casters && s.second_dents == second_dents)
            {
                instances.truncate(start);
                continue;
            }
            *entry = Some(Saved {
                key: face.key,
                clip: face.clip,
                casters,
                second_dents,
                wind,
            });
            self.records
                .iter_mut()
                .find(|r| r.id == face.key.id)
                .unwrap()
                .drawn += 1;
            work.updates.push(Update { face, batches });
        }
        work
    }

    pub(super) fn draw(
        &self,
        encoder: &mut CommandEncoder,
        timings: &mut Timings,
        pipes: &Pipelines,
        views: &[(Buffer, BindGroup)],
        work: &Work<'_>,
    ) {
        if work.updates.is_empty() {
            return;
        }
        let partial = work.updates.len() != work.total;
        let mut rp = pass(
            encoder,
            "Local shadow tiles",
            &[],
            Some((&self.depth, DepthMode::Shadow)),
            partial,
            timings.render(Stage::LocalShadow),
        );
        for (update, (_, group)) in work.updates.iter().zip(views) {
            let (x, y) = tile_xy(update.face.tile);
            rp.set_viewport(x as f32, y as f32, RES as f32, RES as f32, 0., 1.);
            rp.set_scissor_rect(x, y, RES, RES);
            if partial {
                rp.set_pipeline(&self.clear);
                rp.draw(0..3, 0..1);
            }
            if update.batches.is_empty() {
                continue;
            }
            rp.set_bind_group(0, group, &[]);
            rp.set_pipeline(&pipes.shadow);
            let split = update.batches.partition_point(|b| !b.mesh.masked);
            draw_inputs(&mut rp, &update.batches[..split], 1, Inputs::Position);
            draw_cutouts(
                &mut rp,
                &update.batches[split..],
                Inputs::Mask,
                &pipes.masked_shadow,
                &pipes.leaf_shadow,
            );
        }
    }
}
