//! Camera-relative walking. Keep the orbit and all sweeps in world-space f64.
use crate::physics::{CharacterPose, Physics};
use glam::DVec3;

const ARM: f64 = 4.2;
const PITCH: f64 = 12_f64.to_radians();
const FOV: f32 = 48.;
// Covers the near plane as well as the eye. The pivot stays inside the capsule.
const RADIUS: f64 = 0.16;

struct Angle {
    current: f64,
    target: f64,
}

impl Angle {
    fn new(value: f64) -> Self {
        Self {
            current: value,
            target: value,
        }
    }

    fn steer(&mut self, target: f64, dt: f64) {
        if self.target == target && self.current == target {
            return;
        }
        // Exact first-order response to a linearly changing target. The
        // mouse reports travel over the frame, not an impulse at its start.
        let t = 30. * dt;
        let gain = -(-t).exp_m1();
        let mean = if t > 0. { gain / t } else { 1. };
        let lag = (self.target - self.current) * (1. - gain) + (target - self.target) * mean;
        self.current = if lag.abs() < 1e-9 {
            target
        } else {
            target - lag
        };
        self.target = target;
    }
}

pub(crate) struct Follow {
    yaw: Angle,
    pitch: Angle,
    zoom: f64,
    arm: f64,
    velocity: f64,
    ground: f64,
    last_feet: DVec3,
    lift: f64,
    hidden: bool,
}

impl Follow {
    pub fn new(feet: DVec3) -> Self {
        Self {
            yaw: Angle::new(0.),
            pitch: Angle::new(PITCH),
            zoom: ARM,
            arm: ARM,
            velocity: 0.,
            ground: feet.y,
            last_feet: feet,
            lift: 0.,
            hidden: false,
        }
    }

    #[cfg(any(test, all(target_os = "macos", feature = "editor")))]
    pub fn reset(&mut self, feet: DVec3) {
        *self = Self::new(feet);
    }

    pub fn hide_avatar(&self) -> bool {
        self.hidden
    }

    pub fn steer(&mut self, input: [f32; 4], movement: [f32; 2], dt: f32) -> DVec3 {
        let [x, y, zoom, axis] = input.map(f64::from);
        let dt = f64::from(dt.max(0.));
        // Match Camera::orbit. The key axis already includes elapsed seconds.
        // Keep yaw unwrapped, including across north and during full turns.
        self.yaw.steer(self.yaw.target + x * 0.006 + axis, dt);
        self.pitch.steer(
            (self.pitch.target + y * 0.006).clamp(-7_f64.to_radians(), 52_f64.to_radians()),
            dt,
        );
        self.zoom = (self.zoom * (zoom * 0.001).exp()).clamp(3.25, 7.2);

        // Avatar rotation is a result of walking. Feeding it back into yaw
        // makes strafing curve and fights the player's explicit orbit.
        let (s, c) = self.yaw.current.sin_cos();
        let [right, back] = movement.map(f64::from);
        DVec3::new(c * right - s * back, 0., s * right + c * back)
    }

    pub fn update(
        &mut self,
        pose: CharacterPose,
        physics: &Physics,
        dt: f32,
    ) -> (DVec3, DVec3, f32) {
        let dt = f64::from(dt.max(0.));
        let (s, c) = self.yaw.current.sin_cos();
        let (up, flat) = self.pitch.current.sin_cos();
        let back = DVec3::new(-s * flat, up, c * flat);

        // Physics already interpolates the feet. Filter only the vertical
        // discontinuity of steps, keeping the pivot inside the capsule on drops.
        let rate = if pose.grounded { 11. } else { 18. };
        let error = (self.ground - pose.feet.y) * (-rate * dt).exp();
        self.ground = pose.feet.y
            + if error.abs() < 1e-6 {
                0.
            } else {
                error.clamp(-0.25, 0.25)
            };
        let base = DVec3::new(pose.feet.x, self.ground + 1.2, pose.feet.z);

        let sweep = |start: DVec3, dir: DVec3, length: f64| {
            let free = physics.camera_distance(start, start + dir * length, RADIUS);
            // A far-away endpoint subtraction may shorten a clear arm by a few ulps.
            if free + 1e-7 < length { free } else { length }
        };
        // A column entering from the side can otherwise change framing by
        // metres in one frame. Look 240 ms ahead along the current orbit.
        // Prediction only guides the spring, never replaces the real sweep.
        let yaw_speed = ((self.yaw.target - self.yaw.current) * 30.).clamp(-3., 3.);
        let right = DVec3::new(c, 0., s);
        let lateral = ((pose.feet - self.last_feet).dot(right) / dt.max(0.001)).clamp(-2., 2.);
        self.last_feet = pose.feet;
        let mut goal = self.zoom;
        if yaw_speed.abs() > 0.015 || lateral.abs() > 0.02 {
            for i in 1..=6 {
                let t = 0.04 * f64::from(i);
                let (sn, cs) = (self.yaw.current + yaw_speed * t).sin_cos();
                let dir = DVec3::new(-sn * flat, up, cs * flat);
                let free = sweep(base + right * (lateral * t), dir, self.zoom);
                goal = goal.min(free.max(1.5));
            }
        }
        // Exact critically damped spring. Approach faster than we pull away.
        let rate = if goal < self.zoom && goal < self.arm {
            21.
        } else {
            11.
        };
        let offset = self.arm - goal;
        let slope = self.velocity + rate * offset;
        let decay = (-rate * dt).exp();
        let wanted = goal + (offset + slope * dt) * decay;
        self.velocity = (self.velocity - rate * slope * dt) * decay;
        self.arm = sweep(base, back, wanted);

        // Tight quarters: raise the eye above the head without changing pitch
        // or FOV. Keep the original sweep as a limit so a low wall cannot make
        // the raised camera alternate between blocked and clear every frame.
        let t = ((2.6 - self.arm) / 1.9).clamp(0., 1.);
        let lift = 1.08 * t * t * (3. - 2. * t);
        self.lift = lift + (self.lift - lift) * (-20. * dt).exp();
        let mut pivot = base;
        if self.lift > 1e-5 {
            self.lift = sweep(base, DVec3::Y, self.lift);
            pivot.y += self.lift;
            self.arm = sweep(pivot, back, self.arm);
        }
        if self.arm < wanted {
            self.velocity = 0.;
        }

        // With a low ceiling even an overhead view can intersect the avatar.
        // Hysteresis prevents toggling on tiny contact corrections.
        let margin = if self.hidden { 0.08 } else { 0. };
        self.hidden = self.arm < 1.08 + margin && pivot.y - pose.feet.y < 2.03 + margin;
        let eye = pivot + back * self.arm;
        // A zero-length sweep must still yield a well-defined view direction.
        let focus = eye - back * self.arm.max(2.);
        (eye, focus, FOV)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{physics::BodySpec, scene::Shape};
    use glam::Vec3;

    const FAR: DVec3 = DVec3::new(60_000., 0., -80_000.);
    const DT: f32 = 1. / 60.;
    const WALK: [f32; 2] = [0., -1.];

    fn pose(feet: DVec3) -> CharacterPose {
        CharacterPose {
            feet,
            speed: 0.,
            distance: 0.,
            facing: -DVec3::Z,
            grounded: true,
        }
    }

    fn wall(origin: DVec3, ceiling: bool) -> Physics {
        let mut physics = Physics::default();
        let mut world = hecs::World::new();
        let mut fixed = |size, center| {
            let spec = BodySpec::decode(1., &Shape::Box, size).unwrap().unwrap();
            physics.insert(world.spawn(()), spec, origin + center, 0.);
        };
        // Wall front 46 cm behind the feet. Optional ceiling at 2 m.
        fixed(Vec3::new(8., 4., 0.2), DVec3::new(0., 1., 0.56));
        if ceiling {
            fixed(Vec3::new(8., 0.2, 8.), DVec3::new(0., 2.1, 0.));
        }
        physics.advance(&mut world, origin, DT);
        physics
    }

    #[test]
    fn walking_matches_the_visible_heading_without_auto_turn_or_idle_drift() {
        let physics = Physics::default();
        let mut follow = Follow::new(FAR);
        assert_eq!(follow.steer([0.; 4], WALK, DT), -DVec3::Z);
        let initial = follow.update(pose(FAR), &physics, DT);
        follow.steer([std::f32::consts::FRAC_PI_2 / 0.006, 0., 0., 0.], WALK, DT);
        for _ in 0..60 {
            follow.steer([0.; 4], WALK, DT);
        }
        assert!(follow.steer([0.; 4], WALK, DT).distance(DVec3::X) < 1e-6);
        assert!(follow.steer([0.; 4], [1., 0.], DT).distance(DVec3::Z) < 1e-6);
        let still = follow.update(pose(FAR), &physics, DT);
        for _ in 0..120 {
            assert_eq!(follow.steer([0.; 4], [0.; 2], DT), DVec3::ZERO);
            assert_eq!(follow.update(pose(FAR), &physics, DT), still);
        }
        follow.reset(FAR);
        assert_eq!(follow.update(pose(FAR), &physics, DT), initial);
    }

    #[test]
    fn continuous_turn_zoom_and_step_agree_at_30_60_and_120_hz() {
        let physics = Physics::default();
        let run = |hz: u32, origin| {
            let dt = 1. / hz as f32;
            let mut follow = Follow::new(origin);
            let mut view = follow.update(pose(origin), &physics, dt);
            for i in 0..hz {
                let wheel = if i == 0 { -150. } else { 0. };
                let movement = follow.steer([120. * dt, 20. * dt, wheel, dt], WALK, dt);
                let mut feet = origin - DVec3::Z * (1.65 * f64::from(i + 1) / f64::from(hz));
                if i >= hz / 2 {
                    feet.y += 0.22;
                }
                let before = view.0;
                view = follow.update(pose(feet), &physics, dt);
                assert!((view.0.y - before.y).abs() < 0.1);
                let aim = view.1 - view.0;
                assert!(DVec3::new(aim.x, 0., aim.z).normalize().distance(movement) < 1e-8);
            }
            (view.0 - origin, view.1 - origin)
        };
        let reference = run(60, DVec3::ZERO);
        for hz in [30, 60, 120] {
            for origin in [DVec3::ZERO, FAR] {
                let view = run(hz, origin);
                assert!(view.0.distance(reference.0) < 1e-6);
                assert!(view.1.distance(reference.1) < 1e-6);
            }
        }
    }

    #[test]
    fn wall_clips_immediately_and_releases_smoothly_without_pitch_changes() {
        let empty = Physics::default();
        for origin in [DVec3::ZERO, FAR] {
            let solid = wall(origin, false);
            let mut follow = Follow::new(origin);
            let (eye, focus, fov) = follow.update(pose(origin), &empty, DT);
            let direction = (focus - eye).normalize();
            let mut previous = eye;
            for i in 0..180 {
                let physics = if i < 60 { &solid } else { &empty };
                let (p, target, angle) = follow.update(pose(origin), physics, DT);
                assert_eq!(angle, fov);
                assert!((target - p).normalize().distance(direction) < 1e-8);
                if i < 60 {
                    assert!(p.z - origin.z <= 0.46 - RADIUS + 1e-5);
                    assert!(follow.hide_avatar() || p.y - origin.y > 2.);
                } else {
                    assert!(p.z >= previous.z && p.z - previous.z < 0.3);
                    assert!(!follow.hide_avatar());
                }
                previous = p;
            }
            assert!(eye.distance(previous) < 1e-5);
        }
    }

    #[test]
    fn orbit_anticipates_a_column_instead_of_snapping_to_it() {
        let mut physics = Physics::default();
        let mut world = hecs::World::new();
        let spec = BodySpec::decode(1., &Shape::Box, Vec3::new(0.5, 3.7, 0.56))
            .unwrap()
            .unwrap();
        physics.insert(
            world.spawn(()),
            spec,
            FAR + DVec3::new(2.57, 1.85, -1.31),
            0.,
        );
        physics.advance(&mut world, FAR, DT);
        for hz in [30, 60, 120] {
            let mut camera = Follow::new(FAR);
            let mut nearest = ARM;
            let mut peak = 0_f64;
            let mut clear = ARM;
            let mut instant = 0_f64;
            let mut approach = 0;
            let dt = 1. / hz as f32;
            for i in 0..3 * hz {
                let dx = if i < 2 * hz { -240. * dt } else { 0. };
                camera.steer([dx, 0., 0., 0.], [0.; 2], dt);
                let before = camera.arm;
                camera.update(pose(FAR), &physics, dt);
                let pivot = FAR + DVec3::Y * 1.2;
                let (s, c) = camera.yaw.current.sin_cos();
                let dir = DVec3::new(-s * PITCH.cos(), PITCH.sin(), c * PITCH.cos());
                let free = physics.camera_distance(pivot, pivot + dir * ARM, RADIUS);
                instant = instant.max(clear - free);
                clear = free;
                if camera.arm < before - 0.001 {
                    approach += 1;
                }
                peak = peak.max((before - camera.arm).abs() / f64::from(dt));
                nearest = nearest.min(camera.arm);
                assert!(!camera.hidden);
            }
            let step = peak * f64::from(dt);
            eprintln!(
                "orbit hz={hz} nearest={nearest:.4} instant_m={instant:.4} max_step_m={step:.4} approach_frames={approach}"
            );
            assert!(step < instant * 0.40);
            assert!(nearest < 2.55 && peak < 18. && camera.arm > 4.19);
        }
    }

    #[test]
    fn low_ceiling_blocks_the_lift_but_preserves_a_valid_view() {
        let physics = wall(FAR, true);
        let mut follow = Follow::new(FAR);
        for _ in 0..90 {
            let (eye, focus, _) = follow.update(pose(FAR), &physics, DT);
            assert!(eye.y <= 2. - RADIUS + 1e-5);
            assert!(eye.distance(focus) > 1.);
            assert!(follow.hide_avatar());
        }
        follow.reset(FAR);
        assert!(!follow.hide_avatar());
    }
}
