//! Click-time tests against the original rigid triangles. Geometry and names
//! belong to the asset cache. Instances contribute only a transform and ID.
#[cfg(all(target_os = "macos", feature = "editor"))]
#[path = "editor_pick.rs"]
mod editor_pick;

use crate::{
    assets::Assets,
    mesh::Mesh,
    renderer::perspective,
    scene::{Camera, Object, Scene},
};
use glam::{DVec3, Mat3, Mat4, Vec3};
use std::ops::Range;

/// Stable within a scene. Neither the JS game nor paint commands need a
/// triangle index, material batch number or a particular visibility backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PickId {
    model: u32,
    node: u32,
}

impl PickId {
    // An ID-buffer readback could enter here after checking the submitted
    // scene generation. Resolve names from shared metadata, never from RGB.
    pub fn resolve(self, scene: &Scene, assets: &Assets) -> Option<String> {
        let object = scene.object(self.model)?;
        let part = assets
            .meshes
            .get(&object.shape)?
            .iter()
            .filter_map(|mesh| mesh.pick.as_deref())
            .flat_map(|surface| &surface.parts)
            .find(|part| part.node == self.node)?;
        Some(format!("{}:{}:{}", self.model, self.node, part.name))
    }
}

pub(crate) struct Part {
    pub node: u32,
    pub name: String,
    pub indices: Range<u32>,
    min: Vec3,
    max: Vec3,
}

impl Part {
    pub(crate) fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub(crate) fn new(node: u32, name: String, indices: Range<u32>) -> Self {
        Self {
            node,
            name,
            indices,
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        }
    }
}

enum Indices {
    Narrow(Box<[u16]>),
    Wide(Box<[u32]>),
}

pub(crate) struct Surface {
    /// Empty for built-in primitives, which only occlude a pick.
    pub parts: Vec<Part>,
    pub base: Vec3,
    positions: Box<[Vec3]>,
    indices: Indices,
    double_sided: bool,
}

impl Surface {
    /// Called after GPU upload. Keep the existing compact index stream if
    /// available, dropping any appended LODs. Never retain UVs or full vertices.
    pub(crate) fn new(mesh: &mut Mesh, compact: Option<Vec<u16>>, count: u32) -> Self {
        let positions: Box<[_]> = mesh
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .collect();
        let mut parts = std::mem::take(&mut mesh.parts);
        // Preview fitting can change positions after loading. Bound only
        // referenced vertices in their final, baked model coordinates.
        for part in &mut parts {
            let range = part.indices.start as usize..part.indices.end as usize;
            for &i in &mesh.indices[range] {
                let p = positions[i as usize];
                part.min = part.min.min(p);
                part.max = part.max.max(p);
            }
        }
        let indices = if let Some(mut data) = compact {
            data.truncate(count as usize);
            Indices::Narrow(data.into_boxed_slice())
        } else {
            let mut data = std::mem::take(&mut mesh.indices);
            data.truncate(count as usize);
            Indices::Wide(data.into_boxed_slice())
        };
        let m = &mesh.material;
        Self {
            base: if parts.is_empty() {
                Vec3::ONE
            } else {
                Vec3::from_slice(&m.color)
            },
            parts,
            positions,
            indices,
            // The main opaque pass writes depth for both windings. Only
            // forward_surface rejects back faces of single-sided or solid glass.
            double_sided: (m.alpha_cutoff != -2. && m.transmission == 0.)
                || (m.double_sided && m.thickness == 0.),
        }
    }

    /// CPU storage per material batch, including reserved space and names.
    pub fn bytes(&self) -> usize {
        size_of::<Self>()
            + self.parts.capacity() * size_of::<Part>()
            + self.parts.iter().map(|p| p.name.capacity()).sum::<usize>()
            + size_of_val(&*self.positions)
            + match &self.indices {
                Indices::Narrow(data) => size_of_val(&**data),
                Indices::Wide(data) => size_of_val(&**data),
            }
    }

    fn intersect<'a>(&'a self, ray: &Ray, id: u32, nearest: &mut Nearest<'a>) {
        match &self.indices {
            Indices::Narrow(data) => self.test(ray, id, nearest, data),
            Indices::Wide(data) => self.test(ray, id, nearest, data),
        }
    }

    fn test<'a, I: Copy + Into<u32>>(
        &'a self,
        ray: &Ray,
        id: u32,
        nearest: &mut Nearest<'a>,
        indices: &[I],
    ) {
        let position = |i: I| self.positions[i.into() as usize].as_dvec3();
        let triangles = |indices: &[I], part: Option<&'a Part>, nearest: &mut Nearest<'a>| {
            for tri in indices.chunks_exact(3) {
                let [a, b, c] = [tri[0], tri[1], tri[2]].map(position);
                if let Some(depth) = ray.triangle(a, b, c, self.double_sided)
                    && depth < nearest.depth
                {
                    nearest.depth = depth;
                    nearest.part = part.map(|p| (id, p));
                }
            }
        };
        if self.parts.is_empty() {
            // Use the same finite ground, beveled cube and tessellated sphere
            // as the renderer, not their much larger bounding boxes.
            triangles(indices, None, nearest);
        }
        for part in &self.parts {
            if ray.overlaps(part.min, part.max, nearest.depth) {
                let range = part.indices.start as usize..part.indices.end as usize;
                triangles(&indices[range], Some(part), nearest);
            }
        }
    }
}

struct Nearest<'a> {
    depth: f64,
    part: Option<(u32, &'a Part)>,
}

struct Ray {
    origin: DVec3,
    direction: DVec3,
    mirrored: bool,
    near: f64,
}

impl Ray {
    fn view(camera: Camera, aspect: f32, [x, y]: [f32; 2]) -> Option<(Self, f64)> {
        if !(aspect.is_finite()
            && aspect > 0.
            && (0.0..=1.).contains(&x)
            && (0.0..=1.).contains(&y))
        {
            return None;
        }
        let forward = (camera.focus - camera.eye).try_normalize()?;
        let right = forward.cross(camera.up(forward)).try_normalize()?;
        let vertical = right.cross(forward);
        let p = perspective(camera.fov.to_radians(), aspect);
        // No TAA jitter. A unit of t means one meter along the view axis,
        // so clipping works at screen corners as well as in the center.
        let direction = forward.as_dvec3()
            + right.as_dvec3() * ((2. * f64::from(x) - 1.) / f64::from(p.x_axis.x))
            + vertical.as_dvec3() * ((1. - 2. * f64::from(y)) / f64::from(p.y_axis.y));
        let depth = |ndc: f32| f64::from(p.w_axis.z / (ndc + p.z_axis.z));
        Some((
            Self {
                origin: camera.eye.as_dvec3(),
                direction,
                mirrored: false,
                near: depth(1.),
            },
            depth(0.),
        ))
    }

    fn local(&self, transform: Mat4, position: DVec3) -> Option<Self> {
        let basis = Mat3::from_mat4(transform).as_dmat3();
        let det = basis.determinant();
        if det == 0. || !det.is_finite() {
            return None;
        }
        let inverse = basis.inverse();
        // Do not normalize: differently scaled models still share one t.
        Some(Self {
            origin: inverse * (self.origin - position),
            direction: inverse * self.direction,
            mirrored: det < 0.,
            near: self.near,
        })
    }

    fn overlaps(&self, min: Vec3, max: Vec3, mut end: f64) -> bool {
        let mut start = self.near;
        for axis in 0..3 {
            let a = f64::from(min[axis]) - self.origin[axis];
            let b = f64::from(max[axis]) - self.origin[axis];
            let d = self.direction[axis];
            if d == 0. {
                if a > 0. || b < 0. {
                    return false;
                }
                continue;
            }
            let (a, b) = (a / d, b / d);
            start = start.max(a.min(b));
            end = end.min(a.max(b));
            if end < start {
                return false;
            }
        }
        true
    }

    // Möller–Trumbore with the same winding convention as the main pass.
    fn triangle(&self, a: DVec3, b: DVec3, c: DVec3, double_sided: bool) -> Option<f64> {
        let ab = b - a;
        let ac = c - a;
        let p = self.direction.cross(ac);
        let det = ab.dot(p);
        if det == 0. || (!double_sided && (det < 0.) != self.mirrored) {
            return None;
        }
        let relative = self.origin - a;
        let u = relative.dot(p) / det;
        // Include shared edges despite f64 rounding after a rotated inverse.
        const EDGE: f64 = 1e-12;
        if !(-EDGE..=1. + EDGE).contains(&u) {
            return None;
        }
        let q = relative.cross(ab);
        let v = self.direction.dot(q) / det;
        if v < -EDGE || u + v > 1. + EDGE {
            return None;
        }
        let depth = ac.dot(q) / det;
        (depth >= self.near).then_some(depth)
    }
}

pub(crate) fn cpu(
    scene: &Scene,
    assets: &Assets,
    aspect: f32,
    pointer: [f32; 2],
) -> Option<PickId> {
    let (view, depth) = Ray::view(scene.camera, aspect, pointer)?;
    let mut nearest = Nearest { depth, part: None };
    for (_, object) in scene.world.query::<&Object>().iter() {
        let Some(meshes) = assets.meshes.get(&object.shape) else {
            continue;
        };
        if !meshes.iter().any(|m| m.pick.is_some()) {
            continue;
        }
        let Some(ray) = view.local(object.transform, object.position - scene.origin) else {
            continue;
        };
        for mesh in meshes {
            if let Some(surface) = &mesh.pick
                && ray.overlaps(mesh.min, mesh.max, nearest.depth)
            {
                surface.intersect(&ray, object.id, &mut nearest);
            }
        }
    }
    let (id, part) = nearest.part?;
    Some(PickId {
        model: id,
        node: part.node,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh;

    fn view() -> (Ray, f64) {
        Ray::view(
            Camera {
                mount: None,
                eye: Vec3::ZERO,
                focus: Vec3::NEG_Z,
                fov: 90.,
            },
            1.,
            [0.5, 0.5],
        )
        .unwrap()
    }

    #[test]
    fn vehicle_camera_pick_ray_uses_chassis_roll_and_handles_a_vertical_view() {
        use crate::game::{Commands, Vehicle};
        let mut scene = Scene::default();
        let mut c = Commands::default();
        let car = c
            .vehicle(Vehicle {
                rotation: [0., 0., std::f64::consts::FRAC_PI_2],
                ..Default::default()
            })
            .unwrap();
        c.vehicle_camera(car, [0.; 3], [0., 0., -1.], 90., Default::default());
        scene.apply_commands(&mut c).unwrap();
        let (right, _) = Ray::view(scene.camera, 1., [1., 0.5]).unwrap();
        assert!(right.direction.abs_diff_eq(DVec3::new(0., 1., -1.), 1e-5));
        c.vehicle_camera(car, [0.; 3], [0., 1., 0.], 90., Default::default());
        scene.apply_commands(&mut c).unwrap();
        let (above, _) = Ray::view(scene.camera, 1., [0.5, 0.]).unwrap();
        assert!(above.direction.abs_diff_eq(DVec3::new(-1., 0., 1.), 1e-5));
    }

    fn surface(mut mesh: Mesh) -> Surface {
        let count = mesh.indices.len() as u32;
        let compact = mesh
            .indices
            .iter()
            .map(|&i| u16::try_from(i).ok())
            .collect();
        Surface::new(&mut mesh, compact, count)
    }

    #[test]
    fn perspective_uses_top_left_origin_and_camera_depth() {
        let camera = Camera {
            mount: None,
            eye: Vec3::ZERO,
            focus: Vec3::NEG_Z,
            fov: 90.,
        };
        let (ray, far) = Ray::view(camera, 2., [0., 0.]).unwrap();
        assert!(ray.direction.abs_diff_eq(DVec3::new(-2., 1., -1.), 1e-6));
        assert!((ray.near - 0.05).abs() < 1e-6 && (far - 500.).abs() < 0.001);
        assert!(ray.overlaps(
            Vec3::new(-801., 399., -401.),
            Vec3::new(-799., 401., -399.),
            far
        ));
        assert!(!ray.overlaps(Vec3::splat(-0.01), Vec3::splat(0.01), far));
        assert!(Ray::view(camera, 1., [1.001, 0.5]).is_none());
        assert!(Ray::view(camera, 1., [f32::NAN, 0.5]).is_none());
        assert!(
            Ray::view(
                Camera {
                    focus: Vec3::Y,
                    ..camera
                },
                1.,
                [0.5, 0.5]
            )
            .unwrap()
            .0
            .direction
            .is_finite()
        );
    }

    #[test]
    fn shared_surface_keeps_distances_across_origins_scales_and_occluders() {
        let mut model = mesh::cube();
        let count = model.indices.len() as u32;
        model.parts.push(Part::new(9, "Panel".into(), 0..count));
        model.material.color = [0., 0.25, 0.5, 0.7];
        model.indices.extend([0, 0, 0]); // appended LOD is not a second surface
        let model = Surface::new(&mut model, None, count);
        assert!(matches!(&model.indices, Indices::Wide(data) if data.len() == count as usize));
        assert_eq!(model.base, Vec3::new(0., 0.25, 0.5));
        let (view, depth) = view();
        let origin = DVec3::splat(100_000.);
        let ray = |transform, z| {
            view.local(transform, origin + DVec3::new(0., 0., z) - origin)
                .unwrap()
        };
        let far = ray(Mat4::from_scale(Vec3::new(2., 0.8, 4.)), -6.);
        let close = ray(Mat4::from_rotation_y(0.3), -4.5001);
        let mut nearest = Nearest { depth, part: None };
        model.intersect(&far, 4, &mut nearest);
        assert_eq!(nearest.part.unwrap().0, 4);
        model.intersect(&close, 5, &mut nearest);
        assert_eq!(nearest.part.unwrap().0, 5);
        assert!(nearest.depth < 4. && nearest.depth > 3.9);
        assert!(!far.overlaps(Vec3::splat(-0.5), Vec3::splat(0.5), nearest.depth));
        let ground = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
        for (mesh, transform) in [
            (mesh::cube(), Mat4::IDENTITY),
            (mesh::sphere(), Mat4::IDENTITY),
            (mesh::ground(), ground),
        ] {
            let occluder = surface(mesh);
            assert_eq!(occluder.base, Vec3::ONE);
            let mut nearest = Nearest { depth, part: None };
            model.intersect(&close, 5, &mut nearest);
            occluder.intersect(&ray(transform, -2.), 6, &mut nearest);
            assert!(nearest.part.is_none() && nearest.depth <= 2.01);
            model.intersect(&far, 4, &mut nearest);
            assert!(nearest.part.is_none());
        }
        assert!(view.local(Mat4::ZERO, DVec3::ZERO).is_none());
    }

    #[test]
    fn single_sided_glass_obeys_winding_and_near_plane() {
        let (view, _) = view();
        let [a, b, c] = [
            DVec3::new(-1., -1., -2.),
            DVec3::new(1., -1., -2.),
            DVec3::new(0., 1., -2.),
        ];
        assert_eq!(view.triangle(a, b, c, false), Some(2.));
        assert_eq!(view.triangle(a, c, b, false), None);
        assert_eq!(view.triangle(a, c, b, true), Some(2.));
        assert_eq!(view.triangle(a, b, b, true), None);
        assert_eq!(view.triangle(a * 0.01, b * 0.01, c * 0.01, true), None);
        let mirrored = view
            .local(Mat4::from_scale(Vec3::new(-1., 1., 1.)), DVec3::ZERO)
            .unwrap();
        assert_eq!(mirrored.triangle(a, b, c, false), None);
        assert_eq!(mirrored.triangle(a, c, b, false), Some(2.));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn car_matches_the_three_js_hood_pixel_and_distinguishes_glass_and_sky() {
        let bytes = std::fs::read("assets/car/concept.glb").unwrap();
        let surfaces: Vec<_> = mesh::load(&bytes, |_| None)
            .unwrap()
            .into_iter()
            .map(surface)
            .collect();
        let paint = surfaces
            .iter()
            .find(|s| s.parts.iter().any(|p| p.node == 44))
            .unwrap();
        assert!(
            paint
                .parts
                .iter()
                .any(|p| p.node == 65 && p.name == "BodyDoorLColor1")
        );
        let camera = Camera {
            mount: None,
            eye: Vec3::new(4.7, 1.65, 4.9),
            focus: Vec3::new(0., 0.76, 0.16),
            fov: 29.,
        };
        let sample = |x: f32, y: f32| {
            let (ray, depth) = Ray::view(camera, 1920. / 1080., [x / 1920., y / 1080.]).unwrap();
            let mut nearest = Nearest { depth, part: None };
            for surface in &surfaces {
                surface.intersect(&ray, 7, &mut nearest);
            }
            nearest.part.map(|(_, p)| (p.node, p.name.as_str()))
        };
        assert_eq!(sample(543., 709.), Some((44, "BodyHood")));
        assert_eq!(sample(800., 478.), Some((1, "BodyWindshield")));
        assert_eq!(sample(10., 10.), None);
    }
}
