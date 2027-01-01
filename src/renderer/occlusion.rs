//! Current-frame occlusion for the camera and independent cube faces.
//! Keep a draw unless a single opaque surface covers the entire
//! wind- and depth-expanded object. Test before instancing, without a
//! depth prepass, readback or frame lag.
use super::{impostor::Tree, terrain::Terrain, visible};
use crate::{
    assets::{Assets, Geometry},
    mesh::Mesh,
    scene::{Object, Scene},
};
use glam::{Mat4, Vec3};
use std::ops::Range;

type Quad = [Vec3; 4];
const CAMERA: Range<f32> = 0.06..499.;
// Leave room inside the 0.025–90 m clip planes of reflections::views.
const CUBE: Range<f32> = 0.035..89.99;

struct Patch {
    points: Quad,
    opposite_edge: bool,
}

impl Patch {
    fn reflection(
        &self,
        model: Mat4,
        eye: Vec3,
        forward: Vec3,
        double_sided: bool,
    ) -> Option<Panel> {
        if !self.opposite_edge && !double_sided {
            return None;
        }
        let points = self.points.map(|p| model.transform_point3(p) - eye);
        Panel::project(points, forward, CUBE, !double_sided)
    }
}

/// Kept with the uploaded geometry. Never fill an imported mesh's bounding
/// box: windows, gaps in fences and concave outlines must remain open.
pub(crate) struct Occluder(Surface);

enum Surface {
    Panels(Vec<Patch>),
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
            let Some(j) = b.iter().position(|v| !a.contains(v)) else {
                continue;
            };
            let (u, v) = (a[(i + 1) % 3], a[(i + 2) % 3]);
            if u == v || !b.contains(&u) || !b.contains(&v) {
                continue;
            }
            let quad = [a[i], u, b[j], v].map(|j| Vec3::from(mesh.vertices[j as usize].position));
            let [p, q, r, s] = quad;
            if (q - p).cross(s - p).length_squared() > threshold * threshold
                && (q - r).cross(s - r).length_squared() > threshold * threshold
            {
                panels.push(Patch {
                    points: quad,
                    // The two triangles must traverse their shared edge in
                    // opposite directions to have the same projected winding.
                    opposite_edge: b[(j + 1) % 3] == v && b[(j + 2) % 3] == u,
                });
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
    fn project(points: Quad, forward: Vec3, depth: Range<f32>, front_only: bool) -> Option<Self> {
        let depths = points.map(|p| forward.dot(p));
        if depths.iter().any(|&d| !depth.contains(&d)) {
            return None;
        }
        let mut sides = [Vec3::ZERO; 4];
        for i in 0..4 {
            let n = points[i].cross(points[(i + 1) % 4]).try_normalize()?;
            let s = n.dot(points[(i + 2) % 4]);
            // In a left-handed cube view the renderer rejects CCW
            // triangles of a single-sided mesh. Test after the instance
            // transform, including any negative scale, on both triangles.
            if front_only && s >= 0. {
                return None;
            }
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
    depth: Range<f32>,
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
        dented: bool,
    ) -> Option<Self> {
        let eye = scene.camera.eye;
        let forward = clip.row(3).truncate();
        let pixel = 2. * (0.5 * scene.camera.fov.to_radians()).tan() / height;
        // Include the entire jittered near plane, even for panoramic views.
        let near = 0.05 * (1. + pixel * 0.5 * (width + 2.).hypot(height + 2.)) + 0.01;
        let mut panels = Vec::new();
        let mut land = Vec::new();
        for (_, (o, assembly)) in scene
            .world
            .query_mut::<(&Object, Option<&crate::scene::Assembly>)>()
        {
            // A folded door can uncover previously hidden geometry. Rigid
            // occluder quads are unsafe on deformed vehicle assemblies.
            if dented && assembly.is_some() {
                continue;
            }
            #[cfg(feature = "editor")]
            if scene.editor_hidden.contains(&o.id) {
                continue;
            }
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
                            let points = quad.points.map(|p| o.transform.transform_point3(p) - eye);
                            if let Some(panel) = Panel::project(points, forward, CAMERA, false)
                                && panel.area > 64. * pixel * pixel
                            {
                                panels.push(panel);
                            }
                        }
                    }
                }
            }
        }
        Self::finish(eye, forward, pixel, CAMERA, panels, land)
    }

    /// Only pass full original draws eligible for this cube face. Omit
    /// skipped models, painted ranges and mutable buffers. Camera
    /// visibility, terrain grids and wind-dependent covers are never reused.
    pub fn reflection(
        eye: Vec3,
        clip: Mat4,
        size: u32,
        candidates: impl Iterator<Item = (Mat4, &'a Geometry)>,
    ) -> Option<Self> {
        let forward = clip.row(3).truncate();
        let pixel = 2. / size as f32;
        let mut panels = Vec::new();
        for (model, mesh) in candidates {
            let Some(Occluder(Surface::Panels(patches))) = mesh.occluder.as_deref() else {
                continue;
            };
            if mesh.masked
                || mesh.blend
                || mesh.transmissive
                || mesh.plant.is_some()
                || mesh.vertex.pose.is_some()
                || mesh.regions.is_some()
                || !visible(clip * model, mesh.min, mesh.max)
            {
                continue;
            }
            for patch in patches {
                if let Some(panel) = patch.reflection(model, eye, forward, mesh.double_sided)
                    && panel.area > 64. * pixel * pixel
                {
                    panels.push(panel);
                }
            }
        }
        Self::finish(eye, forward, pixel, CUBE, panels, Vec::new())
    }

    fn finish(
        eye: Vec3,
        forward: Vec3,
        pixel: f32,
        depth: Range<f32>,
        mut panels: Vec<Panel>,
        land: Vec<Land<'a>>,
    ) -> Option<Self> {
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
            depth,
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
        self.hidden_bounds(model, min, max)
    }

    /// Bounds must enclose every vertex of the draw, including any pose or wind.
    pub(super) fn hidden_bounds(&mut self, model: Mat4, min: Vec3, max: Vec3) -> bool {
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
        if !(nearest > self.depth.start && depth + radius < self.depth.end) {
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
    fn each_cube_face_requires_both_front_triangles() {
        let eye = Vec3::new(1., -2., 3.);
        let model = Mat4::from_translation(eye);
        let mut cube = mesh::cube();
        for reversed in [false, true] {
            if reversed {
                for pair in cube.indices.chunks_exact_mut(6) {
                    pair.swap(4, 5);
                }
            }
            let proxy = Occluder::from_mesh(&cube, Vec3::ONE).unwrap();
            let Surface::Panels(patches) = &proxy.0 else {
                unreachable!()
            };
            for view in crate::reflections::views(eye) {
                let forward = view.row(3).truncate();
                let offset = Mat4::from_translation(forward * 2.) * model;
                let fronts: Vec<_> = patches
                    .iter()
                    .filter_map(|p| p.reflection(offset, eye, forward, false))
                    .collect();
                assert_eq!(fronts.len(), usize::from(!reversed));
                if let Some(panel) = fronts.first() {
                    assert!((panel.far - 1.5).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn reflection_respects_negative_scale_and_double_sided_materials() {
        let patch = Patch {
            points: wall(),
            opposite_edge: true,
        };
        let reversed = Mat4::from_scale(Vec3::new(-1., 1., 1.));
        assert!(
            patch
                .reflection(Mat4::IDENTITY, Vec3::ZERO, Vec3::NEG_Z, false)
                .is_some()
        );
        assert!(
            patch
                .reflection(reversed, Vec3::ZERO, Vec3::NEG_Z, false)
                .is_none()
        );
        assert!(
            patch
                .reflection(reversed, Vec3::ZERO, Vec3::NEG_Z, true)
                .is_some()
        );
    }

    #[test]
    fn reflection_keeps_clip_crossings_depth_ties_and_edge_pixels() {
        for z in [-0.025, -90.] {
            let mut points = wall();
            points[0].z = z;
            assert!(Panel::project(points, Vec3::NEG_Z, CUBE, true).is_none());
        }
        let panel = Panel::project(wall(), Vec3::NEG_Z, CUBE, true).unwrap();
        let mut culling = Culling::finish(
            Vec3::ZERO,
            Vec3::NEG_Z,
            2. / 512.,
            CUBE,
            vec![panel],
            Vec::new(),
        )
        .unwrap();
        let mut hidden = |x, z| {
            culling.hidden_bounds(
                Mat4::from_translation(Vec3::new(x, 0., z)),
                Vec3::splat(-0.5),
                Vec3::splat(0.5),
            )
        };
        assert!(hidden(0., -4.));
        assert!(!hidden(0., -2.5));
        assert!(!hidden(1.249, -4.));
        assert!(!hidden(0., -89.5));
        assert!(!hidden(0., 4.));
    }

    #[test]
    fn partial_visibility_and_equal_depth_never_cull() {
        let panel = Panel::project(wall(), Vec3::NEG_Z, CAMERA, false).unwrap();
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
            assert!(Panel::project(quad, Vec3::NEG_Z, CAMERA, false).is_none());
        }
        let mut crossed = wall();
        crossed.swap(0, 1);
        assert!(Panel::project(crossed, Vec3::NEG_Z, CAMERA, false).is_none());
    }
}
