//! Reuse the depth and material attachments already owned by each cube face.
//! Radiance is evaluated independently, including moving shadows and GI.
//! Compare the actual ordered draw inputs, never a lossy pose or camera hash.
use super::{Batch, DVec3, FACES, InstanceData, Mat4, Vec3, Vec4};
use std::ops::Range;
use wgpu::{BindGroup, Buffer};

const ALL: u8 = (1 << FACES) - 1;

#[derive(Clone, Copy, PartialEq)]
struct Surface {
    model: Mat4,
    tint: Vec4,
    params: Vec4,
}

impl From<&InstanceData> for Surface {
    fn from(i: &InstanceData) -> Self {
        // Cube draws disable bending. Previous transforms and wind only
        // contribute velocity, which reflection_geometry does not store.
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
struct Face {
    draws: Vec<Draw>,
    items: Vec<Surface>,
}

impl Face {
    fn matches(&self, batches: &[Batch], instances: &[InstanceData]) -> bool {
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

    fn store(&mut self, batches: &[Batch], instances: &[InstanceData]) {
        self.draws.clear();
        self.items.clear();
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

#[derive(Default)]
pub(super) struct Cache {
    center: Option<(Vec3, DVec3)>,
    faces: [Face; FACES],
    dynamic: u8,
    valid: u8,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Work {
    pub relit: u8,
    pub drawn: u8,
    pub cold: u8,
    pub moved: u8,
    pub posed: u8,
    pub previous_pose: u8,
    pub changed: u8,
    pub fallback: u8,
}

impl Cache {
    pub fn moved(&self, center: Vec3, origin: DVec3) -> bool {
        self.center
            .is_some_and(|previous| previous != (center, origin))
    }

    pub fn update(
        &mut self,
        center: Vec3,
        origin: DVec3,
        force: bool,
        batches: &[Vec<Batch>],
        instances: &[InstanceData],
    ) -> Work {
        debug_assert_eq!(batches.len(), FACES);
        let mut work = Work {
            relit: ALL,
            cold: if self.center.is_none() { ALL } else { 0 },
            moved: if self.moved(center, origin) { ALL } else { 0 },
            previous_pose: self.dynamic,
            fallback: if force { ALL } else { 0 },
            ..Default::default()
        };
        for (i, (face, list)) in self.faces.iter_mut().zip(batches).enumerate() {
            let bit = 1 << i;
            if list.iter().any(|b| b.mesh.vertex.pose.is_some()) {
                work.posed |= bit;
            }
            if list.iter().any(|b| b.mesh.regions.is_some()) {
                work.fallback |= bit;
            }
            // A face that *lost* a moving object must be cleared even if
            // its new list is empty. Never compare against a stale static list.
            if (work.posed | work.fallback) & bit != 0 {
                self.valid &= !bit;
                face.draws.clear();
                face.items.clear();
            } else if self.valid & bit == 0 || work.moved != 0 || !face.matches(list, instances) {
                if self.valid & bit != 0 && work.moved == 0 {
                    work.changed |= bit;
                }
                self.valid |= bit;
                face.store(list, instances);
            } else {
                continue;
            }
            work.drawn |= bit;
        }
        self.center = Some((center, origin));
        self.dynamic = work.posed;
        work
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

    #[test]
    fn dirty_empty_face_clears_once_and_rebase_invalidates_every_face() {
        let mut cache = Cache::default();
        let lists: [Vec<Batch>; FACES] = std::array::from_fn(|_| Vec::new());
        let update = |cache: &mut Cache, center, origin, force| {
            cache.update(center, origin, force, &lists, &[])
        };
        assert_eq!(
            update(&mut cache, Vec3::ZERO, DVec3::ZERO, false).drawn,
            ALL
        );
        assert_eq!(update(&mut cache, Vec3::ZERO, DVec3::ZERO, false).drawn, 0);
        cache.valid &= !0b010001;
        cache.dynamic = 0b010001;
        let leaving = update(&mut cache, Vec3::ZERO, DVec3::ZERO, false);
        assert_eq!(leaving.drawn, 0b010001);
        assert_eq!(leaving.previous_pose, 0b010001);
        assert_eq!(update(&mut cache, Vec3::ZERO, DVec3::ZERO, false).drawn, 0);
        assert_eq!(
            update(&mut cache, Vec3::X * 1e-6, DVec3::ZERO, false).moved,
            ALL
        );
        assert_eq!(
            update(&mut cache, Vec3::X * 1e-6, DVec3::X, false).drawn,
            ALL
        );
        assert_eq!(
            update(&mut cache, Vec3::X * 1e-6, DVec3::X, true).drawn,
            ALL
        );
        assert_eq!(
            update(&mut cache, Vec3::X * 1e-6, DVec3::X, false).drawn,
            ALL
        );
    }
}
