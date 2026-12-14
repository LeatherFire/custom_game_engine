//! Current view only. Use actual opaque trunk strips, never foliage cards,
//! the bounds of a tree, or silhouettes left over from the last frame.
use super::{
    Geometry,
    tree_ranges::{MIN_CUT_INDICES, TreeRanges},
    visible,
};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::ops::Range;

struct Cover {
    min: Vec2,
    max: Vec2,
    far: f32,
}

pub(super) struct Woods {
    pixel: Vec2,
    covers: Vec<Cover>,
    // Bit masks of plausible covers in horizontal screen bins.
    bins: [u32; 64],
}

impl Woods {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            pixel: Vec2::new(2. / width, 2. / height),
            covers: Vec::new(),
            bins: [0; 64],
        }
    }

    // Only full-detail camera draws can supply a verified strip. A mesh
    // undergoing a dithered transition can have holes in either half.
    pub fn add(&mut self, mesh: &Geometry, clip: Mat4, level: usize) {
        let Some(trunk) = &mesh.trunk else { return };
        if level > 0
            && mesh
                .lod
                .as_ref()
                .is_some_and(|ranges| ranges[level - 1].start != 0)
        {
            return;
        }
        let end = mesh
            .tree_ranges
            .as_ref()
            .map_or(mesh.count, |r| r.visible_end(clip));
        let margin = self.pixel * 1.5;
        trunk.project(clip, end, |lo, hi, far| {
            let min = (lo + margin).max(Vec2::NEG_ONE);
            let max = (hi - margin).min(Vec2::ONE);
            if (max - min).cmpgt(self.pixel * 2.).all() && (0.06..499.).contains(&far) {
                self.covers.push(Cover {
                    min,
                    max,
                    far: far + 0.01 + far * 0.00005,
                });
            }
        });
    }

    pub fn finish(&mut self) {
        // Limiting the number of tests can only keep additional geometry.
        let area = |c: &Cover| {
            let size = c.max - c.min;
            size.x * size.y
        };
        const LIMIT: usize = 24;
        if self.covers.len() > LIMIT {
            self.covers
                .select_nth_unstable_by(LIMIT, |a, b| area(b).total_cmp(&area(a)));
            self.covers.truncate(LIMIT);
        }
        for (i, c) in self.covers.iter().enumerate() {
            for slot in &mut self.bins[Self::bin(c.min.x)..=Self::bin(c.max.x)] {
                *slot |= 1 << i;
            }
        }
    }

    fn bin(x: f32) -> usize {
        (((x + 1.) * 32.) as usize).min(63)
    }

    fn hidden(&self, clip: Mat4, min: Vec3, max: Vec3) -> bool {
        if self.covers.is_empty() {
            return false;
        }
        let center = ((min + max) * 0.5).extend(1.);
        let half = (max - min) * 0.5;
        let w = clip.row(3);
        let depth = w.dot(center);
        let spread = w.truncate().abs().dot(half);
        let near = depth - spread;
        if !(near > 0.06 && depth + spread < 499.) {
            return false;
        }
        // Any single covering strip must also contain the projected
        // center, clamped to the viewport for partially clipped boxes.
        let x = clip.row(0);
        let mut mask = self.bins[Self::bin(x.dot(center) / depth)];
        while mask != 0 {
            let c = &self.covers[mask.trailing_zeros() as usize];
            mask &= mask - 1;
            if near <= c.far {
                continue;
            }
            // Pull all four edges back into local space. This keeps the
            // correlation of x/y with depth at oblique viewing angles.
            let inside = |plane: Vec4| plane.dot(center) >= plane.truncate().abs().dot(half);
            let lo = c.min + self.pixel;
            let hi = c.max - self.pixel;
            let y = clip.row(1);
            if (c.min.x == -1. || inside(x - w * lo.x))
                && (c.max.x == 1. || inside(w * hi.x - x))
                && (c.min.y == -1. || inside(y - w * lo.y))
                && (c.max.y == 1. || inside(w * hi.y - y))
            {
                return true;
            }
        }
        false
    }

    pub fn camera_range(
        &self,
        mesh: &Geometry,
        clip: Mat4,
        level: usize,
        range: Range<u32>,
        wind: Vec4,
        stats: &mut [u64; 4],
    ) -> Range<u32> {
        let pad = crate::wind::pose_padding(mesh.min, mesh.max, wind);
        let (min, max) = (mesh.min - pad, mesh.max + pad);
        if !visible(clip, min, max) {
            return 0..0;
        }
        if self.hidden(clip, min, max) {
            stats[0] += 1;
            stats[1] += (range.len() / 3) as u64;
            return 0..0;
        }
        if let Some(bounds) = &mesh.tree_bounds {
            let [x, y, _, w] = clip.transpose().to_cols_array_2d().map(Vec4::from_array);
            if [w + x, w - x, w + y, w - y]
                .iter()
                .any(|&p| bounds.span(p).1 < -0.001)
            {
                return 0..0;
            }
        }
        let Some(groups) = &mesh.tree_ranges else {
            return range;
        };
        // Keep the exact prefix used to build all covering rectangles.
        if mesh.trunk.is_some() && range.start == 0 {
            return range;
        }
        self.trim(groups, clip, level, range, stats)
    }

    fn trim(
        &self,
        groups: &TreeRanges,
        clip: Mat4,
        level: usize,
        range: Range<u32>,
        stats: &mut [u64; 4],
    ) -> Range<u32> {
        let mut hidden = 0;
        let mut draws = |(min, max, indices): &(Vec3, Vec3, Range<u32>)| {
            if indices.start >= range.end || !visible(clip, *min, *max) {
                return false;
            }
            if self.hidden(clip, *min, *max) {
                hidden += indices.len() / 3;
                return false;
            }
            true
        };
        let mut iter = groups.bounds(level);
        let result = if let Some((_, _, first)) = iter.find(&mut draws) {
            let last = iter.rfind(&mut draws).map_or(first.end, |(_, _, r)| r.end);
            first.start..last
        } else {
            0..0
        };
        if hidden > 0 && result.is_empty() {
            stats[0] += 1;
        }
        // A small frustum cut is cheaper to keep in the same draw.
        if hidden == 0 && !result.is_empty() && result.len() + MIN_CUT_INDICES >= range.len() {
            return range;
        }
        stats[1] += hidden as u64;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keep_gaps_ties_and_wind_crossing_a_trunk_edge() {
        let mut woods = Woods::new(1920., 1080.);
        let mut clip = Mat4::IDENTITY;
        clip.w_axis.w = 2.;
        let half = Vec3::splat(0.1);
        let cover = |x: f32| Cover {
            min: Vec2::new(x - 0.2, -0.2),
            max: Vec2::new(x + 0.2, 0.2),
            far: 1.,
        };
        woods.covers = vec![cover(-0.21), cover(0.21)];
        woods.finish();
        assert!(!woods.hidden(clip, -half, half));
        woods.covers = vec![cover(0.)];
        woods.bins.fill(0);
        woods.finish();
        assert!(woods.hidden(clip, -half, half));
        assert!(!woods.hidden(clip, -half, half.with_x(0.4)));
        assert!(!woods.hidden(Mat4::IDENTITY, -half, half));
        clip.w_axis.w = 0.04;
        assert!(!woods.hidden(clip, -half, half));
    }
}
