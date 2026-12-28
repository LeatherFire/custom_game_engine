//! Conservatively bound all points sampled by the camera in a sun map.
use super::{MAP_SIZE, SUN_RADII};
use crate::wind::TreeBounds;
use glam::{Mat4, Vec3};

fn light_axis(sun: Vec3, ray: Vec3) -> Vec3 {
    // Nearly parallel directions can lose perpendicularity when a
    // difference of two large products is rounded before normalization.
    sun.as_dvec3()
        .cross(ray.as_dvec3())
        .normalize_or_zero()
        .as_vec3()
}

struct Interval {
    axis: Vec3,
    lo: f32,
    hi: f32,
}

pub(super) struct Receivers {
    eye: Vec3,
    spans: [Interval; 4],
    sides: Vec<Vec3>,
}

impl Receivers {
    pub fn new(inverse: Mat4, eye: Vec3, sun: Vec3, directed: bool) -> Self {
        // Reverse Z: z=0 gives the far corners. The hull of these four
        // points and the eye also includes the full fog integration rays.
        let rays = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
            .map(|[x, y]| inverse.project_point3(Vec3::new(x, y, 0.)) - eye);
        let spans = rays.map(|ray| {
            // An axis perpendicular to the light has exactly the same
            // coordinate at a caster and its shadow, even off camera.
            // A parallel ray gives a zero axis and cannot reject anything.
            let axis = light_axis(sun, ray);
            let mut lo = 0_f32;
            let mut hi = 0_f32;
            for r in rays {
                let d = axis.dot(r);
                lo = lo.min(d);
                hi = hi.max(d);
            }
            Interval { axis, lo, hi }
        });
        // Extrude the receiver hull only towards the light. A frustum side
        // facing the sun remains a separating plane even when the sun is
        // inside the image and all four projected intervals are very wide.
        let mut sides = Vec::new();
        if directed {
            for i in 0..4 {
                let mut axis = light_axis(rays[i], rays[(i + 1) % 4]);
                if axis.dot(rays[(i + 2) % 4]) < 0. {
                    axis = -axis;
                }
                if axis.dot(sun) > 0.0001 && rays.iter().all(|r| axis.dot(*r) > -0.001) {
                    sides.push(axis);
                }
            }
        }
        Self { eye, spans, sides }
    }

    pub fn overlaps(
        &self,
        cascade: usize,
        model: Mat4,
        min: Vec3,
        max: Vec3,
        tree: Option<&TreeBounds>,
    ) -> bool {
        // Match visibility() in lighting.wgsl. Include normal bias, blocker
        // search, PCF, bilinear footprint on diagonal axes and a guard band.
        let texel = 2. * SUN_RADII[cascade] / MAP_SIZE as f32;
        let bias = [0.003, 0.011, 0.04][cascade];
        let radius = if cascade == 0 { 22. } else { 1.6 };
        let guard = bias + (radius + 2.) * texel + 0.01;
        let center = model.transform_point3((min + max) * 0.5) - self.eye;
        let extent = (max - min) * 0.5;
        // Near-map blocker search and PCF tilt their comparison depth
        // by at most 1/0.16 times the radial footprint (lighting.wgsl).
        let behind = if cascade == 0 { 22. * texel / 0.16 } else { 0. };
        if self.sides.iter().any(|&n| {
            let a = model.transpose() * n.extend(0.);
            n.dot(center) + a.truncate().abs().dot(extent) + guard + behind < 0.
        }) {
            return false;
        }
        self.spans.iter().all(|span| {
            let axis = span.axis;
            let local = Vec3::new(
                axis.dot(model.x_axis.truncate()),
                axis.dot(model.y_axis.truncate()),
                axis.dot(model.z_axis.truncate()),
            );
            let half = local.abs().dot(extent) + guard;
            let d = axis.dot(center);
            if d + half < span.lo || d - half > span.hi {
                return false;
            }
            if let Some(bounds) = tree {
                let offset = axis.dot(model.w_axis.truncate() - self.eye);
                let (lo, hi) = bounds.span(local.extend(offset));
                return hi + guard >= span.lo && lo - guard <= span.hi;
            }
            true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{renderer::jittered_clip, scene::Camera};

    #[test]
    fn a_ray_almost_parallel_to_the_sun_keeps_its_light_space_axis() {
        let sun = Vec3::new(-0.49738985, 0.5862095, 0.6395012);
        let ray = Vec3::new(-333.74854, 393.34656, 429.10532);
        assert!(light_axis(sun, ray).dot(sun).abs() < 1e-6);
        assert_eq!(light_axis(sun, sun), Vec3::ZERO);
    }

    #[test]
    fn looking_into_the_sun_never_requires_a_caster_behind_the_eye() {
        let camera = Camera {
            mount: None,
            eye: Vec3::ZERO,
            focus: Vec3::NEG_Z,
            fov: 50.,
        };
        let inverse = jittered_clip(camera, 1920., 1080., 5).inverse();
        let keep = |sun: Vec3, z: f32, directed: bool| {
            Receivers::new(inverse, Vec3::ZERO, sun, directed).overlaps(
                0,
                Mat4::from_translation(Vec3::Z * z),
                Vec3::ZERO,
                Vec3::ZERO,
                None,
            )
        };
        assert!(keep(Vec3::NEG_Z, 4., false));
        assert!(!keep(Vec3::NEG_Z, 4., true));
        assert!(keep(Vec3::NEG_Z, -4., true));
        assert!(keep(Vec3::Z, 4., true));
        // Always allow for tilted comparisons in the near map.
        assert!(keep(Vec3::NEG_Z, 0.45, true));
    }

    #[test]
    fn offscreen_casters_reaching_camera_rays_or_filter_taps_survive() {
        let camera = Camera {
            mount: None,
            eye: Vec3::ZERO,
            focus: Vec3::NEG_Z,
            fov: 48.,
        };
        for sample in 1..=16 {
            let inverse = jittered_clip(camera, 640., 360., sample).inverse();
            let area = Receivers::new(inverse, camera.eye, Vec3::Y, true);
            for (cascade, reach) in [0.12, 0.06, 0.29].into_iter().enumerate() {
                let retained = |p| {
                    area.overlaps(
                        cascade,
                        Mat4::from_translation(p),
                        Vec3::ZERO,
                        Vec3::ZERO,
                        None,
                    )
                };
                // Above the eye and entirely outside the main camera.
                for x in [-1., 1.] {
                    let edge = inverse.project_point3(Vec3::new(x, 1., 0.01));
                    assert!(retained(edge + Vec3::new(x * reach, 16., 0.)));
                }
                assert!(!retained(Vec3::new(0., 16., 4.)));
            }
        }
    }
}
