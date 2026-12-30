//! Only static, still-valid projection hits can survive a probe shift.
//! All boxes use new-grid cell coordinates and half-open intervals.
use super::{Batch, DVec3, InstanceData, Mat4, Vec3, Vec4, surface_list::SurfaceList};
use crate::probes::{GRID, Patch, SPACING};
use glam::IVec3;

const CELLS: IVec3 = IVec3::new(
    GRID[0] as i32 * 10,
    GRID[1] as i32 * 10,
    GRID[2] as i32 * 10,
);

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

impl Region {
    // One probe step is ten voxels and a whole number of raster pixels on
    // every projection. Never translate between different floating origins.
    fn shift_from(self, old: Self) -> Option<IVec3> {
        if self.origin != old.origin
            || !self.origin.is_finite()
            || self.grid.w != SPACING
            || old.grid.w != SPACING
        {
            return None;
        }
        let delta = (self.grid - old.grid).truncate() / SPACING;
        let steps = delta.round();
        if !delta.is_finite()
            || steps.abs().max_element() > 1.
            || !delta.abs_diff_eq(steps, 0.0001)
            || (delta.cmpeq(Vec3::ZERO) != steps.cmpeq(Vec3::ZERO))
        {
            return None;
        }
        Some(steps.as_ivec3() * 10)
    }
}

#[derive(Clone, Copy)]
struct Cells {
    lo: IVec3,
    hi: IVec3,
}

impl Cells {
    // The old cell for a new-grid candidate is new_cell + shift.
    fn overlap(shift: IVec3) -> Self {
        Self {
            lo: (-shift).max(IVec3::ZERO),
            hi: (CELLS - shift).min(CELLS),
        }
    }

    // Full affine AABB, including reflected and non-uniform transforms. The
    // padding is only for CPU broad-phase tests. The shader tests exact cells.
    fn footprint(grid: Vec4, model: Mat4, min: Vec3, max: Vec3) -> Option<Self> {
        if model.row(3) != Vec4::W || !min.cmple(max).all() {
            return None;
        }
        let extent = (max - min) * 0.5;
        let center = model.transform_point3((min + max) * 0.5);
        let span = |e: Vec3| {
            (model.x_axis.abs() * e.x + model.y_axis.abs() * e.y + model.z_axis.abs() * e.z)
                .truncate()
        };
        // A large mesh-local offset and model translation can cancel. Bound
        // rounding against the operands, not just the small world-space sum.
        let magnitude = span(min.abs().max(max.abs())) + model.w_axis.truncate().abs();
        let cell = (center - grid.truncate()) * (10. / SPACING) + 4.5;
        let half = (span(extent) + magnitude * (16. * f32::EPSILON)) * (10. / SPACING) + 0.01;
        if !cell.is_finite() || !half.is_finite() {
            return None;
        }
        // Clamp *before* conversion and increment to avoid i32 overflow for
        // large terrain and for world coordinates near the representable limit.
        let lo = (cell - half).floor().clamp(Vec3::ZERO, CELLS.as_vec3());
        let hi = ((cell + half).floor() + 1.).clamp(Vec3::ZERO, CELLS.as_vec3());
        Some(Self {
            lo: lo.as_ivec3(),
            hi: hi.as_ivec3(),
        })
    }

    fn entering(self, overlap: Self, patch: Patch) -> bool {
        self.lo.cmplt(overlap.lo).any()
            || self.hi.cmpgt(overlap.hi).any()
            || (self.lo.cmplt(patch.hi).all() && self.hi.cmpgt(patch.lo).all())
    }

    fn include_change(self, patch: &mut Patch) {
        let overlap = Self::overlap(patch.shift);
        let lo = self.lo.max(overlap.lo);
        let hi = self.hi.min(overlap.hi);
        // The previous and current draw lists are both culled to their own
        // volume. Unmatched instances outside the overlap need no extra work.
        if lo.cmplt(hi).all() {
            patch.lo = if patch.hi == IVec3::ZERO {
                lo
            } else {
                patch.lo.min(lo)
            };
            patch.hi = patch.hi.max(hi);
        }
    }
}

// Submit each intersecting instance once, even at a diagonal corner. Keep the
// original buffer offsets so project_surface still sees the right object.
pub(super) fn entering<'a>(
    patch: Patch,
    grid: Vec4,
    batches: &[Batch<'a>],
    instances: &[InstanceData],
) -> Vec<Batch<'a>> {
    let overlap = Cells::overlap(patch.shift);
    let mut result = Vec::new();
    for batch in batches {
        let mesh = batch.mesh;
        let mut start = batch.instances.start;
        for i in batch.instances.clone() {
            let item = &instances[i as usize];
            let pad = item.dent_padding();
            if Cells::footprint(grid, item.model, mesh.min - pad, mesh.max + pad)
                .is_some_and(|cells| !cells.entering(overlap, patch))
            {
                if start < i {
                    result.push(Batch {
                        mesh,
                        indices: batch.indices.clone(),
                        instances: start..i,
                    });
                }
                start = i + 1;
            }
        }
        if start < batch.instances.end {
            result.push(Batch {
                mesh,
                indices: batch.indices.clone(),
                instances: start..batch.instances.end,
            });
        }
    }
    result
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
    ) -> (bool, bool, Option<Patch>) {
        let moved = self.region != Some(region);
        let same = self.surfaces.matches(batches, instances);
        if same && !moved {
            return (false, false, None);
        }
        let patch = self.region.and_then(|old| {
            let shift = region.shift_from(old)?;
            let mut patch = Patch {
                shift,
                lo: IVec3::ZERO,
                hi: IVec3::ZERO,
            };
            if !same {
                if self.surfaces.is_empty() || batches.is_empty() {
                    return None;
                }
                self.surfaces
                    .visit_changes(batches, instances, |model, min, max| {
                        Cells::footprint(region.grid, model, min, max)
                            .unwrap_or(Cells {
                                lo: IVec3::ZERO,
                                hi: CELLS,
                            })
                            .include_change(&mut patch);
                    });
                // No reliable advantage over a full capture for large edits.
                let size = patch.hi - patch.lo;
                if size.x * size.y * size.z > CELLS.x * CELLS.y * CELLS.z / 2 {
                    return None;
                }
            }
            Some(patch)
        });
        self.region = Some(region);
        if !same {
            self.surfaces.store(batches, instances);
        }
        if !moved && patch.is_some_and(|p| p.hi == IVec3::ZERO) {
            // Only grouping or draw order changed. Atomic max is order-independent.
            return (false, false, None);
        }
        (moved, true, patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(focus: Vec3, origin: DVec3) -> Region {
        Region {
            grid: crate::probes::origin(focus, true),
            origin,
        }
    }

    #[test]
    fn only_nearby_lattice_points_in_the_same_world_anchor_can_scroll() {
        let mut cache = Cache::default();
        let mut check = |x, origin| cache.update(region(Vec3::X * x, origin), &[], &[]);
        let far = DVec3::X * 100_000.;
        let step = Patch {
            shift: IVec3::X * 10,
            ..Default::default()
        };
        assert_eq!(check(0., DVec3::ZERO), (true, true, None));
        assert_eq!(check(0.39, DVec3::ZERO), (false, false, None));
        assert_eq!(check(0.41, DVec3::ZERO), (true, true, Some(step)));
        assert_eq!(check(0.41, far), (true, true, None));
        assert_eq!(check(1.3, far), (true, true, Some(step)));
        assert_eq!(check(12., far), (true, true, None));
        let start = region(Vec3::ZERO, far);
        for x in [
            start.grid.x + 0.1,
            f32::MIN,
            f32::MAX,
            f32::NAN,
            f32::INFINITY,
        ] {
            let next = Region {
                grid: start.grid.with_x(x),
                ..start
            };
            assert!(next.shift_from(start).is_none());
        }
    }

    #[test]
    fn all_neighbor_directions_partition_the_volume_including_dirty_corners() {
        let start = region(Vec3::ZERO, DVec3::ZERO);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let step = IVec3::new(x, y, z);
                    let next = region(step.as_vec3() * SPACING, start.origin);
                    let shift = next.shift_from(start).unwrap();
                    assert_eq!(shift, step * 10);
                    assert_eq!(start.shift_from(next), Some(-shift));
                    let patch = Patch {
                        shift,
                        lo: IVec3::splat(8),
                        hi: IVec3::splat(12),
                    };
                    let overlap = Cells::overlap(shift);
                    // Test both sides of each possible boundary on every axis.
                    let edges = |n| [0, 7, 8, 9, 10, 11, 12, n - 11, n - 10, n - 1];
                    for i in edges(CELLS.x) {
                        for j in edges(CELLS.y) {
                            for k in edges(CELLS.z) {
                                let cell = IVec3::new(i, j, k);
                                let old = cell + shift;
                                let retained = old.cmpge(IVec3::ZERO).all()
                                    && old.cmplt(CELLS).all()
                                    && !(cell.cmpge(patch.lo).all() && cell.cmplt(patch.hi).all());
                                let one = Cells {
                                    lo: cell,
                                    hi: cell + IVec3::ONE,
                                };
                                assert_ne!(one.entering(overlap, patch), retained);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn edits_cover_previous_and_current_footprints_only_in_the_retained_region() {
        let mut patch = Patch {
            shift: IVec3::X * 10,
            ..Default::default()
        };
        let outside = Cells {
            lo: IVec3::new(190, 0, 0),
            hi: CELLS,
        };
        outside.include_change(&mut patch);
        assert_eq!(patch.hi, IVec3::ZERO);
        let old = Cells {
            lo: IVec3::new(160, 3, 2),
            hi: IVec3::new(162, 16, 9),
        };
        let new = Cells {
            lo: IVec3::new(189, 2, 3),
            hi: IVec3::new(192, 4, 12),
        };
        old.include_change(&mut patch);
        new.include_change(&mut patch);
        assert_eq!(patch.lo, IVec3::new(160, 2, 2));
        assert_eq!(patch.hi, IVec3::new(190, 16, 12));
        assert!(old.entering(Cells::overlap(patch.shift), patch));
        assert!(new.entering(Cells::overlap(patch.shift), patch));
    }

    #[test]
    fn footprint_handles_rotated_negative_scale_and_saturates_before_integer_conversion() {
        let grid = region(Vec3::ZERO, DVec3::ZERO).grid;
        let model = Mat4::from_scale_rotation_translation(
            Vec3::new(-2., 0.5, 1.),
            glam::Quat::from_rotation_y(0.7),
            Vec3::Z,
        );
        let cells = Cells::footprint(grid, model, -Vec3::ONE, Vec3::ONE).unwrap();
        for i in 0..8 {
            let v = Vec3::select(
                glam::BVec3::new(i & 1 > 0, i & 2 > 0, i & 4 > 0),
                Vec3::ONE,
                -Vec3::ONE,
            );
            let p = model.transform_point3(v);
            let cell = ((p - grid.truncate()) * (10. / SPACING) + 4.5)
                .floor()
                .as_ivec3();
            assert!(cell.cmpge(cells.lo).all() && cell.cmplt(cells.hi).all());
        }
        let huge = Vec3::splat(1e25);
        let large = Cells::footprint(grid, Mat4::IDENTITY, -huge, huge).unwrap();
        assert_eq!((large.lo, large.hi), (IVec3::ZERO, CELLS));
        assert!(Cells::footprint(grid, Mat4::NAN, -huge, huge).is_none());
    }
}
