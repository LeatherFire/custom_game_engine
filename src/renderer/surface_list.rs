//! Exact, ordered draw inputs shared by local reflections and diffuse probes.
use super::{Batch, InstanceData, Mat4, Vec3, Vec4};
use std::{collections::HashMap, ops::Range};
use wgpu::{BindGroup, Buffer};

#[derive(Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Surface {
    model: Mat4,
    tint: Vec4,
    params: Vec4,
}

impl From<&InstanceData> for Surface {
    fn from(i: &InstanceData) -> Self {
        // The cube and GI shaders use unbent positions. Neither records
        // velocity, so motion history cannot change a stored surface.
        debug_assert_eq!(i.tint.w, 0.);
        Self {
            model: i.model,
            tint: i.tint,
            params: i.params,
        }
    }
}

// Strong handles avoid address reuse after asset replacement. There is no
// additional texture or mesh upload. Mutable skin/stream buffers bypass this.
struct Draw {
    vertices: Buffer,
    indices: Buffer,
    material: BindGroup,
    range: Range<u32>,
    count: usize,
    min: Vec3,
    max: Vec3,
}

#[derive(Default)]
pub(super) struct SurfaceList {
    draws: Vec<Draw>,
    items: Vec<Surface>,
}

impl SurfaceList {
    pub(super) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(super) fn matches(&self, batches: &[Batch], instances: &[InstanceData]) -> bool {
        if self.draws.len() != batches.len() {
            return false;
        }
        let mut items = self.items.iter();
        self.draws.iter().zip(batches).all(|(old, b)| {
            old.vertices == b.mesh.vertex.storage
                && old.indices == b.mesh.index
                && old.material == b.mesh.material
                && old.range == b.indices
                && old.count == b.instances.len()
                && b.instances
                    .clone()
                    .all(|n| items.next() == Some(&Surface::from(&instances[n as usize])))
        })
    }

    // GI reduces candidates with atomicMax, so only there can draw order and
    // batch boundaries be ignored. A changed crop may split a batch or remove
    // any of its instances. Match exact keys (including duplicate counts) and
    // visit *both* footprints of edits. Never allocate on a normal cache hit.
    pub(super) fn visit_changes(
        &self,
        batches: &[Batch],
        instances: &[InstanceData],
        mut visit: impl FnMut(Mat4, Vec3, Vec3),
    ) {
        // No padding in Surface. Integer bits give exact equality for all
        // fields, even when two different keys have the same hash.
        let bits = bytemuck::cast::<Surface, [u32; 24]>;
        let mut prior = HashMap::with_capacity(self.items.len());
        let mut items = self.items.iter();
        for draw in &self.draws {
            for item in items.by_ref().take(draw.count) {
                let key = (
                    &draw.vertices,
                    &draw.indices,
                    &draw.material,
                    &draw.range,
                    bits(*item),
                );
                prior.entry(key).or_insert((0usize, draw, item)).0 += 1;
            }
        }
        for batch in batches {
            let mesh = batch.mesh;
            for i in batch.instances.clone() {
                let item = Surface::from(&instances[i as usize]);
                let key = (
                    &mesh.vertex.storage,
                    &mesh.index,
                    &mesh.material,
                    &batch.indices,
                    bits(item),
                );
                if let Some((count, _, _)) = prior.get_mut(&key)
                    && *count > 0
                {
                    *count -= 1;
                } else {
                    visit(item.model, mesh.min, mesh.max);
                }
            }
        }
        for (count, draw, item) in prior.into_values() {
            if count > 0 {
                visit(item.model, draw.min, draw.max);
            }
        }
    }

    pub(super) fn clear(&mut self) {
        self.draws.clear();
        self.items.clear();
    }

    pub(super) fn store(&mut self, batches: &[Batch], instances: &[InstanceData]) {
        self.clear();
        for b in batches {
            self.draws.push(Draw {
                vertices: b.mesh.vertex.storage.clone(),
                indices: b.mesh.index.clone(),
                material: b.mesh.material.clone(),
                range: b.indices.clone(),
                count: b.instances.len(),
                min: b.mesh.min,
                max: b.mesh.max,
            });
            self.items.extend(
                b.instances
                    .clone()
                    .map(|n| Surface::from(&instances[n as usize])),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn surface_key_tracks_material_and_model_but_not_motion_history() {
        let mut item = InstanceData::zeroed();
        let base = Surface::from(&item);
        item.previous = Mat4::IDENTITY;
        item.previous_wind = Vec4::ONE;
        item.wind = Vec4::ONE;
        assert!(base == Surface::from(&item));
        item.model = Mat4::IDENTITY;
        assert!(base != Surface::from(&item));
        item.model = Mat4::ZERO;
        item.tint.x = 0.25;
        assert!(base != Surface::from(&item));
        item.tint.x = 0.;
        item.params.y = 0.01;
        assert!(base != Surface::from(&item));
    }
}
