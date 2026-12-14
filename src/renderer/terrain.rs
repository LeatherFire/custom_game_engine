//! Prove that a continuous, opaque height field separates the eye from
//! an entire object. The GLB triangles are the source of the proof, even
//! when the grid spacing is irregular or its cell diagonals alternate.
use crate::mesh::Mesh;
use glam::Vec3;

// An irregular mesh may concentrate most of its samples near the path.
// Seed each search from an evenly spaced table, checking the actual grid
// coordinates before trusting the result. No height values are resampled.
struct Axis {
    points: Vec<f32>,
    slots: Vec<u32>,
    scale: f32,
}

impl Axis {
    fn new(points: Vec<f32>) -> Self {
        let n = (points.len() * 16).min(4096);
        let scale = n as f32 / (points[points.len() - 1] - points[0]);
        let mut index = 0;
        let slots = (0..n)
            .map(|i| {
                let mid = points[0] + (i as f32 + 0.5) / scale;
                while index + 1 < points.len() && points[index + 1] <= mid {
                    index += 1;
                }
                index as u32
            })
            .collect();
        Self {
            points,
            slots,
            scale,
        }
    }

    // Same upper bound as partition_point, including on an exact grid line.
    fn after(&self, value: f32) -> usize {
        let v = &self.points;
        let slot = ((value - v[0]) * self.scale) as usize;
        if let Some(&index) = self.slots.get(slot) {
            let i = index as usize;
            if v[i] <= value && i + 1 < v.len() && v[i + 1] > value {
                return i + 1;
            }
        }
        v.partition_point(|&x| x <= value)
    }
}

pub(crate) struct Terrain {
    x: Axis,
    z: Axis,
    y: Vec<f32>,
    guard: f32,
}

// Each triangle uses three of the four corners of one cell. Mark the
// missing corner. Two opposite omissions cover that cell without a hole.
// The reflected pass can discard back faces. For that pass also require
// +Y winding, computed exactly in grid coordinates after checking the cell.
fn complete(indices: &[u32], width: usize, height: usize, upward: bool) -> bool {
    let count = (width - 1) * (height - 1);
    if indices.len() != 6 * count {
        return false;
    }
    let mut cells = vec![0u8; count];
    for &tri in indices.as_chunks::<3>().0 {
        let corners = tri.map(|i| (i as usize % width, i as usize / width));
        let x = corners[0].0.min(corners[1].0).min(corners[2].0);
        let z = corners[0].1.min(corners[1].1).min(corners[2].1);
        if x >= width - 1 || z >= height - 1 {
            return false;
        }
        let mut bits = 0u8;
        for (u, v) in corners {
            if u > x + 1 || v > z + 1 {
                return false;
            }
            bits |= 1 << (u - x + 2 * (v - z));
        }
        if bits.count_ones() != 3 {
            return false;
        }
        if upward {
            let [[ax, az], [bx, bz], [cx, cz]] =
                corners.map(|(u, v)| [(u - x) as i32, (v - z) as i32]);
            if (bz - az) * (cx - ax) <= (bx - ax) * (cz - az) {
                return false;
            }
        }
        cells[z * (width - 1) + x] |= 0b1111 ^ bits;
    }
    cells.into_iter().all(|m| matches!(m, 0b1001 | 0b0110))
}

impl Terrain {
    pub(super) fn from_mesh(mesh: &Mesh) -> Option<Self> {
        Self::read(mesh, false)
    }

    // The importer batches primitives sharing a material. A lake basin can
    // be followed by gravel in the same batch. Accept only a complete,
    // upward-facing grid with an independent vertex and triangle prefix.
    pub(crate) fn from_lake_mesh(mesh: &Mesh) -> Option<Self> {
        mesh.lake.as_ref()?;
        Self::read(mesh, true)
    }

    // Heights are row-major: y[z_index * x.len() + x_index].
    pub(crate) fn grid(&self) -> (&[f32], &[f32], &[f32]) {
        (&self.x.points, &self.z.points, &self.y)
    }

    fn read(mesh: &Mesh, lake: bool) -> Option<Self> {
        if mesh.material.alpha_cutoff != -1. || mesh.material.transmission != 0. {
            return None;
        }
        let vertices = &mesh.vertices;
        let first_z = vertices.first()?.position[2];
        let width = vertices.iter().position(|v| v.position[2] != first_z)?;
        if width < 3 {
            return None;
        }
        let height = if lake {
            vertices
                .chunks_exact(width)
                .take_while(|row| row.iter().all(|v| v.position[2] == row[0].position[2]))
                .count()
        } else {
            vertices.len() / width
        };
        if height < 3 {
            return None;
        }
        let n = width * height;
        let count = (width - 1) * (height - 1) * 6;
        let indices = mesh.indices.get(..count)?;
        if lake {
            if mesh.indices[count..].iter().any(|&i| (i as usize) < n) {
                return None;
            }
        } else if n != vertices.len() || count != mesh.indices.len() {
            return None;
        }
        let vertices = &vertices[..n];
        let x: Vec<_> = vertices[..width].iter().map(|v| v.position[0]).collect();
        let z: Vec<_> = vertices
            .iter()
            .step_by(width)
            .map(|v| v.position[2])
            .collect();
        if !x.is_sorted_by(|a, b| a < b) || !z.is_sorted_by(|a, b| a < b) {
            return None;
        }
        let mut y = Vec::with_capacity(vertices.len());
        let mut scale = 1_f32;
        for (i, v) in vertices.iter().enumerate() {
            let p = Vec3::from(v.position);
            if !p.is_finite() || p.x != x[i % width] || p.z != z[i / width] {
                return None;
            }
            scale = scale.max(p.abs().max_element());
            y.push(p.y);
        }
        complete(indices, width, height, lake).then_some(Self {
            x: Axis::new(x),
            z: Axis::new(z),
            y,
            guard: scale * 0.00005,
        })
    }

    // The caller encloses the whole near plane as well as the eye. Every
    // triangle under this region is bounded by its three vertex heights.
    pub(super) fn above(&self, eye: Vec3, margin: Vec3) -> bool {
        if !eye.is_finite() || !margin.is_finite() || margin.min_element() < 0. {
            return false;
        }
        let lo = eye - margin - self.guard;
        let hi = eye + margin + self.guard;
        let x0 = self.x.points.partition_point(|&x| x < lo.x);
        let z0 = self.z.points.partition_point(|&z| z < lo.z);
        let x1 = self.x.points.partition_point(|&x| x <= hi.x);
        let z1 = self.z.points.partition_point(|&z| z <= hi.z);
        if x0 == 0 || z0 == 0 || x1 == self.x.points.len() || z1 == self.z.points.len() {
            return false;
        }
        (z0 - 1..=z1).all(|z| {
            let row = z * self.x.points.len();
            self.y[row + x0 - 1..=row + x1].iter().all(|&y| y < lo.y)
        })
    }

    // Only call after above(). At any cross section between the eye and
    // the nearest side of the box, bound every ray to it. If that whole
    // interval passes below the surface, continuity forces a crossing.
    // Skipping sections can miss occlusion but cannot invent a crossing.
    pub(super) fn hides(&self, eye: Vec3, min: Vec3, max: Vec3) -> bool {
        if !min.is_finite() || !max.is_finite() || !min.cmple(max).all() {
            return false;
        }
        let delta = (min + max) * 0.5 - eye;
        let width = self.x.points.len();
        let (rows, cols, row_stride, col_stride, d, u) = if delta.z.abs() >= delta.x.abs() {
            (&self.z, &self.x, width, 1, 2, 0)
        } else {
            (&self.x, &self.z, 1, width, 0, 2)
        };
        let lo = min - eye;
        let hi = max - eye;
        let guard = self
            .guard
            .max(0.00005 * lo.abs().max(hi.abs()).max_element());
        let (near, far) = if lo[d] > 0. {
            (lo[d], hi[d])
        } else {
            (-hi[d], -lo[d])
        };
        if near <= guard || !far.is_finite() {
            return false;
        }
        let left = (lo[u] / near).min(lo[u] / far);
        let right = (hi[u] / near).max(hi[u] / far);
        let top = (hi.y / near).max(hi.y / far);
        let start = rows.after(eye[d].min(max[d]) + guard);
        let end = rows.after((eye[d].max(min[d]) - guard).next_down());
        // Space the probes in model units. Otherwise the dense sections
        // of a nonuniform grid can consume all probes near the camera.
        let mut i = start;
        while i < end {
            let row = rows.points[i];
            let base = i * row_stride;
            i = rows.after(row + near / 16.);
            let distance = (row - eye[d]).abs();
            let low = eye[u] + distance * left - guard;
            let high = eye[u] + distance * right + guard;
            if low <= cols.points[0] || high >= cols.points[cols.points.len() - 1] {
                continue;
            }
            let ceiling = eye.y + distance * top + guard;
            // Include both bracketing vertices and every valley in between.
            let mut j = cols.after(low.next_down()) - 1;
            while self.y[base + j * col_stride] > ceiling {
                if cols.points[j] >= high {
                    return true;
                }
                j += 1;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Vertex;
    use bytemuck::Zeroable;

    #[test]
    fn lookup_respects_exact_edges_and_tightly_spaced_samples() {
        let axis = Axis::new(vec![-56., -2.1, 0., 0.00001, 0.00002, 0.00003, 1., 56.]);
        for &edge in &axis.points {
            for v in [edge.next_down(), edge, edge.next_up()] {
                assert_eq!(axis.after(v), axis.points.partition_point(|&p| p <= v));
            }
        }
    }

    fn ridge(axis: usize) -> Mesh {
        let mut mesh = Mesh::default();
        for z in -2i32..=2 {
            for x in -2i32..=2 {
                let mut position = [2. * x as f32, 0., 2. * z as f32];
                if position[axis] == 0. {
                    position[1] = 3.;
                }
                let i = mesh.vertices.len() as u32;
                mesh.vertices.push(Vertex {
                    position,
                    ..Vertex::zeroed()
                });
                if x < 2 && z < 2 {
                    mesh.indices.extend([i, i + 5, i + 1, i + 1, i + 5, i + 6]);
                }
            }
        }
        mesh
    }

    #[test]
    fn requires_complete_opaque_cells_and_monotone_coordinates() {
        let mut m = ridge(2);
        m.indices.reverse();
        assert!(Terrain::from_mesh(&m).is_some());
        m.indices.copy_within(0..3, 3);
        assert!(Terrain::from_mesh(&m).is_none());
        let mut m = ridge(2);
        m.indices[3..6].copy_from_slice(&[0, 5, 6]); // overlapping triangles, missing wedge
        assert!(Terrain::from_mesh(&m).is_none());
        let mut m = ridge(2);
        m.vertices[7].position[0] = 0.25;
        assert!(Terrain::from_mesh(&m).is_none());
        let mut m = ridge(2);
        for cutoff in [-2., 0., 0.5] {
            m.material.alpha_cutoff = cutoff;
            assert!(Terrain::from_mesh(&m).is_none());
        }
        m.material.alpha_cutoff = -1.;
        m.material.transmission = 0.25;
        assert!(Terrain::from_mesh(&m).is_none());
    }

    #[test]
    fn lake_requires_opaque_upward_grid_and_independent_extra_geometry() {
        let mut m = ridge(2);
        assert!(Terrain::from_lake_mesh(&m).is_none());
        m.lake = Some(Box::new(glam::Mat4::IDENTITY));
        m.vertices.extend_from_within(0..3);
        m.indices.extend([25, 26, 27]);
        assert!(Terrain::from_mesh(&m).is_none());
        let grid = Terrain::from_lake_mesh(&m).unwrap();
        let (x, z, y) = grid.grid();
        assert_eq!((x.len(), z.len(), y.len()), (5, 5, 25));
        assert_eq!(y[2 * x.len() + 2], 3.);
        m.indices.swap(0, 1);
        assert!(Terrain::from_lake_mesh(&m).is_none());
        m.indices.swap(0, 1);
        m.material.alpha_cutoff = 0.5;
        assert!(Terrain::from_lake_mesh(&m).is_none());
        m.material.alpha_cutoff = -1.;
        *m.indices.last_mut().unwrap() = 24;
        assert!(Terrain::from_lake_mesh(&m).is_none());
    }

    #[test]
    fn imported_lake_grid_excludes_batched_gravel() {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/nature/lakebed.glb"
        ))
        .unwrap();
        let meshes = crate::mesh::load(&bytes, |_| None).unwrap();
        let grid = Terrain::from_lake_mesh(&meshes[0]).unwrap();
        let (x, z, y) = grid.grid();
        assert_eq!((x.len(), z.len()), (251, 208));
        assert!(y.len() < meshes[0].vertices.len());
        assert!(grid.above(Vec3::ZERO, Vec3::ONE));
    }

    #[test]
    fn both_axes_both_directions_and_a_gap_in_the_middle() {
        for axis in [0, 2] {
            let mut m = ridge(axis);
            let solid = Terrain::from_mesh(&m).unwrap();
            m.vertices[12].position[1] = 0.;
            let gap = Terrain::from_mesh(&m).unwrap();
            for side in [-3.5, 3.5] {
                let mut eye = Vec3::Y * 1.5;
                eye[axis] = side;
                let mut center = eye;
                center[axis] = -side;
                let min = center - 0.2;
                let max = center + 0.2;
                assert!(solid.above(eye, Vec3::splat(0.1)));
                assert!(!solid.above(eye, Vec3::splat(0.5)));
                assert!(!solid.above(eye.with_y(0.02), Vec3::splat(0.1)));
                assert!(solid.hides(eye, min, max));
                assert!(!solid.hides(eye, min, max.with_y(5.)));
                assert!(!solid.hides(eye, min.min(eye), max.max(eye)));
                assert!(!gap.hides(eye, min, max));
            }
        }
    }

    #[test]
    fn imported_nonuniform_forest_grid_blocks_the_valley_but_keeps_the_treetop() {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/nature/floor.glb"
        ))
        .unwrap();
        let meshes = crate::mesh::load(&bytes, |_| None).unwrap();
        let ground = Terrain::from_mesh(&meshes[0]).unwrap();
        let eye = Vec3::new(0., 1., 3.);
        let min = Vec3::new(-0.5, 4.3, -37.);
        let max = Vec3::new(0.5, 5.5, -36.);
        assert!(ground.above(eye, Vec3::splat(0.1)));
        assert!(ground.hides(eye, min, max));
        assert!(!ground.hides(eye, min, max.with_y(9.)));
    }
}
