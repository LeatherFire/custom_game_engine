//! Reuse the depth and material attachments already owned by each cube face.
//! Radiance is evaluated independently, including moving shadows and GI.
//! Compare the actual ordered draw inputs, never a lossy pose or camera hash.
use super::{Batch, DVec3, FACES, InstanceData, Vec3, surface_list::SurfaceList};

const ALL: u8 = (1 << FACES) - 1;

#[derive(Default)]
pub(super) struct Cache {
    center: Option<(Vec3, DVec3)>,
    faces: [SurfaceList; FACES],
    dynamic: u8,
    valid: u8,
    // A cleared face stays transparent even when the sunlight changes.
    pub empty: u8,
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
        #[cfg(any(debug_assertions, test, feature = "live-check"))]
        let cleared = self.valid & self.empty;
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
            if list.is_empty() {
                self.empty |= bit;
            } else {
                self.empty &= !bit;
            }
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
                face.clear();
            } else if self.valid & bit != 0 && list.is_empty() && face.is_empty() {
                // Empty remains transparent at any capture origin. Only a
                // previously valid empty face can skip both clears here.
                continue;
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
        // H16 diagnostic replays derive kept_empty from moved & !drawn.
        // Check against both captures, independently of the draw mask.
        #[cfg(any(debug_assertions, test, feature = "live-check"))]
        assert_eq!(
            work.moved & !work.drawn,
            work.moved & cleared & self.empty & !work.fallback
        );
        self.center = Some((center, origin));
        self.dynamic = work.posed;
        work
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirty_empty_face_clears_once_and_stays_empty_across_moves() {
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
        cache.valid &= !0b010001;
        let moved = update(&mut cache, Vec3::X * 1e-6, DVec3::ZERO, false);
        assert_eq!(moved.moved, ALL);
        assert_eq!(moved.drawn, 0b010001);
        assert_eq!(moved.moved & !moved.drawn, 0b101110);
        assert_eq!(update(&mut cache, Vec3::X * 1e-6, DVec3::X, false).drawn, 0);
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
