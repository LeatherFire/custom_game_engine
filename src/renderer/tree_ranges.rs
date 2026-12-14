//! Camera-only clipping of the end of a tree's original index stream.
//! Many trees have their highest branches last. Other orders remain safe:
//! every skipped group must be independently outside the jittered frustum.
use super::visible;
use crate::{mesh::Vertex, wind::Plant};
use glam::{Mat4, Vec3};

const GROUPS: usize = 8;

struct Bounds {
    min: Vec3,
    max: Vec3,
    end: u32,
}

pub(crate) struct TreeRanges {
    groups: [Bounds; GROUPS],
}

impl TreeRanges {
    pub(crate) fn new(vertices: &[Vertex], indices: &[u32]) -> Option<Box<Self>> {
        // Keep short parts on a single instanced draw. Partition in whole
        // triangles so every vertex of a crossing branch contributes.
        let triangles = indices.len() / 3;
        if triangles < 1024 || !indices.len().is_multiple_of(3) {
            return None;
        }
        let edge = |i: usize| (triangles * i / GROUPS) * 3;
        let groups = std::array::from_fn(|i| {
            let end = edge(i + 1);
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for &index in &indices[edge(i)..end] {
                let p = Vec3::from(vertices[index as usize].position);
                min = min.min(p);
                max = max.max(p);
            }
            // Leave a small local margin for rounding, beyond the full
            // wind envelope. Keep these bounds even when wind is paused.
            let pad = Plant::Tree.padding(min, max) + Vec3::splat(0.001);
            Bounds {
                min: min - pad,
                max: max + pad,
                end: end as u32,
            }
        });
        Some(Box::new(Self { groups }))
    }

    pub(super) fn visible_end(&self, clip_from_local: Mat4) -> u32 {
        self.groups
            .iter()
            .rev()
            .find(|b| visible(clip_from_local, b.min, b.max))
            .map_or(0, |b| b.end)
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
}
