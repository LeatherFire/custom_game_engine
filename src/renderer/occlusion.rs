//! Current-frame camera occlusion. Keep a draw unless a single opaque
//! surface covers the entire wind- and depth-expanded object. The tests
//! run before instancing, without a depth prepass, readback or frame lag.
use super::{impostor::Tree, terrain::Terrain, visible};
use crate::{
    assets::{Assets, Geometry},
    mesh::Mesh,
    scene::{Object, Scene},
};
use glam::{Mat4, Vec3};

type Quad = [Vec3; 4];

/// Kept with the uploaded geometry. Never fill an imported mesh's bounding
/// box: windows, gaps in fences and concave outlines must remain open.
pub(crate) struct Occluder(Surface);

enum Surface {
    Panels(Vec<Quad>),
    Land(Terrain),
}

impl Occluder {
    pub(crate) fn from_mesh(mesh: &Mesh, size: Vec3) -> Option<Box<Self>> {
        if mesh.material.alpha_cutoff != -1. || mesh.material.transmission != 0. {
            return None;
        }
        if let Some(grid) = Terrain::from_mesh(mesh) {
            return Some(Box::new(Self(Surface::Land(grid))));
        }

        // Only retain large pairs of triangles sharing an actual edge.
        // This includes the flat centres of the six bevelled box faces.
        let threshold = 0.02 * (size.x * size.y).max(size.x * size.z).max(size.y * size.z);
        let mut panels = Vec::new();
        for pair in mesh.indices.chunks_exact(6) {
            let (a, b) = pair.split_at(3);
            let Some(i) = a.iter().position(|v| !b.contains(v)) else {
                continue;
            };
            let Some(&other) = b.iter().find(|v| !a.contains(v)) else {
                continue;
            };
            let (u, v) = (a[(i + 1) % 3], a[(i + 2) % 3]);
            if u == v || !b.contains(&u) || !b.contains(&v) {
                continue;
            }
            let quad = [a[i], u, other, v].map(|j| Vec3::from(mesh.vertices[j as usize].position));
            let [p, q, r, s] = quad;
            if (q - p).cross(s - p).length_squared() > threshold * threshold
                && (q - r).cross(s - r).length_squared() > threshold * threshold
            {
                panels.push(quad);
                if panels.len() == 12 {
                    break;
                }
            }
        }
        (!panels.is_empty()).then(|| Box::new(Self(Surface::Panels(panels))))
    }
}

struct Panel {
    // Four planes through the eye, with normals pointing into the quad.
    sides: [Vec3; 4],
    far: f32,
    area: f32,
}

impl Panel {
    fn project(points: Quad, forward: Vec3) -> Option<Self> {
        let depths = points.map(|p| forward.dot(p));
        if depths.iter().any(|&d| !(0.06..499.).contains(&d)) {
            return None;
        }
        let mut sides = [Vec3::ZERO; 4];
        for i in 0..4 {
            let n = points[i].cross(points[(i + 1) % 4]).try_normalize()?;
            let s = n.dot(points[(i + 2) % 4]);
            let n = n * s.signum();
            // Both opposing vertices must lie inside every edge. This
            // rejects folded, edge-on and self-intersecting projections.
            if s.abs() <= 0.001 || n.dot(points[(i + 3) % 4]) <= 0.001 {
                return None;
            }
            sides[i] = n;
        }
        let [a, b, c, d] = std::array::from_fn(|i| points[i] / depths[i]);
        let area = (a - c).cross(b - d).length() * 0.5;
        Some(Self {
            sides,
            far: depths.into_iter().fold(0., f32::max),
            area,
        })
    }

    fn covers(&self, center: Vec3, extent: Vec3, nearest: f32) -> bool {
        nearest > self.far
            && self
                .sides
                .iter()
                .all(|n| n.dot(center) > n.abs().dot(extent))
    }
}

struct Land<'a> {
    grid: &'a Terrain,
    inverse: Mat4,
    eye: Vec3,
}

fn transformed_extent(m: Mat4, extent: Vec3) -> Vec3 {
    m.x_axis.truncate().abs() * extent.x
        + m.y_axis.truncate().abs() * extent.y
        + m.z_axis.truncate().abs() * extent.z
}

pub(super) struct Culling<'a> {
    eye: Vec3,
    forward: Vec3,
    pixel: f32,
    panels: Vec<Panel>,
    land: Vec<Land<'a>>,
    pub counts: [u32; 2],
}

impl<'a> Culling<'a> {
    pub fn gather(
        scene: &mut Scene,
        assets: &'a Assets,
        clip: Mat4,
        width: f32,
        height: f32,
    ) -> Option<Self> {
        let eye = scene.camera.eye;
        let forward = clip.row(3).truncate();
        let pixel = 2. * (0.5 * scene.camera.fov.to_radians()).tan() / height;
        // Include the entire jittered near plane, even for panoramic views.
        let near = 0.05 * (1. + pixel * 0.5 * (width + 2.).hypot(height + 2.)) + 0.01;
        let mut panels = Vec::new();
        let mut land = Vec::new();
        for (_, o) in scene.world.query_mut::<&Object>() {
            let Some(meshes) = assets.meshes.get(&o.shape) else {
                continue;
            };
            for mesh in meshes {
                let Some(surface) = &mesh.occluder else {
                    continue;
                };
                if !visible(clip * o.transform, mesh.min, mesh.max) {
                    continue;
                }
                match &surface.0 {
                    Surface::Land(grid) => {
                        let inverse = o.transform.inverse();
                        if !inverse.is_finite() {
                            continue;
                        }
                        let local = inverse.transform_point3(eye);
                        let margin = transformed_extent(inverse, Vec3::splat(near));
                        if grid.above(local, margin) {
                            land.push(Land {
                                grid,
                                inverse,
                                eye: local,
                            });
                        }
                    }
                    Surface::Panels(quads) => {
                        for quad in quads {
                            let points = quad.map(|p| o.transform.transform_point3(p) - eye);
                            if let Some(panel) = Panel::project(points, forward)
                                && panel.area > 64. * pixel * pixel
                            {
                                panels.push(panel);
                            }
                        }
                    }
                }
            }
        }
        if panels.is_empty() && land.is_empty() {
            return None;
        }
        // Bound the work in rooms built out of many boxes. Dropping an
        // occluder only causes extra drawing, never missing geometry.
        const LIMIT: usize = 24;
        if panels.len() > LIMIT {
            panels.select_nth_unstable_by(LIMIT, |a, b| b.area.total_cmp(&a.area));
            panels.truncate(LIMIT);
        }
        Some(Self {
            eye,
            forward,
            pixel,
            panels,
            land,
            counts: [0; 2],
        })
    }

    pub fn hidden(&mut self, model: Mat4, meshes: &[Geometry], tree: Option<&Tree>) -> bool {
        // Glass can contribute to the independent back-face pass even
        // behind an opaque object. Keep all parts of such models together.
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = -min;
        for m in meshes {
            if m.transmissive || m.blend {
                return false;
            }
            let (lo, hi) = (m.min - m.wind_padding, m.max + m.wind_padding);
            min = min.min(lo);
            max = max.max(hi);
        }
        if let Some(tree) = tree {
            let (lo, hi) = tree.occlusion_bounds();
            min = min.min(lo);
            max = max.max(hi);
        }
        let center = model.transform_point3((min + max) * 0.5);
        let mut extent = transformed_extent(model, (max - min) * 0.5);
        let relative = center - self.eye;
        let depth = self.forward.dot(relative);
        // Leave a whole pixel plus a numerical margin around the silhouette.
        // Never decide visibility at a clipping plane or on a depth tie.
        let far = depth + self.forward.abs().dot(extent);
        let guard = 0.01
            + self.pixel * far.max(0.)
            + 0.00001 * center.abs().max(self.eye.abs()).max_element();
        extent += Vec3::splat(guard);
        let radius = self.forward.abs().dot(extent);
        let nearest = depth - radius;
        if !(nearest > 0.06 && depth + radius < 499.) {
            return false;
        }
        self.counts[0] += 1;
        let hidden = self
            .panels
            .iter()
            .any(|p| p.covers(relative, extent, nearest))
            || self.land.iter().any(|land| {
                let c = land.inverse.transform_point3(center);
                let r = transformed_extent(land.inverse, extent);
                land.grid.hides(land.eye, c - r, c + r)
            });
        self.counts[1] += u32::from(hidden);
        hidden
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh;

    #[test]
    fn only_real_opaque_faces_occlude() {
        let mut cube = mesh::cube();
        let proxy = Occluder::from_mesh(&cube, Vec3::ONE).unwrap();
        let Surface::Panels(panels) = &proxy.0 else {
            panic!("expected opaque panels")
        };
        assert_eq!(panels.len(), 6);
        for cutoff in [-2., 0., 0.5] {
            cube.material.alpha_cutoff = cutoff;
            assert!(Occluder::from_mesh(&cube, Vec3::ONE).is_none());
        }
        cube.material.alpha_cutoff = -1.;
        cube.material.transmission = 0.01;
        assert!(Occluder::from_mesh(&cube, Vec3::ONE).is_none());
        let mut patch = mesh::ground();
        patch.indices[3..].copy_from_slice(&[0, 1, 2]); // duplicated triangle
        assert!(Occluder::from_mesh(&patch, Vec3::ONE).is_none());
    }

    fn wall() -> Quad {
        [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[x, y]| Vec3::new(x, y, -2.))
    }

    #[test]
    fn partial_visibility_and_equal_depth_never_cull() {
        let panel = Panel::project(wall(), Vec3::NEG_Z).unwrap();
        let r = Vec3::splat(0.5);
        assert!(panel.covers(Vec3::new(0., 0., -4.), r, 3.5));
        assert!(!panel.covers(Vec3::new(0., 0., -2.5), r, 2.));
        for dir in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
            // Even the nearest corner exactly touching an edge survives.
            assert!(!panel.covers(dir * 1.25 - Vec3::Z * 4., r, 3.5));
            assert!(!panel.covers(dir * 1.5 - Vec3::Z * 4., r, 3.5));
        }
    }

    #[test]
    fn reject_clipped_or_folded_panels() {
        for p in [
            Vec3::new(-1., -1., -0.04),
            Vec3::new(-1., -1., 1.),
            Vec3::new(-1., -1., -501.),
            Vec3::new(0.5, 0.5, -2.),
        ] {
            let mut quad = wall();
            quad[0] = p;
            assert!(Panel::project(quad, Vec3::NEG_Z).is_none());
        }
        let mut crossed = wall();
        crossed.swap(0, 1);
        assert!(Panel::project(crossed, Vec3::NEG_Z).is_none());
    }
}
