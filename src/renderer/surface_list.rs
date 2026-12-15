//! Exact, ordered draw inputs shared by local reflections and diffuse probes.
use super::{Batch, InstanceData, Mat4, Vec4};
use std::ops::Range;
use wgpu::{BindGroup, Buffer};

#[derive(Clone, Copy, PartialEq)]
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
}

#[derive(Default)]
pub(super) struct SurfaceList {
    draws: Vec<Draw>,
    items: Vec<Surface>,
}

impl SurfaceList {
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
