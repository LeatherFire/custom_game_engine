//! One complete probe region for now. Region identity is independent of
//! lighting, camera orientation and live draws. A later scrolling cache
//! must validate the same inputs for each retained subregion.
use super::{Batch, DVec3, InstanceData, Vec4, surface_list::SurfaceList};

// Large flat primitives and solid stems can fill the list with more
// fragments than it costs to rasterize them. In mixed scenes favor dense
// meshes and alpha-tested surfaces. Every other draw still runs in full.
pub(super) fn prioritize<'a>(fixed: &mut Vec<Batch<'a>>, live: &mut Vec<Batch<'a>>) {
    live.extend(fixed.extract_if(.., |b| {
        !b.mesh.masked && (b.mesh.plant.is_some() || b.indices.len() / 3 < 2048)
    }));
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Region {
    pub grid: Vec4,
    pub origin: DVec3,
}

#[derive(Default)]
pub(super) struct Cache {
    region: Option<Region>,
    surfaces: SurfaceList,
}

impl Cache {
    #[cfg(test)]
    pub(super) fn forget_surfaces(&mut self) {
        self.surfaces.clear();
    }

    // The projection depends on the *snapped* grid, not camera.focus.
    pub fn update(
        &mut self,
        region: Region,
        batches: &[Batch],
        instances: &[InstanceData],
    ) -> (bool, bool) {
        let moved = self.region != Some(region);
        let changed = moved || !self.surfaces.matches(batches, instances);
        if changed {
            self.region = Some(region);
            self.surfaces.store(batches, instances);
        }
        (moved, changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn only_the_same_local_grid_and_world_anchor_can_share_samples() {
        let mut cache = Cache::default();
        let mut check = |x, origin| {
            cache.update(
                Region {
                    grid: crate::probes::origin(Vec3::X * x, true),
                    origin,
                },
                &[],
                &[],
            )
        };
        assert_eq!(check(0., DVec3::ZERO), (true, true));
        assert_eq!(check(0.39, DVec3::ZERO), (false, false));
        assert_eq!(check(0.41, DVec3::ZERO), (true, true));
        assert_eq!(check(0.41, DVec3::X * 100_000.), (true, true));
    }
}
