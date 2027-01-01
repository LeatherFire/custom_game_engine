//! Cosmetic contacts below the drivability threshold. Two bounded tracks
//! per flank and two on top. All input comes from the solved manifolds.
use super::*;

struct Contact {
    other: ColliderHandle,
    hit: Hit,
    slip: DVec3,
    impulse: f64,
}

#[derive(Default)]
pub(super) struct Contacts([Option<Contact>; 6]);

#[derive(Default)]
pub(super) struct Wear([Option<Track>; 6]);

impl Wear {
    pub(super) fn idle(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

struct Track {
    other: ColliderHandle,
    origin: DVec3,
    gap: u8,
    load: f64,
    dent: f64,
    slide: DVec3,
    drawn: DVec3,
}

impl Contacts {
    pub(super) fn record(&mut self, other: ColliderHandle, hit: Hit, impulse: f64, slip: DVec3) {
        let slot = match zone(hit.direction) {
            ImpactZone::Left if hit.point.x < 0. => 0,
            ImpactZone::Right if hit.point.x > 0. => 1,
            ImpactZone::Top if hit.point.y > 0. => 2,
            _ => return,
        };
        let candidate = Some(Contact {
            other,
            hit,
            slip,
            impulse,
        });
        // The first two independent footprints per face are enough for
        // pressure and paint wear. The strongest gets the primary slot.
        if self.0[slot].as_ref().is_none_or(|c| impulse > c.impulse) {
            self.0[slot + 3] = self.0[slot].take();
            self.0[slot] = candidate;
        } else if self.0[slot + 3]
            .as_ref()
            .is_none_or(|c| impulse > c.impulse)
        {
            self.0[slot + 3] = candidate;
        }
    }

    pub(super) fn apply(self, world: &PhysicsWorld, rig: &mut Rig, hard: &[Hit]) {
        // Keep continuous tracks attached as pressure on two objects varies.
        let tracks = &mut rig.crash.wear.0;
        for index in 0..3 {
            if let Some(primary) = &self.0[index]
                && tracks[index + 3]
                    .as_ref()
                    .is_some_and(|t| t.other == primary.other)
                && tracks[index]
                    .as_ref()
                    .is_none_or(|t| t.other != primary.other)
            {
                tracks.swap(index, index + 3);
            }
        }
        for (slot, contact) in self.0.into_iter().enumerate() {
            let track = &mut rig.crash.wear.0[slot];
            let Some(c) = contact else {
                if let Some(t) = track {
                    t.gap += 1;
                    if t.gap > 10 {
                        *track = None;
                    }
                }
                continue;
            };
            let roof = slot % 3 == 2;
            let collider = &world.colliders[c.other];
            let other = collider.parent().map(|h| &world.bodies[h]);
            let mass = rig.spec.mass;
            let delta = c.hit.delta;
            let mut speed = delta;
            let mut pressure = delta / (STEP * 9.81);
            if let Some(rb) = other.filter(|b| b.is_dynamic() && b.mass() > 0.) {
                // D1 cubes and spheres use unit density. Give bulky props
                // visual weight only, without changing their Rapier mass.
                // Flat contact spreads a load more than a sphere does.
                let shape = collider.shape();
                let (volume, area) = if let Some(b) = shape.as_cuboid() {
                    let h = b.half_extents;
                    (8. * h.x * h.y * h.z, 4. * h.x * h.z)
                } else if let Some(b) = shape.as_ball() {
                    (4. / 3. * PI * b.radius.powi(3), b.radius * b.radius)
                } else {
                    (0., 1.)
                };
                let weight = rb.mass().max(650. * volume) / mass;
                let concentration = (0.65 + 0.35 * area).sqrt().clamp(0.8, 1.5);
                speed = (delta + c.impulse / rb.mass()) * weight.min(1.).sqrt() / concentration;
                let supported = (c.impulse / (rb.mass() * 9.81 * STEP)).min(1.);
                pressure = supported * weight.min(2.) / concentration;
            }

            // Preserve the initial footprint under normal solver jitter.
            // A new obstacle or a reversal starts a new scratch.
            let slip = if roof { DVec3::ZERO } else { c.slip.with_x(0.) };
            let speed_along = slip.length();
            if track.as_ref().is_some_and(|t| {
                t.other != c.other
                    || (t.slide.dot(slip) < 0. && speed_along > 0.6)
                    || (roof && t.origin.distance_squared(c.hit.point) > 0.55 * 0.55)
            }) {
                *track = None;
            }
            let t = track.get_or_insert_with(|| Track {
                other: c.other,
                origin: c.hit.point,
                gap: 0,
                load: 0.,
                dent: 0.,
                slide: DVec3::ZERO,
                drawn: DVec3::ZERO,
            });
            t.gap = 0;

            // A collision can dent immediately. A sustained pressure has
            // to overcome the panel's resistance over many solver ticks.
            // A resting load approaches a limit instead of accumulating
            // damage forever. Never count the same hard crash twice.
            let pushed = if roof {
                pressure - 0.10
            } else if speed_along >= 0.6 || other.is_some_and(|b| b.is_dynamic()) {
                (pressure - 0.27) * 0.5
            } else {
                // A car leaning against a static wall at rest can carry
                // a lateral support load indefinitely without denting.
                0.
            };
            let target = pushed.clamp(0., if roof { 1. } else { 0.48 });
            t.load += (target - t.load) * (STEP * 5.);
            let severity = ((speed - 0.45) * 0.17).max(t.load).clamp(0., 1.);
            let dent = if hard
                .iter()
                .any(|h| h.overlaps(c.hit.point, c.hit.direction, c.hit.span))
            {
                t.dent = 1.;
                None
            } else if severity >= t.dent + 0.04 {
                t.dent = severity;
                Some((c.hit, severity))
            } else {
                None
            };

            // Integrate sliding distance even on a long flat wall whose
            // contact centroid stays still in chassis space. A few cm of
            // travel separate writes to the persistent paint marks.
            let mut scratch = None;
            if speed_along >= 0.6 && pressure > 0.012 {
                let limit = DVec3::from_array(rig.spec.size) * 0.5;
                let end = (t.origin + t.slide + slip * STEP)
                    .clamp((-limit).min(t.origin), limit.max(t.origin))
                    .with_x(t.origin.x);
                t.slide = end - t.origin;
                if t.slide.distance_squared(t.drawn) >= 0.04 * 0.04 {
                    let strength = (0.16
                        + 0.025 * speed_along
                        + 0.25 * pressure.min(1.)
                        + 0.14 * t.slide.length())
                    .min(1.);
                    scratch = Some((t.origin, end, strength));
                    t.drawn = t.slide;
                }
            }
            if let Some((hit, severity)) = dent {
                rig.crash
                    .crush(rig.root, &rig.spec, &rig.panels, &hit, severity);
            }
            if let Some((a, b, severity)) = scratch {
                rig.crash.scrape(
                    rig.root,
                    &rig.spec,
                    &rig.panels,
                    a,
                    b,
                    c.hit.direction,
                    severity,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Body, Commands, Object, Vehicle};
    use crate::scene::Scene;

    fn scene(enabled: bool, obstacle: Object) -> (Scene, u32) {
        let spec = VehicleSpec {
            damage: enabled.then(Default::default),
            ..Default::default()
        };
        scene_with(spec, obstacle)
    }

    fn scene_with(spec: VehicleSpec, obstacle: Object) -> (Scene, u32) {
        let mut s = Scene::default();
        let mut c = Commands::default();
        let id = c.vehicle(Vehicle::new(spec).at([0., 0.6, 0.])).unwrap();
        c.spawn(Object::ground().body(Body::Fixed).size([60.; 3]));
        c.spawn(obstacle);
        s.apply_commands(&mut c).unwrap();
        (s, id.get())
    }

    #[test]
    fn compound_roof_preserves_the_actual_contact_height() {
        use crate::vehicle::{Breakaway, VehicleDamage, VehiclePanel};
        let mut cfg = VehicleDamage::default();
        let mut spec = VehicleSpec::default();
        for (name, x) in [("left", -0.9), ("right", 0.9)] {
            spec.panels.push(VehiclePanel::new(name, "assets/door.glb"));
            cfg.panels.push(Breakaway {
                id: name.into(),
                center: [x, 0.28, 0.],
                size: [0.25, 1.2, 2.2],
            });
        }
        spec.damage = Some(cfg);
        let ball = Object::sphere()
            .body(Body::Dynamic)
            .at([0., 5.5, -0.4])
            .size([1.25; 3]);
        let (mut s, id) = scene_with(spec, ball);
        for _ in 0..150 {
            s.advance_physics(STEP as f32);
            let rig = &s.physics.as_ref().unwrap().vehicles[&id];
            if let Some(t) = &rig.crash.wear.0[2]
                && t.dent > 0.
            {
                assert!(t.origin.y > 0.55, "roof {:?}", t.origin);
                assert!(t.dent > 0.6, "load {}", t.dent);
                return;
            }
        }
        panic!("No impact on upper collider");
    }

    #[test]
    fn glancing_contact_marks_only_the_touched_flank_and_reset_clears_it() {
        for (side, slot) in [(-1., 0), (1., 1)] {
            let wall = Object::cube()
                .body(Body::Fixed)
                .at([side * 1.14, 0.64, 0.])
                .size([0.4, 0.52, 8.]);
            let (mut s, id) = scene(true, wall);
            for _ in 0..30 {
                s.advance_physics(STEP as f32);
                // The sphere cast overlaps the vertical wall at rest.
                // The wheel centreline must still find the floor on the
                // first (dirty) sample and on subsequent broad-phase casts.
                let rig = &s.physics.as_ref().unwrap().vehicles[&id];
                assert!(
                    rig.state
                        .wheels
                        .iter()
                        .all(|w| w.contact && w.normal[1] > 0.99)
                );
            }
            let p = s.physics.as_mut().unwrap();
            let rig = &p.vehicles[&id];
            assert!(
                p.dents(id, rig.root).is_none(),
                "parked side {side}, marks {:?}, damage {:?}, state {:?}",
                p.dents(id, rig.root),
                rig.state.damage,
                rig.state.position
            );
            p.world.bodies[rig.handle].set_linvel(Vector::new(side * 1.85, 0., -12.), true);
            let mut length: f64 = 0.;
            let mut dent: f64 = 0.;
            for _ in 0..24 {
                s.advance_physics(STEP as f32);
                let rig = &s.physics.as_ref().unwrap().vehicles[&id];
                assert!(rig.crash.wear.0[1 - slot].is_none());
                if let Some(t) = &rig.crash.wear.0[slot] {
                    assert!(side * t.origin.x > 0.8);
                    length = length.max(t.drawn.length());
                    dent = dent.max(t.dent);
                }
            }
            assert!(
                length > 0.04 && dent > 0.,
                "side {side}, length {length}, dent {dent}"
            );
            let p = s.physics.as_mut().unwrap();
            let rig = &p.vehicles[&id];
            assert_eq!(rig.state.damage.as_ref().unwrap().hits, 0);
            assert!(p.dents(id, rig.root).is_some());
            p.reset_vehicle(id, None).unwrap();
            let rig = &p.vehicles[&id];
            assert!(p.dents(id, rig.root).is_none());
            assert!(rig.crash.wear.0.iter().all(Option::is_none));
        }
    }

    #[test]
    fn six_pairs_of_side_impacts_fill_the_body_and_reset_cleanly() {
        use crate::vehicle::MAX_BODY_MARKS;
        let (mut s, id) = scene(true, Object::cube().body(Body::Fixed).at([8., 1., 0.]));
        for _ in 0..30 {
            s.advance_physics(STEP as f32);
        }
        for i in 0..MAX_BODY_MARKS / 2 {
            let z = -1.5 + i as f64 * 0.6;
            let p = s.physics.as_mut().unwrap();
            let collider = p.world.bodies[p.vehicles[&id].handle].colliders()[0];
            let before = p.world.colliders[collider].shared_shape().clone();
            let projectiles = [-1., 1.].map(|side| {
                p.world
                    .insert(
                        RigidBodyBuilder::dynamic()
                            .translation(v(DVec3::new(side * 1.8, 0.82, z) - p.anchor))
                            .linvel(Vector::new(-side * 8., 0., 0.)),
                        ColliderBuilder::ball(0.24),
                    )
                    .0
            });
            for _ in 0..24 {
                s.advance_physics(STEP as f32);
            }
            let p = s.physics.as_mut().unwrap();
            for ball in projectiles {
                p.world.remove_body(ball);
            }
            let rig = &p.vehicles[&id];
            let (marks, ..) = p.dents(id, rig.root).unwrap();
            assert_eq!(
                marks.iter().filter(|m| m.w < 0.).count(),
                2 * (i + 1),
                "{marks:?}"
            );
            for side in [-1., 1.] {
                // Adjacent sectors can already be indented by the previous pair.
                // Probe the actual surface immediately before this impact.
                let m = marks
                    .iter()
                    .find(|m| m.w < 0. && side * m.x as f64 > 0. && (m.z - z as f32).abs() < 0.05)
                    .unwrap_or_else(|| panic!("side={side} z={z} marks={marks:?}"));
                let ray = Ray::new(
                    Vector::new(side * 2., m.y as f64, m.z as f64),
                    Vector::new(-side, 0., 0.),
                );
                let surface = 2. - before.cast_local_ray(&ray, 2., true).unwrap();
                if i == 0 {
                    assert!(surface > 0.85)
                }
                assert!(
                    (surface - side * m.x as f64).abs() < 0.015,
                    "surface={surface}, mark={m:?}"
                );
            }
            assert_eq!(rig.state.damage.as_ref().unwrap().hits, 0);
        }
        let p = s.physics.as_mut().unwrap();
        p.reset_vehicle(id, None).unwrap();
        assert!(p.dents(id, p.vehicles[&id].root).is_none());
    }

    #[test]
    fn fresh_side_dent_during_mechanical_cooldown() {
        let wall = Object::cube()
            .body(Body::Fixed)
            .at([1.14, 0.64, 0.])
            .size([0.4, 0.52, 8.]);
        let (mut s, id) = scene(true, wall);
        let p = s.physics.as_mut().unwrap();
        let rig = p.vehicles.get_mut(&id).unwrap();
        rig.crash.recent.remember(Hit {
            point: DVec3::X * 0.92,
            direction: DVec3::X,
            span: 4.,
            ..Default::default()
        });
        p.world.bodies[rig.handle].set_linvel(Vector::new(9., 0., 0.), true);
        for _ in 0..10 {
            s.advance_physics(STEP as f32);
        }
        let p = s.physics.as_ref().unwrap();
        let rig = &p.vehicles[&id];
        assert_eq!(rig.state.damage.as_ref().unwrap().hits, 0);
        let (marks, _, _) = p.dents(id, rig.root).expect("right door");
        assert!(marks[0].x > 0.8 && (-marks[0].w).fract() > 0.4);
    }

    #[test]
    fn angled_rail_scrapes_during_a_straight_pass() {
        let rail = Object::cube()
            .body(Body::Fixed)
            .at([1.125, 0.724, -8.])
            .size([0.23, 0.32, 10.])
            .yaw(5_f32.to_radians());
        let (mut s, id) = scene(true, rail);
        let p = s.physics.as_mut().unwrap();
        let handle = p.vehicles[&id].handle;
        p.world.bodies[handle].set_linvel(Vector::new(0., 0., -14.), true);
        let mut length: f64 = 0.;
        for _ in 0..180 {
            s.advance_physics(STEP as f32);
            let rig = &s.physics.as_ref().unwrap().vehicles[&id];
            if let Some(t) = &rig.crash.wear.0[1] {
                length = length.max(t.drawn.length());
            }
        }
        let p = s.physics.as_ref().unwrap();
        let rig = &p.vehicles[&id];
        assert!(length > 0.08, "rail travel {length}");
        assert!(p.dents(id, rig.root).is_some());
        assert_eq!(rig.state.damage.as_ref().unwrap().hits, 0);
    }

    #[test]
    fn rolling_striker_dents_a_stationary_car_at_the_contact() {
        let ball = Object::sphere()
            .body(Body::Dynamic)
            .at([-8.5, 6.5, -0.35])
            .size([1.5; 3]);
        let (mut s, id) = scene(true, ball);
        let p = s.physics.as_mut().unwrap();
        p.world.insert(
            RigidBodyBuilder::fixed().pose(body_pose(
                DVec3::new(-6.215, 2.48625, -0.35) - p.anchor,
                DQuat::from_rotation_z(-0.75_f64.atan()),
            )),
            ColliderBuilder::cuboid(4.34375, 0.15, 1.06).friction(0.6),
        );
        let mut peak: f64 = 0.;
        for _ in 0..360 {
            s.advance_physics(STEP as f32);
            let rig = &s.physics.as_ref().unwrap().vehicles[&id];
            if let Some(t) = &rig.crash.wear.0[0] {
                assert!(t.origin.x < -0.8 && (t.origin.z + 0.35).abs() < 0.2);
                peak = peak.max(t.dent);
            }
        }
        let p = s.physics.as_ref().unwrap();
        let rig = &p.vehicles[&id];
        assert!(peak > 0.3, "side impact {peak}");
        assert!(p.dents(id, rig.root).is_some());
        assert_eq!(rig.state.damage.as_ref().unwrap().hits, 0);
    }

    #[test]
    fn roof_pressure_grows_at_rest_and_a_drop_crushes_faster() {
        for (size, height, enabled) in [
            (1., 1.54, true),
            (1., 4.5, true),
            (0.1, 4.5, true),
            (1., 4.5, false),
        ] {
            let block = Object::cube()
                .body(Body::Dynamic)
                .at([0., height, 0.1])
                .size([size; 3]);
            let (mut s, id) = scene(enabled, block);
            let mut peak: f64 = 0.;
            let mut early = 0.;
            let mut last = None;
            for i in 0..180 {
                let p = s.physics.as_ref().unwrap();
                let collider = p.world.bodies[p.vehicles[&id].handle].colliders()[0];
                let before = p.world.colliders[collider].shared_shape().clone();
                s.advance_physics(STEP as f32);
                let rig = &s.physics.as_ref().unwrap().vehicles[&id];
                if let Some(t) = &rig.crash.wear.0[2] {
                    peak = peak.max(t.dent);
                    if last != Some(t.origin) {
                        // The block can bridge two roof cells. Its weighted
                        // contact centre may sit above the lower one. Sample
                        // the centre and the supporting edges of the footprint.
                        let edge = 0.495 * size as f64;
                        let mut range = (f64::INFINITY, f64::NEG_INFINITY);
                        for x in [-edge, t.origin.x, edge] {
                            for z in [0.1 - edge, t.origin.z, 0.1 + edge] {
                                let ray = Ray::new(Vector::new(x, 2., z), Vector::new(0., -1., 0.));
                                let height = 2. - before.cast_local_ray(&ray, 2., true).unwrap();
                                range = (range.0.min(height), range.1.max(height));
                            }
                        }
                        if last.is_none() {
                            assert!(t.origin.y > 0.39)
                        }
                        assert!(
                            (range.0 - 0.015..=range.1 + 0.015).contains(&t.origin.y),
                            "roof={range:?}, contact={:?}",
                            t.origin
                        );
                        last = Some(t.origin);
                    }
                }
                if i == 15 {
                    early = peak;
                }
            }
            let p = s.physics.as_ref().unwrap();
            let rig = &p.vehicles[&id];
            let marked = enabled && size > 0.5;
            assert_eq!(p.dents(id, rig.root).is_some(), marked);
            assert!(!rig.state.damage.as_ref().is_some_and(|d| d.hits > 0));
            if !marked {
                assert_eq!(peak, 0.);
            } else if height < 2. {
                assert!(
                    peak > early && (0.15..0.6).contains(&peak),
                    "{early} → {peak}"
                );
            } else {
                assert!(peak > 0.65, "drop {peak}");
            }
        }
    }
}
