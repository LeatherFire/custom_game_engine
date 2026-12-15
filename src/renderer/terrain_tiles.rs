//! A tile is just a contiguous section of the original index buffer.
//! Bound the referenced positions, not an assumed grid or exporter bounds.
use crate::mesh::Mesh;
use glam::{Mat4, Vec3};
use std::ops::Range;

struct Bounds {
    min: Vec3,
    max: Vec3,
}

pub(crate) struct Tiles {
    pub(crate) pages: Option<crate::stream::Hashes>,
    stride: u32,
    bounds: Box<[Bounds]>,
}

impl Tiles {
    pub(crate) fn new(mesh: &Mesh, stride: u32) -> Result<Box<Self>, String> {
        let len = mesh.indices.len();
        if stride == 0
            || !stride.is_multiple_of(3)
            || len == 0
            || len > u32::MAX as usize
            || !len.is_multiple_of(stride as usize)
        {
            return Err("Invalid LUMA_terrain tile size".into());
        }
        let mut bounds = Vec::new();
        bounds
            .try_reserve_exact(len / stride as usize)
            .map_err(|_| "Too many LUMA_terrain tiles")?;
        for tile in mesh.indices.chunks_exact(stride as usize) {
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for &id in tile {
                let vertex = mesh
                    .vertices
                    .get(id as usize)
                    .ok_or("Invalid LUMA_terrain index")?;
                let p = Vec3::from(vertex.position);
                if !p.is_finite() {
                    return Err("Non-finite LUMA_terrain position".into());
                }
                min = min.min(p);
                max = max.max(p);
            }
            // Match the lake's conservative rounding guard at grazing angles.
            let pad = 0.001 + 0.00001 * min.abs().max(max.abs()).max_element();
            bounds.push(Bounds {
                min: min - pad,
                max: max + pad,
            });
        }
        Ok(Box::new(Self {
            pages: None,
            stride,
            bounds: bounds.into_boxed_slice(),
        }))
    }

    /// Keep triangles crossing any clip plane. For a mirror only, also
    /// reject tiles strictly below the water. Join consecutive surviving IDs
    /// without allocating a visible list or changing depth ties.
    pub(super) fn ranges(
        &self,
        clip: Mat4,
        model: Mat4,
        water: Option<f32>,
    ) -> impl Iterator<Item = Range<u32>> + '_ {
        let level = water.map(|y| y - 0.001 - 0.00001 * (y.abs() + model.w_axis.y.abs()));
        let mut keep = self
            .bounds
            .iter()
            .enumerate()
            .filter_map(move |(id, b)| {
                (super::visible(clip, b.min, b.max)
                    && level.is_none_or(|y| super::reaches_above(model, b.min, b.max, y)))
                .then_some(id as u32)
            })
            .peekable();
        std::iter::from_fn(move || {
            let first = keep.next()?;
            let mut end = first + 1;
            while keep.next_if_eq(&end).is_some() {
                end += 1;
            }
            Some(first * self.stride..end * self.stride)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Vertex;
    use bytemuck::Zeroable;

    fn patch() -> Mesh {
        Mesh {
            // Every corner of the first triangle is outside, but it crosses
            // the frustum. The second crosses the near plane. The last lies
            // below y=0 and is only visible through the main camera.
            vertices: [
                [-2., 0., 0.5],
                [2., 0., 0.5],
                [0., 2., 0.5],
                [0., 0., -1.],
                [0.2, 0., 0.5],
                [0., 0.2, 0.5],
                [2., 0., 0.25],
                [3., 1., 0.25],
                [3., 0., 0.75],
                [0., -0.3, 0.2],
                [0.1, -0.2, 0.2],
                [0., -0.1, 0.4],
            ]
            .map(|position| Vertex {
                position,
                ..Vertex::zeroed()
            })
            .to_vec(),
            indices: (0..12).collect(),
            ..Mesh::default()
        }
    }

    #[test]
    fn joins_neighbors_but_skips_hidden_tiles_in_stream_order() {
        let mesh = patch();
        let tiles = Tiles::new(&mesh, 3).unwrap();
        let eye = Mat4::IDENTITY;
        assert_eq!(
            tiles.ranges(eye, eye, None).collect::<Vec<_>>(),
            [0..6, 9..12]
        );
        let one = Tiles::new(&mesh, 12).unwrap();
        assert!(one.ranges(eye, eye, None).eq(std::iter::once(0..12)));
        let offscreen = Mat4::from_translation(Vec3::X * 16.);
        assert_eq!(tiles.ranges(offscreen, eye, None).count(), 0);
    }

    #[test]
    fn mirror_keeps_contact_and_uses_world_space_water_height() {
        let mut mesh = patch();
        mesh.vertices[11].position[1] = 0.;
        let tiles = Tiles::new(&mesh, 3).unwrap();
        let model = Mat4::from_translation(Vec3::Y * 3.);
        let visible = |y| tiles.ranges(Mat4::IDENTITY, model, Some(y));
        assert_eq!(visible(3.).collect::<Vec<_>>(), [0..6, 9..12]);
        assert!(visible(3.1).eq(std::iter::once(0..6)));
        assert!(visible(3.3).eq(std::iter::once(0..3)));
        assert_eq!(visible(6.).count(), 0);
    }

    #[test]
    fn tile_bounds_reject_invalid_spans_indices_and_positions() {
        let mut mesh = patch();
        for stride in [0, 1, 2, 8, 9, 15, u32::MAX] {
            assert!(Tiles::new(&mesh, stride).is_err());
        }
        mesh.indices[0] = 12;
        assert!(Tiles::new(&mesh, 3).is_err());
        mesh.indices[0] = 0;
        mesh.vertices[0].position[1] = f32::NAN;
        assert!(Tiles::new(&mesh, 3).is_err());
    }
}
