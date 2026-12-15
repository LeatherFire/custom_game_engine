//! Original index ranges for large, rigid meshes in planar and cube mirrors.
//! Never reorder triangles or change the stream used by other passes.
use crate::mesh::Mesh;
use glam::{Mat4, Vec3};
use std::ops::Range;

const GROUP: usize = 512 * 3;

struct Bounds {
    min: Vec3,
    max: Vec3,
    end: u32,
}

pub(crate) struct LakeRanges {
    groups: Vec<Bounds>,
}

impl LakeRanges {
    pub(crate) fn new(mesh: &Mesh) -> Option<Box<Self>> {
        let count = mesh.indices.len();
        if count < 32_768 * 3 || !count.is_multiple_of(3) || count > u32::MAX as usize {
            return None;
        }
        let mut groups = Vec::with_capacity(count.div_ceil(GROUP));
        let mut end = 0;
        for indices in mesh.indices.chunks(GROUP) {
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for &index in indices {
                let p = Vec3::from(mesh.vertices.get(index as usize)?.position);
                if !p.is_finite() {
                    return None;
                }
                min = min.min(p);
                max = max.max(p);
            }
            // Keep grazing triangles, including those on the water line.
            let pad = 0.001 + 0.00001 * min.abs().max(max.abs()).max_element();
            end += indices.len() as u32;
            groups.push(Bounds {
                min: min - pad,
                max: max + pad,
                end,
            });
        }
        Some(Box::new(Self { groups }))
    }

    pub(crate) fn visible(
        &self,
        clip_from_local: Mat4,
        model: Mat4,
        water: f32,
    ) -> Option<Range<u32>> {
        let level = water - 0.001 - 0.00001 * (water.abs() + model.w_axis.y.abs());
        self.span(|b| {
            super::reaches_above(model, b.min, b.max, level)
                && super::visible(clip_from_local, b.min, b.max)
        })
    }

    pub(super) fn cube(
        &self,
        clip_from_local: Mat4,
        model: Mat4,
        mut covers: Option<&mut super::occlusion::Culling<'_>>,
    ) -> Option<Range<u32>> {
        self.span(|b| {
            super::visible(clip_from_local, b.min, b.max)
                && !covers
                    .as_mut()
                    .is_some_and(|c| c.hidden_bounds(model, b.min, b.max))
        })
    }

    fn span(&self, mut overlaps: impl FnMut(&Bounds) -> bool) -> Option<Range<u32>> {
        // Search inwards from both ends. Never split a repeated mesh into
        // multiple draws, even if there are many fully submerged islands.
        let first = self.groups.iter().position(&mut overlaps)?;
        let last = self.groups[first..].iter().rfind(|b| overlaps(b)).unwrap();
        Some((first * GROUP) as u32..last.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Vertex;
    use bytemuck::Zeroable;

    fn mesh() -> Mesh {
        Mesh {
            vertices: [
                [0., -0.4, 0.5],
                [2., 0.4, 0.5],
                [-2., 0.4, 0.5],
                [0., 0., 0.5],
            ]
            .map(|position| Vertex {
                position,
                ..Vertex::zeroed()
            })
            .to_vec(),
            indices: vec![0; GROUP * 64 + 3],
            ..Mesh::default()
        }
    }

    fn draws(mesh: &Mesh, model: Mat4, water: f32) -> Option<Range<u32>> {
        LakeRanges::new(mesh)
            .unwrap()
            .visible(Mat4::IDENTITY, model, water)
    }

    #[test]
    fn keeps_crossing_triangles_water_contacts_and_partial_tail_in_order() {
        let mut m = mesh();
        let g = GROUP as u32;
        let model = Mat4::from_translation(Vec3::Y * 5.);
        assert!(draws(&m, model, 5.).is_none());
        m.indices[GROUP..4 * GROUP].fill(1);
        // One triangle crosses the view with all three vertices outside.
        m.indices[GROUP + 2] = 2;
        m.indices[2 * GROUP] = 2;
        *m.indices.last_mut().unwrap() = 3;
        assert_eq!(draws(&m, model, 5.), Some(g..64 * g + 3));
        assert!(draws(&m, model, 5.5).is_none());
        m.indices.truncate(64 * GROUP - 3);
        assert!(LakeRanges::new(&m).is_none());
    }

    #[test]
    fn fragmented_stream_keeps_internal_gaps_in_a_single_draw() {
        let mut m = mesh();
        for group in m.indices.chunks_mut(GROUP).step_by(2) {
            group.fill(3);
        }
        assert_eq!(
            draws(&m, Mat4::IDENTITY, 0.),
            Some(0..m.indices.len() as u32)
        );
        m.indices[2 * GROUP..].fill(0);
        assert_eq!(draws(&m, Mat4::IDENTITY, 0.), Some(0..GROUP as u32));
    }
}
