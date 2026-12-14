//! Conservative inner rectangles from a contiguous strip of opaque bark.
//! Never assume a tree is a solid cylinder. Use only the actual triangles
//! of the selected full-detail camera draw, with room for the wind.
use crate::{mesh::Mesh, wind::Plant};
use glam::{Mat4, Vec2, Vec3, Vec3Swizzles};

// Only test these candidate vertical edges. All vertices of the intervening
// rings still contribute to the bounds on depth and the top/bottom edges.
const COLUMNS: usize = 12;

struct Ring {
    points: [Vec3; COLUMNS],
    center: Vec3,
    extent: Vec3,
    pad: Vec3,
    end: u32,
}

pub(crate) struct Trunk {
    rings: Vec<Ring>,
}

impl Trunk {
    pub(crate) fn new(mesh: &Mesh, height: f32) -> Option<Box<Self>> {
        if mesh.material.alpha_cutoff != -1.
            || mesh.material.transmission != 0.
            || !height.is_finite()
            || height <= 0.
        {
            return None;
        }
        // A grid of quads wrapped around a UV seam. Verify the entire
        // oriented triangle prefix, including the shared diagonals.
        let stride = *mesh.indices.get(4)? as usize;
        if !(COLUMNS + 1..=65).contains(&stride) {
            return None;
        }
        let sides = stride - 1;
        let mut rings = Vec::new();
        for (row, vertices) in mesh.vertices.chunks_exact(stride).take(20).enumerate() {
            if row > 0 {
                let begin = (row - 1) * sides * 6;
                let Some(indices) = mesh.indices.get(begin..begin + sides * 6) else {
                    break;
                };
                let valid = indices.chunks_exact(6).enumerate().all(|(j, pair)| {
                    let a = ((row - 1) * stride + j) as u32;
                    let b = a + stride as u32;
                    pair == [a, a + 1, b + 1, b + 1, b, a]
                });
                if !valid {
                    break;
                }
            }
            // A seam with nonidentical positions could leave a projected
            // crack. Start again above it, never bridge a missing edge.
            if vertices[0].position != vertices[sides].position {
                if rings.len() >= 3 {
                    break;
                }
                rings.clear();
                continue;
            }
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            let mut radius = 0_f32;
            for v in &vertices[..sides] {
                let p = Vec3::from(v.position);
                if !p.is_finite() {
                    return None;
                }
                min = min.min(p);
                max = max.max(p);
                radius = radius.max(p.xz().length());
            }
            if min.y > height * 0.4 {
                break;
            }
            // In plant_tilt, trunk bend <= h and flutter <= 7*r/H.
            // Scaling the existing full sweep by their maximum bounds
            // both the linear and the smaller quadratic displacement.
            let top = min.y.abs().max(max.y.abs());
            let factor = (top.max(7. * radius) / height).min(1.);
            let pad =
                Plant::Tree.padding(Vec3::X * radius, Vec3::Y * top) * factor + Vec3::splat(0.001);
            rings.push(Ring {
                points: std::array::from_fn(|i| Vec3::from(vertices[i * sides / COLUMNS].position)),
                center: (min + max) * 0.5,
                extent: (max - min) * 0.5 + pad,
                pad,
                end: (row * sides * 6) as u32,
            });
        }
        (rings.len() >= 3).then(|| Box::new(Self { rings }))
    }

    // A positive winding around a screen point guarantees at least one
    // front-facing triangle there, even for a non-convex or folded strip.
    // Walk the bottom ring from the left column to the right in increasing
    // index order (wrapping at the verified seam), then up, back and down.
    // Keep every boundary edge strictly outside the emitted rectangle.
    pub(super) fn project(
        &self,
        clip_from_local: Mat4,
        index_end: u32,
        mut emit: impl FnMut(Vec2, Vec2, f32),
    ) {
        let x = clip_from_local.row(0);
        let y = clip_from_local.row(1);
        let w = clip_from_local.row(3);
        let ax = x.truncate().abs();
        let ay = y.truncate().abs();
        let aw = w.truncate().abs();
        let mut left = [f32::NEG_INFINITY; COLUMNS];
        let mut right = [f32::INFINITY; COLUMNS];
        let mut bottom = 0.;
        let mut far = 0_f32;
        for (i, ring) in self.rings.iter().enumerate() {
            if ring.end > index_end {
                break;
            }
            let center = ring.center.extend(1.);
            let depth = w.dot(center);
            let spread = aw.dot(ring.extent);
            let near = depth - spread;
            far = far.max(depth + spread);
            if !(near > 0.06 && far < 499.) {
                break;
            }
            let mid = y.dot(center) / depth;
            // Bound perspective division over the full ring: the difference
            // from y/w is (dy - mid*dw)/(w + dw), denominator >= near.
            let height = (ay.dot(ring.extent) + mid.abs() * spread) / near;
            if i == 0 {
                bottom = mid + height;
            }
            let dx = ax.dot(ring.pad);
            let dw = aw.dot(ring.pad);
            for (j, p) in ring.points.iter().enumerate() {
                let p = p.extend(1.);
                let mid = x.dot(p) / w.dot(p);
                let half = (dx + mid.abs() * dw) / near;
                left[j] = left[j].max(mid + half);
                right[j] = right[j].min(mid - half);
            }
            if i >= 2 && i % 2 == 0 {
                let lo = Vec2::new(left.into_iter().fold(f32::INFINITY, f32::min), bottom);
                let hi = Vec2::new(
                    right.into_iter().fold(f32::NEG_INFINITY, f32::max),
                    mid - height,
                );
                if lo.cmplt(hi).all() && lo.is_finite() && hi.is_finite() {
                    emit(lo, hi, far);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pine() -> Mesh {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/nature/pine.glb"
        ))
        .unwrap();
        crate::mesh::load(&bytes, |_| None).unwrap().remove(0)
    }

    #[test]
    fn pine_requires_a_closed_opaque_prefix() {
        let mut m = pine();
        assert!(Trunk::new(&m, 17.4).is_some());
        m.material.alpha_cutoff = 0.5;
        assert!(Trunk::new(&m, 17.4).is_none());
        m.material.alpha_cutoff = -1.;
        m.indices.swap(18, 19);
        assert!(Trunk::new(&m, 17.4).is_none());
        m.indices.swap(18, 19);
        for ring in m.vertices.chunks_exact_mut(25).take(20) {
            ring[24].position[0] += 0.0001;
        }
        assert!(Trunk::new(&m, 17.4).is_none());
    }
    #[test]
    fn camera_and_draw_must_include_bark() {
        let m = pine();
        let trunk = Trunk::new(&m, 17.4).unwrap();
        let project = |distance, end| {
            let eye = Vec3::new(0., 1., distance);
            let clip = Mat4::perspective_rh(0.8, 1.5, 500., 0.05)
                * Mat4::look_to_rh(eye, Vec3::NEG_Z, Vec3::Y);
            let mut n = 0;
            trunk.project(clip, end, |lo, hi, far| {
                assert!(lo.cmplt(hi).all() && far > distance);
                n += 1;
            });
            n
        };
        let end = m.indices.len() as u32;
        assert!(project(3., end) >= 2);
        assert_eq!(project(3., 0), 0);
        assert_eq!(project(0.1, end), 0);
        assert_eq!(project(-3., end), 0);
    }

    #[test]
    fn inner_corners_have_front_facing_bark_in_the_submitted_prefix() {
        let mesh = pine();
        let trunk = Trunk::new(&mesh, 17.4).unwrap();
        let mut checks = 0;
        for i in 0..16 {
            let yaw = i as f32 * std::f32::consts::TAU / 16.;
            let eye = Vec3::new(1., 1.3, 3.);
            let clip = Mat4::perspective_rh(0.8, 1.5, 500., 0.05)
                * Mat4::look_at_rh(eye, Vec3::Y, Vec3::Y)
                * Mat4::from_rotation_y(yaw);
            let ndc: Vec<_> = mesh
                .vertices
                .iter()
                .map(|v| clip.project_point3(Vec3::from(v.position)).truncate())
                .collect();
            for end in [6 * 24 * 5, 6 * 24 * 11] {
                trunk.project(clip, end, |lo, hi, _| {
                    for p in [lo, hi, Vec2::new(lo.x, hi.y), Vec2::new(hi.x, lo.y)] {
                        let covered = mesh.indices[..end as usize].chunks_exact(3).any(|tri| {
                            let [a, b, c] = [0, 1, 2].map(|j| ndc[tri[j] as usize] - p);
                            a.perp_dot(b) > 0. && b.perp_dot(c) > 0. && c.perp_dot(a) > 0.
                        });
                        assert!(covered);
                        checks += 1;
                    }
                });
            }
        }
        assert!(checks >= 128);
    }
}
