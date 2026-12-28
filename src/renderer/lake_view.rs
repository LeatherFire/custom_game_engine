//! Only render texels the finite lake can read. Keep the real full-resolution
//! projection (including jitter) intact. The cropped matrix is for CPU tests.
use super::{Camera, lake::Lake, terrain::Terrain};
use glam::{Mat4, Vec2, Vec3, Vec4};

// The extrema of the nine bounded wave contributions are checked below.
const MAX_RAY_CHANGE: f32 = 0.10;
type Quad = [Vec3; 4];

/// A solid basin is optional. Each strip covers *all* cells touching the
/// water level, including islands, disjoint patches and partially wet cells.
pub(crate) struct Basin {
    ground: Terrain,
    strips: Vec<Quad>,
}

fn corners(lake: Lake) -> Quad {
    let [a, b, c, d] = lake.axes.to_array();
    let u = Vec3::new(a, 0., b);
    let v = Vec3::new(c, 0., d);
    [-u - v, u - v, u + v, v - u].map(|p| lake.center + p)
}

impl Basin {
    pub(crate) fn new(mesh: &crate::mesh::Mesh) -> Option<Box<Self>> {
        let ground = Terrain::from_lake_mesh(mesh)?;
        let marker = *mesh.lake.as_deref()?;
        let (x, z, y) = ground.grid();
        if marker.x_axis.y != 0.
            || marker.z_axis.y != 0.
            || !corners(Lake::new(marker).ok()?).iter().all(|p| {
                p.x > x[0] + 0.01
                    && p.x < x[x.len() - 1] - 0.01
                    && p.z > z[0] + 0.01
                    && p.z < z[z.len() - 1] - 0.01
            })
        {
            return None;
        }
        let h = marker.w_axis.y;
        let mut strips = Vec::new();
        for (j, pair) in z.windows(2).enumerate() {
            let wet = |&i: &usize| y[j * x.len() + i].min(y[(j + 1) * x.len() + i]) <= h + 0.025;
            if let Some(first) = (0..x.len()).find(wet) {
                let last = (first..x.len()).rfind(wet).unwrap();
                let a = x[first.saturating_sub(1)];
                let b = x[(last + 1).min(x.len() - 1)];
                strips.push([
                    Vec3::new(a, h, pair[0]),
                    Vec3::new(b, h, pair[0]),
                    Vec3::new(b, h, pair[1]),
                    Vec3::new(a, h, pair[1]),
                ]);
            }
        }
        Some(Box::new(Self { ground, strips }))
    }

    // A ray from the near plane to dry ground at water level must cross
    // a front-facing opaque triangle first. Otherwise use the whole marker.
    fn valid(&self, model: Mat4, eye: Vec3, near_radius: f32) -> bool {
        if model.x_axis.y != 0.
            || model.z_axis.y != 0.
            || model.y_axis.x != 0.
            || model.y_axis.z != 0.
            || model.y_axis.y <= 0.
            || model.determinant() <= 1e-6
        {
            return false;
        }
        let inv = model.inverse();
        let margin = Vec3::new(
            inv.row(0).truncate().length(),
            inv.row(1).truncate().length(),
            inv.row(2).truncate().length(),
        ) * near_radius;
        self.ground.above(inv.transform_point3(eye), margin)
    }
}

#[derive(Clone, Copy)]
pub(super) struct View {
    pub rect: [u32; 4],
    pub crop: Mat4,
}

// Clip in homogeneous space before dividing. Looking along the surface can
// put two corners behind the eye, even when every pixel contains water.
fn include(quad: Quad, clip: Mat4, lo: &mut Vec2, hi: &mut Vec2) {
    let mut points = [Vec4::ZERO; 12];
    points[..4].copy_from_slice(&quad.map(|p| clip * p.extend(1.)));
    let mut n = 4;
    for side in [Vec4::X, -Vec4::X, Vec4::Y, -Vec4::Y] {
        let plane = Vec4::W * 1.0001 + side;
        let mut prev = points[n - 1];
        let mut a = plane.dot(prev);
        let input = points;
        let mut next = 0;
        for &p in &input[..n] {
            let b = plane.dot(p);
            if (a < 0.) != (b < 0.) {
                points[next] = prev.lerp(p, a / (a - b));
                next += 1;
            }
            if b >= 0. {
                points[next] = p;
                next += 1;
            }
            prev = p;
            a = b;
        }
        if next == 0 {
            return;
        }
        n = next;
    }
    for p in &points[..n] {
        let ndc = p.truncate().truncate() / p.w;
        if !ndc.is_finite() || p.w <= 0. {
            *lo = Vec2::NEG_ONE;
            *hi = Vec2::ONE;
            return;
        }
        *lo = lo.min(ndc);
        *hi = hi.max(ndc);
    }
}

impl View {
    pub(super) fn full(w: u32, h: u32) -> Self {
        Self {
            rect: [0, 0, w, h],
            crop: Mat4::IDENTITY,
        }
    }

    pub(super) fn new(
        lake: Lake,
        basin: Option<(&Basin, Mat4)>,
        camera: Camera,
        clip: Mat4,
        size: [u32; 2],
        wind: bool,
    ) -> Self {
        let [w, h] = size;
        let size = Vec2::new(w as f32, h as f32);
        let tangent = (camera.fov.to_radians() * 0.5).tan();
        // Reciprocal of the smallest forward cosine, including projection jitter.
        let radius = (Vec2::ONE + size.recip() * 2.) * Vec2::new(size.x / size.y, 1.) * tangent;
        let sec = radius.extend(1.).length();
        if sec > 7.5 {
            return Self::full(w, h);
        }
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = -lo;
        if let Some((b, model)) = basin
            && b.valid(model, camera.eye, 0.05 * sec + 0.01)
        {
            for &strip in &b.strips {
                include(strip, clip * model, &mut lo, &mut hi);
            }
        } else {
            include(corners(lake), clip, &mut lo, &mut hi);
        }
        if !lo.cmple(hi).all() {
            return Self {
                rect: [0; 4],
                crop: Mat4::IDENTITY,
            };
        }
        if wind {
            // Two reflections rotate the view ray by <= twice the normal tilt.
            // The shader bends only the path after water contact, so even the
            // final unit direction changes by <= 2*max_slope. For plane P of
            // the original cone the new dot product grows by <= |P|*delta.
            // Divide by forward cosine to express that distance in NDC.
            for axis in 0..2 {
                let expand = |edge: f32| {
                    (clip.row(axis) - clip.row(3) * edge).truncate().length() * MAX_RAY_CHANGE * sec
                };
                lo[axis] -= expand(lo[axis]);
                hi[axis] += expand(hi[axis]);
            }
        }
        // Bilinear neighbours, derivative quads and projected rounding.
        let a = Vec2::new(lo.x, -hi.y);
        let b = Vec2::new(hi.x, -lo.y);
        let start = (((a + 1.) * size * 0.5 - 4.).floor().max(Vec2::ZERO)).as_uvec2();
        let end = (((b + 1.) * size * 0.5 + 4.).ceil().min(size)).as_uvec2();
        let span = end - start;
        let scale = size / span.as_vec2();
        let shift = (size - 2. * start.as_vec2()) / span.as_vec2() - 1.;
        let mut crop = Mat4::from_scale(scale.extend(1.));
        crop.w_axis.x = shift.x;
        crop.w_axis.y = -shift.y;
        Self {
            rect: [start.x, start.y, span.x, span.y],
            crop,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::jittered_clip;

    #[test]
    fn bound_includes_all_shader_wave_extrema() {
        // Each filtered wave can independently scale its vector by [-1,1].
        // Convexity puts the maximum norm at one of the 512 box corners.
        let shader = include_str!("../shaders/lake.wgsl");
        assert!(shader.contains("swell+(.52+1.13*amplitude*amplitude)*ripples"));
        let waves: Vec<_> = shader
            .lines()
            .filter_map(|line| line.split_once("wave(vec2f("))
            .enumerate()
            .map(|(i, (_, args))| {
                let (k, rest) = args.split_once(')').unwrap();
                let (x, z) = k.split_once(',').unwrap();
                let slope: f32 = rest
                    .rsplit_once(',')
                    .unwrap()
                    .1
                    .split_once(')')
                    .unwrap()
                    .0
                    .parse()
                    .unwrap();
                Vec2::new(x.parse().unwrap(), z.parse().unwrap()).normalize()
                    * slope
                    * if i < 3 { 1. } else { 1.65 }
            })
            .collect();
        assert_eq!(waves.len(), 9);
        for mask in 0..1 << waves.len() {
            let mut slope = Vec2::ZERO;
            for (i, wave) in waves.iter().enumerate() {
                slope += if mask & (1 << i) == 0 { *wave } else { -*wave };
            }
            assert!(2. * slope.length() < MAX_RAY_CHANGE);
        }
    }

    #[test]
    fn cropped_frustum_contains_water_and_bent_rays() {
        let lake = Lake::new(Mat4::from_rotation_y(0.42) * Mat4::from_scale(Vec3::new(8., 1., 3.)))
            .unwrap();
        let mut checks = 0;
        for [w, h] in [[1920, 1080], [801, 923], [1880, 415]] {
            for (eye, fov) in [
                (Vec3::new(0., 0.18, 1.), 46.),
                (Vec3::new(9., 7., 15.), 28.),
                (Vec3::new(1., 3., 6.), 86.),
            ] {
                let camera = Camera {
                    mount: None,
                    eye,
                    focus: Vec3::ZERO,
                    fov,
                };
                let clip = jittered_clip(camera, w as f32, h as f32, 7);
                let view = View::new(lake, None, camera, clip, [w, h], true);
                let [x, y, width, height] = view.rect;
                assert!(x + width <= w && y + height <= h);
                let [a, b, _, d] = corners(lake);
                for i in 0..=20 {
                    for j in 0..=20 {
                        let p = a + (b - a) * (i as f32 / 20.) + (d - a) * (j as f32 / 20.);
                        let visible = |q| {
                            let v = clip.project_point3(q);
                            v.truncate().abs().max_element() <= 1. && v.z > 0. && v.z <= 1.
                        };
                        if !visible(p) {
                            continue;
                        }
                        let ray = (p - eye).normalize();
                        for n in [Vec3::Y, Vec3::new(0.049, 1., 0.), Vec3::new(0., 1., -0.049)] {
                            let bent = ray.reflect(n.normalize()).reflect(Vec3::Y);
                            for q in [p, p + bent * 250.] {
                                if visible(q) {
                                    let cropped = (view.crop * clip).project_point3(q);
                                    assert!(cropped.truncate().abs().max_element() <= 1.0001);
                                    checks += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(checks > 1000);
    }

    #[test]
    fn incomplete_or_unsafe_basin_falls_back_to_marker() {
        let bytes = include_bytes!("../../assets/nature/lakebed.glb");
        let meshes = crate::mesh::load(bytes, |_| None).unwrap();
        let m = &meshes[0];
        let lake = Lake::new(*m.lake.as_deref().unwrap()).unwrap();
        let basin = Basin::new(m).unwrap();
        let mut camera = Camera {
            mount: None,
            eye: Vec3::new(0., 6., 40.),
            focus: Vec3::new(21., 3., 35.),
            fov: 46.,
        };
        let rect = |cam: Camera, b| {
            View::new(
                lake,
                b,
                cam,
                jittered_clip(cam, 1920., 1080., 1),
                [1920, 1080],
                true,
            )
            .rect
        };
        let solid = Some((&*basin, Mat4::IDENTITY));
        assert_eq!(rect(camera, solid), [0; 4]);
        assert_ne!(rect(camera, None), [0; 4]);
        camera.eye.y = 0.18;
        assert_eq!(rect(camera, solid), rect(camera, None));
        assert_eq!(
            rect(camera, Some((&basin, Mat4::from_rotation_x(0.2)))),
            rect(camera, None)
        );
    }
}
