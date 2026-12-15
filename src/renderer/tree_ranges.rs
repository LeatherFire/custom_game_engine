//! Keep one continuous range per visible tree part, preserving depth ties.
//! Branch order can affect savings, never which triangles are covered.
use super::{inside_shadow_core, visible};
use crate::{lod, mesh::Vertex, wind::Plant};
use glam::{Mat4, Vec3};
use std::ops::Range;

const GROUPS: usize = 8;

// A different index interval can split an instanced draw. Only split for
// a substantial frustum cut. Fully hidden or occluded spans always go.
pub(super) const MIN_CUT_INDICES: usize = 3 * 1536;

struct Bounds {
    min: Vec3,
    max: Vec3,
    indices: Range<u32>,
}

pub(crate) struct TreeRanges {
    groups: Vec<Bounds>,
    // LOD can reuse the previous stream, including the original mesh.
    streams: [Range<usize>; lod::STEPS + 1],
}

impl TreeRanges {
    pub(crate) fn new(vertices: &[Vertex], indices: &[u32]) -> Option<Box<Self>> {
        // Keep short parts on a single instanced draw.
        if indices.len() < 1024 * 3 || !indices.len().is_multiple_of(3) {
            return None;
        }
        let mut groups = Vec::with_capacity(GROUPS);
        Self::append(&mut groups, vertices, indices, 0..indices.len() as u32);
        Some(Box::new(Self {
            groups,
            streams: std::array::from_fn(|_| 0..GROUPS),
        }))
    }

    pub(crate) fn add_levels(
        &mut self,
        vertices: &[Vertex],
        indices: &[u32],
        levels: &lod::Levels,
    ) {
        let mut previous = 0;
        for (i, range) in levels.iter().enumerate() {
            self.streams[i + 1] = if range.start == previous {
                self.streams[i].clone()
            } else {
                let start = self.groups.len();
                Self::append(&mut self.groups, vertices, indices, range.clone());
                start..self.groups.len()
            };
            previous = range.start;
        }
    }

    fn append(groups: &mut Vec<Bounds>, vertices: &[Vertex], indices: &[u32], range: Range<u32>) {
        // Never reuse base triangle bounds after a simplification. A collapse
        // can move a triangle to a different group or change its corners.
        let triangles = range.len() / 3;
        let n = GROUPS.min(triangles);
        let edge = |i: usize| range.start as usize + (triangles * i / n) * 3;
        for i in 0..n {
            let start = edge(i);
            let end = edge(i + 1);
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for &index in &indices[start..end] {
                let p = Vec3::from(vertices[index as usize].position);
                min = min.min(p);
                max = max.max(p);
            }
            // Keep the full wind envelope even when the weather is paused.
            let pad = Plant::Tree.padding(min, max) + Vec3::splat(0.001);
            groups.push(Bounds {
                min: min - pad,
                max: max + pad,
                indices: start as u32..end as u32,
            });
        }
    }

    pub(super) fn bounds(
        &self,
        level: usize,
    ) -> impl DoubleEndedIterator<Item = (Vec3, Vec3, Range<u32>)> + '_ {
        self.groups[self.streams[level].clone()]
            .iter()
            .map(|b| (b.min, b.max, b.indices.clone()))
    }

    pub(super) fn visible_end(&self, clip_from_local: Mat4) -> u32 {
        self.bounds(0)
            .rfind(|(min, max, _)| visible(clip_from_local, *min, *max))
            .map_or(0, |(_, _, indices)| indices.end)
    }

    /// For cube faces use level zero and no inner core. Only the outermost
    /// sun cascade may trim the inner core. A partial middle
    /// map can later be filled from whole, previously deferred casters.
    pub(super) fn visible_range(
        &self,
        level: usize,
        clip_from_local: Mat4,
        inner: Option<Mat4>,
    ) -> Range<u32> {
        let overlaps = |(min, max, _): &(Vec3, Vec3, Range<u32>)| {
            visible(clip_from_local, *min, *max)
                && !inner.is_some_and(|m| inside_shadow_core(m, *min, *max))
        };
        let mut groups = self.bounds(level);
        let Some((_, _, first)) = groups.find(overlaps) else {
            return 0..0;
        };
        let end = groups
            .rfind(overlaps)
            .map_or(first.end, |(_, _, range)| range.end);
        first.start..end
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn unsorted_triangles_keep_every_group_through_the_last_intersection() {
        let vertices = [-2., 2., 1.02, 0.].map(|x| Vertex {
            position: [x, 0.8, 0.5],
            ..Vertex::zeroed()
        });
        let mut indices = vec![1; 3 * 1025];
        let end = |indices: &[u32]| {
            TreeRanges::new(&vertices, indices)
                .unwrap()
                .visible_end(Mat4::IDENTITY)
        };
        assert!(TreeRanges::new(&vertices, &indices[..3 * 1023]).is_none());
        assert_eq!(end(&indices), 0);
        indices[0] = 3;
        assert_eq!(end(&indices), 3 * 128);
        // The triangle crosses the view although all vertices lie outside.
        indices[3 * 512 + 2] = 0;
        assert_eq!(end(&indices), 3 * 640);
        // The last triangle is outside at rest but can bend into view.
        *indices.last_mut().unwrap() = 2;
        assert_eq!(end(&indices), indices.len() as u32);
    }

    #[test]
    fn sun_clipping_keeps_crossing_groups_and_allows_outer_core_only() {
        let vertices = [-2., 2., 0., 0.45, 1.02].map(|x| Vertex {
            position: [x, 0.8, 0.5],
            ..Vertex::zeroed()
        });
        const N: usize = 128 * 3;
        let mut indices = vec![0; N * 8];
        let inner = Mat4::from_scale(Vec3::new(2., 1., 1.));
        let sun = |indices: &[u32], core| {
            TreeRanges::new(&vertices, indices)
                .unwrap()
                .visible_range(0, Mat4::IDENTITY, core)
        };
        assert!(sun(&indices, None).is_empty());
        indices[N..N * 2].fill(2);
        indices[6 * N..7 * N].fill(2);
        assert_eq!(sun(&indices, None), N as u32..(7 * N) as u32);
        assert!(sun(&indices, Some(inner)).is_empty());
        // No vertex in this group is inside. A triangle crosses the map.
        indices[3 * N] = 1;
        assert_eq!(sun(&indices, Some(inner)), (3 * N) as u32..(4 * N) as u32);
        // The first group can bend out of the core, the second into the map.
        indices[2 * N..3 * N].fill(3);
        indices[5 * N..6 * N].fill(4);
        assert_eq!(sun(&indices, Some(inner)), (2 * N) as u32..(6 * N) as u32);
    }

    #[test]
    fn reduced_and_reused_streams_keep_absolute_offsets() {
        let vertices = [0., 2.].map(|x| Vertex {
            position: [x, 0.8, 0.5],
            ..Vertex::zeroed()
        });
        let mut indices = vec![1; 1024 * 3];
        let mut ranges = TreeRanges::new(&vertices, &indices).unwrap();
        let a = indices.len() as u32;
        indices.extend_from_slice(&[1; 24]);
        indices[a as usize + 3..a as usize + 9].fill(0);
        let b = indices.len() as u32;
        indices.extend_from_slice(&[0; 3]);
        ranges.add_levels(&vertices, &indices, &[0..a, a..b, a..b, b..b + 3]);
        assert_eq!(ranges.visible_end(Mat4::IDENTITY), 0);
        let sun = |level| ranges.visible_range(level, Mat4::IDENTITY, None);
        assert!(sun(0).is_empty());
        assert!(sun(1).is_empty());
        assert_eq!(sun(2), a + 3..a + 9);
        assert_eq!(sun(3), sun(2));
        assert_eq!(sun(4), b..b + 3);
        for (level, expected) in [0..a, 0..a, a..b, a..b, b..b + 3].into_iter().enumerate() {
            let mut next = expected.start;
            for (_, _, r) in ranges.bounds(level) {
                assert_eq!(next, r.start);
                assert!(r.len().is_multiple_of(3));
                next = r.end;
            }
            assert_eq!(next, expected.end);
        }
    }
}
