//! Single query-driven player. Its capsule participates in sweeps only,
//! so it cannot push rigid bodies or obstruct its own follow camera.
use super::{Physics, STEP};
use glam::{DQuat, DVec3};
use rapier3d_f64::{
    control::{CharacterAutostep, CharacterLength::Absolute, KinematicCharacterController},
    parry::query::{ShapeCastOptions, cast_shapes},
    prelude::{Ball, Capsule, PhysicsWorld, Pose, QueryFilter, Ray, Vector},
};

const HEIGHT: f64 = 1.78;
const RADIUS: f64 = 0.32;
const GAP: f64 = 0.002;
const WALK: f64 = 1.65;
const ACCELERATION: f64 = 8.25;
const BRAKING: f64 = 11.;
const TURN_RATE: f64 = 10.;
const IDLE_SPEED: f64 = 0.001;
const CLIMB: f64 = 43_f64.to_radians();

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacterPose {
    pub feet: DVec3,
    /// Actual horizontal travel after contact resolution, in meters/second.
    pub speed: f64,
    /// Accumulated horizontal meters since spawn. Falling is not a stride.
    pub distance: f64,
    pub facing: DVec3,
    pub grounded: bool,
}

pub(super) struct Character {
    controller: KinematicCharacterController,
    capsule: Capsule,
    previous: CharacterPose,
    current: CharacterPose,
    desired: DVec3,
    velocity: DVec3,
    vertical: f64,
}

impl Character {
    fn new(feet: DVec3) -> Self {
        let pose = CharacterPose {
            feet,
            speed: 0.,
            distance: 0.,
            facing: DVec3::NEG_Z,
            grounded: false,
        };
        Self {
            controller: KinematicCharacterController {
                up: Vector::Y,
                offset: Absolute(GAP),
                slide: true,
                autostep: Some(CharacterAutostep {
                    max_height: Absolute(0.18),
                    min_width: Absolute(0.31),
                    include_dynamic_bodies: false,
                }),
                max_slope_climb_angle: CLIMB,
                min_slope_slide_angle: 47_f64.to_radians(),
                snap_to_ground: Some(Absolute(0.19)),
                normal_nudge_factor: 2e-6,
            },
            capsule: Capsule::new_y(HEIGHT * 0.5 - RADIUS, RADIUS),
            previous: pose,
            current: pose,
            desired: DVec3::ZERO,
            velocity: DVec3::ZERO,
            vertical: 0.,
        }
    }

    pub(super) fn step(&mut self, world: &PhysicsWorld, settled: bool) {
        // No input, supported and at rest on a sleeping level. An edit,
        // including removing the floor, invalidates settled before this tick.
        let idle = settled
            && self.desired == DVec3::ZERO
            && self.velocity == DVec3::ZERO
            && self.current.grounded
            && self.current.speed < IDLE_SPEED
            && (self.previous.feet.y - self.current.feet.y).abs() < 1e-5;
        self.previous = self.current;
        if idle {
            self.current.speed = 0.;
            return;
        }
        let acceleration = if self.desired == DVec3::ZERO {
            BRAKING
        } else {
            ACCELERATION
        };
        self.velocity = self
            .velocity
            .move_towards(self.desired, acceleration * STEP);
        // Ground snap maintains contact. A constant downward request would
        // turn every stationary ramp contact into a small lateral nudge.
        self.vertical = if self.previous.grounded {
            0.
        } else {
            (self.vertical + world.gravity.y * STEP).max(-55.)
        };
        // Keep the collision gap above the visual sole, not below it.
        let center = self.current.feet + (HEIGHT * 0.5 + GAP) * DVec3::Y;
        let translation = (self.velocity + self.vertical * DVec3::Y) * STEP;
        let movement = self.controller.move_shape(
            STEP,
            &world.query_pipeline_with_filter(QueryFilter::default().exclude_sensors()),
            &self.capsule,
            &Pose::from_translation(Vector::from_array(center.to_array())),
            Vector::from_array(translation.to_array()),
            |_| {},
        );
        let delta = DVec3::from_array(movement.translation.to_array());
        self.current.feet += delta;
        self.current.grounded = movement.grounded;
        if movement.grounded {
            self.vertical = 0.;
        }

        let horizontal = DVec3::new(delta.x, 0., delta.z);
        let distance = horizontal.length();
        self.current.distance += distance;
        self.current.speed = distance / STEP;
        if self.current.speed > IDLE_SPEED {
            let facing = self.previous.facing;
            let angle = facing.cross(horizontal).y.atan2(facing.dot(horizontal));
            let turn = angle.clamp(-TURN_RATE * STEP, TURN_RATE * STEP);
            self.current.facing = (DQuat::from_rotation_y(turn) * facing).normalize();
        } else {
            // Do not store momentum against a wall. A direction reversal
            // should start immediately even after holding forward for seconds.
            self.velocity = DVec3::ZERO;
        }
    }

    fn sample(&self, anchor: DVec3, alpha: f64) -> CharacterPose {
        let (a, b) = (self.previous, self.current);
        CharacterPose {
            feet: anchor + a.feet.lerp(b.feet, alpha),
            speed: a.speed + (b.speed - a.speed) * alpha,
            distance: a.distance + (b.distance - a.distance) * alpha,
            facing: a.facing.lerp(b.facing, alpha).normalize(),
            grounded: if alpha < 0.5 { a.grounded } else { b.grounded },
        }
    }
}

impl Physics {
    pub fn set_character(&mut self, feet: DVec3) {
        let local = self.authored_position(feet);
        self.player = Some(Character::new(local));
    }

    pub fn drive(&mut self, direction: DVec3) {
        if let Some(player) = &mut self.player {
            let flat = DVec3::new(direction.x, 0., direction.z);
            player.desired = flat.normalize_or_zero() * WALK;
        }
    }

    pub fn character(&self) -> Option<CharacterPose> {
        let alpha = (self.bank / STEP).clamp(0., 1.);
        Some(self.player.as_ref()?.sample(self.anchor, alpha))
    }

    /// Walkable support for a shoe, in world coordinates. Use the nearest
    /// solid hit so that a wall cannot expose a floor hidden inside it.
    pub fn floor_y(&self, at: DVec3) -> Option<f64> {
        const REACH: f64 = 0.26;
        if !at.is_finite() {
            return None;
        }
        let start = Vector::from_array((at - self.anchor).to_array()) + Vector::Y * REACH;
        let ray = Ray::new(start, -Vector::Y);
        let hit = if self.queries_dirty {
            self.world
                .colliders
                .iter_enabled()
                .filter(|(_, collider)| !collider.is_sensor())
                .filter_map(|(_, collider)| {
                    collider.shape().cast_ray_and_get_normal(
                        collider.position(),
                        &ray,
                        2. * REACH,
                        true,
                    )
                })
                .min_by(|a, b| a.time_of_impact.total_cmp(&b.time_of_impact))?
        } else {
            self.world
                .cast_ray_and_get_normal(
                    &ray,
                    2. * REACH,
                    true,
                    QueryFilter::default().exclude_sensors(),
                )?
                .1
        };
        (hit.time_of_impact > 0. && hit.normal.y >= CLIMB.cos())
            .then_some(self.anchor.y + (start.y - hit.time_of_impact))
    }

    /// Maximum safe center displacement of the follow camera in world meters.
    pub fn camera_distance(&self, start: DVec3, end: DVec3, radius: f64) -> f64 {
        let delta = end - start;
        let length = delta.length();
        if !length.is_finite() || length == 0. || !radius.is_finite() || radius < 0. {
            return 0.;
        }
        let origin = Pose::from_translation(Vector::from_array((start - self.anchor).to_array()));
        let direction = Vector::from_array((delta / length).to_array());
        let ball = Ball::new(radius);
        let options = ShapeCastOptions::with_max_time_of_impact(length);
        if self.queries_dirty {
            // Before the very first fixed tick (or just after an edit), the
            // broad phase still describes the previous collider set.
            return self
                .world
                .colliders
                .iter_enabled()
                .filter(|(_, collider)| !collider.is_sensor())
                .filter_map(|(_, collider)| {
                    cast_shapes(
                        &origin,
                        direction,
                        &ball,
                        collider.position(),
                        Vector::ZERO,
                        collider.shape(),
                        options,
                    )
                    .ok()
                    .flatten()
                    .map(|hit| hit.time_of_impact)
                })
                .fold(length, f64::min);
        }
        self.world
            .cast_shape(
                &origin,
                direction,
                &ball,
                options,
                QueryFilter::default().exclude_sensors(),
            )
            .map_or(length, |(_, hit)| hit.time_of_impact)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{physics::BodySpec, scene::Shape};
    use glam::Vec3;
    use hecs::{Entity, World};
    use rapier3d_f64::prelude::{ColliderBuilder, RigidBodyBuilder};

    const FAR: DVec3 = DVec3::new(60_000., 0., -80_000.);

    #[derive(Default)]
    struct Level {
        physics: Physics,
        objects: World,
        base: DVec3,
    }

    impl Level {
        fn actor(base: DVec3) -> Self {
            let mut level = Self {
                base,
                ..Self::default()
            };
            level.physics.set_character(base);
            level
        }

        fn fixed(&mut self, shape: Shape, position: DVec3, size: Vec3) -> Entity {
            let entity = self.objects.spawn(());
            self.physics.insert(
                entity,
                BodySpec::new(false, &shape, size).unwrap(),
                self.base + position,
                0.,
            );
            entity
        }

        fn ground(&mut self) -> Entity {
            self.fixed(Shape::Ground, DVec3::ZERO, Vec3::splat(20.))
        }

        fn walk(&mut self, hz: usize, ticks: usize, direction: DVec3) -> CharacterPose {
            self.physics.drive(direction);
            for _ in 0..ticks {
                self.physics
                    .advance(&mut self.objects, self.base, 1. / hz as f32);
            }
            let mut pose = self.physics.character().unwrap();
            pose.feet -= self.base;
            pose
        }
    }

    #[test]
    fn character_before_bodies_keeps_anchor_and_camera_collision_even_before_first_tick() {
        for base in [DVec3::ZERO, FAR] {
            let mut level = Level::actor(base);
            let far_wall = level.fixed(Shape::Box, DVec3::X * 400., Vec3::ONE);
            assert_eq!(level.physics.anchor, base);
            level.physics.remove(far_wall);
            assert!(!level.physics.is_empty());
            let floor = level.ground();
            let wall = level.fixed(Shape::Box, DVec3::new(0., 1.5, 2.), Vec3::new(6., 3., 0.2));
            let start = base + DVec3::Y * 1.25;
            let end = start + DVec3::Z * 4.;
            for _ in 0..2 {
                let d = level.physics.camera_distance(start, end, 0.15);
                assert!((d - 1.75).abs() < 1e-6, "{d}");
                assert_eq!(level.physics.camera_distance(start, start, 0.15), 0.);
                assert_eq!(
                    level
                        .physics
                        .camera_distance(start, start - DVec3::Z * 5., 0.15),
                    5.
                );
                level.walk(120, 2, DVec3::ZERO);
            }
            level.physics.remove(wall);
            assert_eq!(level.physics.camera_distance(start, end, 0.15), 4.);
            level.physics.remove(floor);
            assert!(!level.physics.is_empty());
            let falling = level.walk(120, 60, DVec3::ZERO);
            assert!(!falling.grounded && falling.feet.y < -1.);
            assert_eq!(falling.distance, 0.);
            level.physics.set_character(base);
            let reset = level.physics.character().unwrap();
            assert_eq!(reset.feet, base);
            assert_eq!(reset.facing, DVec3::NEG_Z);
        }
    }

    #[test]
    fn sole_probe_finds_nearest_walkable_top_and_rejects_wall_interior() {
        for base in [DVec3::ZERO, FAR + DVec3::Y * 200.] {
            let mut level = Level::actor(base);
            level.ground();
            level.fixed(
                Shape::Box,
                DVec3::new(1., 0.09, 0.),
                Vec3::new(0.5, 0.18, 2.),
            );
            level.fixed(Shape::Box, DVec3::new(-1., 1., 0.), Vec3::new(0.5, 2., 2.));
            for _ in 0..2 {
                let floor = |p| level.physics.floor_y(base + p);
                assert_eq!(floor(DVec3::ZERO), Some(base.y));
                assert!((floor(DVec3::X).unwrap() - base.y - 0.18).abs() < 1e-7);
                assert_eq!(floor(-DVec3::X), None);
                assert_eq!(floor(DVec3::Y * 0.27), None);
                assert_eq!(floor(DVec3::X * 12.), None);
                level.walk(120, 2, DVec3::ZERO);
            }
        }
    }

    #[test]
    fn flat_ground_never_interrupts_a_steady_stride() {
        for base in [DVec3::ZERO, FAR] {
            let mut level = Level::actor(base);
            level.fixed(Shape::Ground, DVec3::ZERO, Vec3::splat(40.));
            let direction = DVec3::new(0.6, 0., -0.8);
            level.walk(120, 30, direction);
            for i in 0..960 {
                let pose = level.walk(120, 1, direction);
                assert!(
                    pose.grounded && (pose.speed - WALK).abs() < 0.0001,
                    "tick {i}, {pose:?}"
                );
            }
        }
    }

    #[test]
    fn actual_distance_stops_at_wall_then_slides_and_brakes_at_all_rates() {
        let mut reference: Option<CharacterPose> = None;
        for base in [DVec3::ZERO, FAR] {
            for hz in [30, 60, 120] {
                let mut level = Level {
                    base,
                    ..Level::default()
                };
                level.ground();
                level.fixed(
                    Shape::Box,
                    DVec3::new(0., 1.5, -2.),
                    Vec3::new(12., 3., 0.2),
                );
                level.physics.set_character(base);
                let walking = level.walk(hz, hz / 2, DVec3::NEG_Z);
                assert!((walking.speed - WALK).abs() < 1e-4, "{walking:?}");
                let stopped = level.walk(hz, hz, DVec3::NEG_Z);
                assert!(stopped.grounded && stopped.speed < 0.001, "{stopped:?}");
                assert!((stopped.feet.z + 1.578).abs() < 0.001, "{stopped:?}");
                assert!((stopped.distance + stopped.feet.z).abs() < 0.001);
                let sliding = level.walk(hz, hz, DVec3::new(1., 3., -1.));
                assert!(sliding.grounded && sliding.feet.x > 0.9, "{sliding:?}");
                assert!(
                    (sliding.feet.z - stopped.feet.z).abs() < 0.001,
                    "{sliding:?}"
                );
                assert!(
                    (sliding.speed - WALK / 2_f64.sqrt()).abs() < 0.002,
                    "{sliding:?}"
                );
                assert!(sliding.facing.x > 0.99, "{sliding:?}");
                let rest = level.walk(hz, hz / 2, DVec3::ZERO);
                assert!(rest.grounded && rest.speed < 0.001 && rest.feet.x > sliding.feet.x);
                let control = reference.get_or_insert(rest);
                assert!(control.feet.abs_diff_eq(rest.feet, 1e-7));
                assert!((control.distance - rest.distance).abs() < 1e-7);
            }
        }
    }

    #[test]
    fn climbs_and_descends_an_eighteen_centimeter_step() {
        for base in [DVec3::ZERO, FAR] {
            for hz in [30, 60, 120] {
                let mut level = Level::actor(base);
                level.ground();
                level.fixed(
                    Shape::Box,
                    DVec3::new(1.8, 0.09, 0.),
                    Vec3::new(2.4, 0.18, 4.),
                );
                let top = level.walk(hz, hz, DVec3::X);
                assert!(
                    top.grounded && top.feet.x > 1.1 && (top.feet.y - 0.18).abs() < 0.002,
                    "{top:?}"
                );
                let bottom = level.walk(hz, hz * 2, DVec3::NEG_X);
                assert!(
                    bottom.grounded && bottom.feet.x < 0. && bottom.feet.y.abs() < 0.002,
                    "{bottom:?}"
                );
            }
        }
    }

    #[test]
    fn pine_pass_treads_and_sundial_share_the_same_route_at_all_rates() {
        // Fixed colliders along the center line in game/walk.ts.
        let mut reference = Vec::<DVec3>::new();
        let mut results = Vec::new();
        for base in [DVec3::ZERO, FAR] {
            for hz in [30, 60, 120] {
                let mut level = Level::actor(base);
                level.fixed(Shape::Ground, DVec3::ZERO, Vec3::splat(68.));
                for j in 0..4 {
                    let height = 0.14 * f64::from(j + 1);
                    level.fixed(
                        Shape::Box,
                        DVec3::new(0., height / 2., -1.9 - 0.7 * f64::from(j)),
                        Vec3::new(5.6, height as f32, 0.7),
                    );
                }
                level.fixed(
                    Shape::Box,
                    DVec3::new(0., 0.28, -8.175),
                    Vec3::new(5.6, 0.56, 7.65),
                );
                level.fixed(
                    Shape::Box,
                    DVec3::new(0., 0.98, -7.55),
                    Vec3::new(2.56, 0.84, 0.94),
                );
                level.fixed(
                    Shape::Box,
                    DVec3::new(0., 1.5, -7.55),
                    Vec3::new(2.68, 0.12, 1.06),
                );
                level.fixed(
                    Shape::Sphere,
                    DVec3::new(-0.68, 2.02, -7.55),
                    Vec3::splat(0.92),
                );
                for j in 0..4 {
                    let j = f64::from(j);
                    let height = 0.23 + 0.15 * j;
                    level.fixed(
                        Shape::Box,
                        DVec3::new(0.29 + 0.22 * j, 1.56 + 0.5 * height, -7.55),
                        Vec3::new(0.115, height as f32, 0.38),
                    );
                }

                let mut route = Vec::new();
                let mut previous = DVec3::ZERO;
                let mut stopped = None;
                let mut peak = [0_f64; 2];
                let mut low = [WALK; 2];
                let mut rise = [0_f64; 2];
                for i in 0..10 * hz {
                    let returning = i >= 5 * hz;
                    let direction = if returning { DVec3::Z } else { DVec3::NEG_Z };
                    let pose = level.walk(hz, 1, direction);
                    if i + 1 == 5 * hz {
                        stopped = Some(pose);
                    }
                    if (-4.5..-0.9).contains(&pose.feet.z) {
                        // Measure frame displacement independently of the animation clock.
                        let delta = pose.feet - previous;
                        let speed = delta.x.hypot(delta.z) * hz as f64;
                        let leg = usize::from(returning);
                        peak[leg] = peak[leg].max(speed);
                        low[leg] = low[leg].min(speed);
                        rise[leg] = rise[leg].max(delta.y.abs());
                    }
                    previous = pose.feet;
                    if (i + 1) % (hz / 30) == 0 {
                        route.push(pose.feet);
                    }
                }
                let stop = stopped.unwrap();
                let error = reference
                    .iter()
                    .zip(&route)
                    .map(|(a, b)| a.distance(*b))
                    .fold(0_f64, f64::max);
                eprintln!(
                    "base={base:?} hz={hz} stop={stop:?} wall={:.9} back={previous:?} low={low:?} peak={peak:?} rise={rise:?} common_error={error:.12}",
                    7.02 + stop.feet.z
                );
                results.push((stop, previous, peak, error));
                if reference.is_empty() {
                    reference = route;
                }
            }
        }
        for (stop, end, peak, error) in results {
            assert!(stop.grounded && stop.speed < 0.001);
            assert!((stop.feet.y - 0.56).abs() < 0.002);
            assert!((7.02 + stop.feet.z - RADIUS - GAP).abs() < 0.001);
            assert!(end.z > 0.9 && end.y.abs() < 0.002);
            assert!(
                peak.into_iter()
                    .all(|v| (WALK - 0.001..=WALK + 0.001).contains(&v))
            );
            assert!(error < 1e-7);
        }
    }

    #[test]
    fn grounded_on_a_twenty_degree_ramp_at_center_and_far_away() {
        let angle = 20_f64.to_radians();
        let clearance = (RADIUS + GAP) * (angle.cos().recip() - 1.);
        for base in [DVec3::ZERO, FAR] {
            for hz in [30, 60, 120] {
                let mut level = Level::actor(base);
                level.physics.set_character(base + DVec3::Y * clearance);
                level.physics.world.insert(
                    RigidBodyBuilder::fixed()
                        .translation(-Vector::Y * (0.1 / angle.cos()))
                        .rotation(Vector::Z * angle),
                    ColliderBuilder::cuboid(6., 0.1, 3.),
                );
                let top = level.walk(hz, hz, DVec3::X);
                assert!(
                    top.grounded && top.feet.x > 1. && top.feet.y > 0.3,
                    "{top:?}"
                );
                let height = top.feet.x * angle.tan() + clearance;
                assert!((top.feet.y - height).abs() < 0.002, "{top:?}");
                let surface = level.physics.floor_y(base + top.feet).unwrap();
                assert!((surface - base.y - top.feet.x * angle.tan()).abs() < 1e-7);
                let rest = level.walk(hz, hz / 2, DVec3::ZERO);
                let idle = level.walk(hz, hz / 2, DVec3::ZERO);
                assert!(
                    idle.grounded && idle.feet.distance(rest.feet) < 0.001,
                    "{idle:?} vs {rest:?}"
                );
            }
        }
    }
}
