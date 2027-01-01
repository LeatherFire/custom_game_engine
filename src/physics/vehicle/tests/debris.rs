//! Reuse real released panels and wheels, including their CCD and masks.
use super::*;

fn loose(world: &PhysicsWorld) -> Vec<RigidBodyHandle> {
    world
        .colliders
        .iter_enabled()
        .filter_map(|(_, c)| damage::scrap(c).then(|| c.parent().unwrap()))
        .collect()
}

fn at(
    world: &mut PhysicsWorld,
    h: RigidBodyHandle,
    position: DVec3,
    rotation: DQuat,
    velocity: DVec3,
) {
    let b = &mut world.bodies[h];
    b.reset_forces(true);
    b.reset_torques(true);
    b.set_position(body_pose(position, rotation), true);
    b.set_angvel(Vector::ZERO, true);
    b.set_linvel(v(velocity), true);
}

fn impulse(world: &mut PhysicsWorld, a: RigidBodyHandle, b: RigidBodyHandle) -> f64 {
    let a = world.bodies[a].colliders()[0];
    let b = world.bodies[b].colliders()[0];
    for _ in 0..36 {
        world.step_with_events(&damage::ReleaseContacts, &());
        if let Some(p) = world.contact_pair(a, b)
            && p.total_impulse_magnitude() > 0.
        {
            return p.total_impulse_magnitude();
        }
    }
    0.
}

#[test]
fn damage_debris_meets_owner_and_other_chassis_with_no_second_damage() {
    for owner in [true, false] {
        let (mut s, mut commands, id) = crash_into_wall(DVec3::NEG_Z, 15., 120, true);
        let car = if owner {
            id
        } else {
            let other = commands
                .vehicle(crate::game::Vehicle::new(VehicleSpec::default()))
                .unwrap();
            s.apply_commands(&mut commands).unwrap();
            other
        };
        let p = s.physics.as_mut().unwrap();
        let world = &mut p.world;
        let panel = loose(world)[0];
        assert!(world.bodies[panel].is_ccd_enabled());
        assert!(gv(world.bodies[panel].linvel()).length() < 25.);
        let h = p.vehicles[&car.get()].handle;
        at(
            world,
            h,
            DVec3::new(0., 0.6, 14.),
            DQuat::IDENTITY,
            DVec3::NEG_Z * if owner { 90. } else { 18. },
        );
        at(
            world,
            panel,
            DVec3::new(0., 0.7, 10.),
            DQuat::from_rotation_x(PI * 0.5),
            DVec3::ZERO,
        );
        let j = impulse(world, h, panel);
        assert!(j > 1., "owner {owner} impulse {j}");
        assert!(gv(world.bodies[panel].linvel()).z < -1.);
        let rig = p.vehicles.get_mut(&id.get()).unwrap();
        if owner {
            // Make this a genuine test of the exclusion. Without it the
            // returning panel alone would cross a legal damage threshold.
            rig.spec.damage.as_mut().unwrap().threshold_mps = 0.5;
            assert!(j > 0.5 * rig.spec.mass, "owner impulse {j}");
        }
        rig.impact(world, p.anchor);
        assert_eq!(rig.state.damage.as_ref().unwrap().hits, 1);
    }
}

#[test]
fn damage_debris_ccd_stops_thin_panel_at_a_barrier() {
    let (mut s, _, _) = crash_into_wall(DVec3::NEG_Z, 15., 120, true);
    let world = &mut s.physics.as_mut().unwrap().world;
    let panel = loose(world)[0];
    // 100 mm panel + 40 mm barrier vs 1 m of travel per step.
    world.insert(
        RigidBodyBuilder::fixed().translation(Vector::new(0., 1., 10.)),
        ColliderBuilder::cuboid(2., 1., 0.02),
    );
    at(
        world,
        panel,
        DVec3::new(0., 1., 11.5),
        DQuat::from_rotation_x(PI * 0.5),
        DVec3::NEG_Z * 120.,
    );
    for _ in 0..8 {
        world.step_with_events(&damage::ReleaseContacts, &());
        assert!(world.bodies[panel].translation().z > 10.);
    }
    assert!(world.bodies[panel].linvel().z > -1.);
}

#[test]
fn damage_debris_collides_with_debris() {
    let (mut s, _, _) = crash_into_wall(DVec3::NEG_Z, 32., 120, true);
    let world = &mut s.physics.as_mut().unwrap().world;
    let bodies = loose(world);
    assert_eq!(bodies.len(), 4);
    for (i, h) in bodies.iter().copied().enumerate() {
        let side = if i == 0 { -1. } else { 1. };
        at(
            world,
            h,
            DVec3::new(1.5 * side, 2., 10. + 4. * i.saturating_sub(1) as f64),
            DQuat::IDENTITY,
            DVec3::X * (-12. * side),
        );
    }
    assert!(impulse(world, bodies[0], bodies[1]) > 1.);
}

#[test]
fn damage_sleeping_flat_panel_is_swept_by_tyres_but_never_supports_suspension() {
    let (mut s, _, id) = crash_into_wall(DVec3::NEG_Z, 15., 120, true);
    let p = s.physics.as_mut().unwrap();
    let rig = &p.vehicles[&id.get()];
    let h = rig.handle;
    let mut wheel = rig.spec.wheels[0].clone();
    let world = &mut p.world;
    let panel = loose(world)[0];
    let center = DVec3::new(wheel.center[0], 0.05, 10.);
    at(world, panel, center, DQuat::IDENTITY, DVec3::ZERO);
    at(
        world,
        h,
        DVec3::new(0., 0.6, 10.88 - wheel.center[2]),
        DQuat::IDENTITY,
        DVec3::ZERO,
    );
    world.step_with_events(&damage::ReleaseContacts, &());
    for mode in [Contact::Ray, Contact::Sphere] {
        wheel.contact = mode;
        for dirty in [true, false] {
            let hub = DVec3::new(center.x, wheel.radius, center.z);
            let road = contact(world, h, &wheel, wheel.radius, DVec3::Y, hub, dirty).unwrap();
            assert!(
                road.point.y.abs() < 1e-5,
                "{mode:?} dirty {dirty} {:?}",
                road.point
            );
        }
    }
    world.bodies[panel].sleep();
    world.bodies[h].set_linvel(v(DVec3::NEG_Z * 16.), true);
    p.sweep_debris();
    let b = &p.world.bodies[panel];
    assert!(!b.is_sleeping());
    assert!(gv(b.linvel()).z < -12.);
    let before = b.linvel();
    p.sweep_debris();
    assert_eq!(p.world.bodies[panel].linvel(), before);
}

#[test]
fn damage_deep_cover_clears_the_owner_then_collides_again() {
    let (mut scene, _, id) = crash_with_cover(
        DVec3::NEG_Z,
        15.,
        120,
        true,
        6,
        crate::game::Breakaway {
            id: "hood".into(),
            center: [0., -0.09, -1.59],
            size: [2., 0.75, 1.3],
        },
    );
    let p = scene.physics.as_mut().unwrap();
    let h = p.vehicles[&id.get()].handle;
    let w = &mut p.world;
    let panel = loose(w)[0];
    // Inspect both orderings during actual separation. The same panel
    // must still be blocked by a second car, even in its first few ticks.
    use rapier3d_f64::prelude::{PairFilterContext, PhysicsHooks};
    let other = w
        .insert(
            RigidBodyBuilder::fixed().translation(Vector::new(20., 0., 0.)),
            ColliderBuilder::cuboid(1., 0.5, 2.).collision_groups(damage::chassis_groups()),
        )
        .0;
    let enabled = |a: RigidBodyHandle, b: RigidBodyHandle| {
        damage::ReleaseContacts
            .filter_contact_pair(&PairFilterContext {
                bodies: &w.bodies,
                colliders: &w.colliders,
                collider1: w.bodies[a].colliders()[0],
                collider2: w.bodies[b].colliders()[0],
                rigid_body1: Some(a),
                rigid_body2: Some(b),
            })
            .is_some()
    };
    assert!(!enabled(h, panel) && !enabled(panel, h));
    assert!(enabled(other, panel) && enabled(panel, other));
    for _ in 6..30 {
        scene.advance_physics(1. / 120.);
    }
    let w = &mut scene.physics.as_mut().unwrap().world;
    let car = w.bodies[h].translation();
    let height = w.bodies[panel].translation().y - car.y;
    assert!(height > 0.8, "cover relative height {height}");
    assert!(
        w.colliders[w.bodies[panel].colliders()[0]]
            .active_hooks()
            .is_empty()
    );
    at(
        w,
        h,
        DVec3::new(0., 0.6, 14.),
        DQuat::IDENTITY,
        DVec3::NEG_Z * 18.,
    );
    at(
        w,
        panel,
        DVec3::new(0., 0.7, 10.),
        DQuat::IDENTITY,
        DVec3::ZERO,
    );
    assert!(impulse(w, h, panel) > 1.);
}

#[test]
fn light_objects_hit_body_but_do_not_launch_from_springs() {
    let (mut s, _, id) = crash_into_wall(DVec3::NEG_Z, 15., 120, true);
    let p = s.physics.as_mut().unwrap();
    let rig = &p.vehicles[&id.get()];
    let mut wheel = rig.spec.wheels[0].clone();
    let world = &mut p.world;
    for (mass, z, expected) in [(0.46, 12., 0.), (100., 15., 0.10)] {
        let (prop, _) = world.insert(
            RigidBodyBuilder::dynamic().translation(Vector::new(0., 0.05, z)),
            ColliderBuilder::cuboid(0.42, 0.05, 0.42).mass(mass),
        );
        world.step_with_events(&damage::ReleaseContacts, &());
        assert!(world.bodies[prop].is_dynamic());
        for mode in [Contact::Ray, Contact::Sphere] {
            wheel.contact = mode;
            for dirty in [false, true] {
                let hub = DVec3::new(0., wheel.radius, z);
                let road = contact(
                    world,
                    rig.handle,
                    &wheel,
                    wheel.radius,
                    DVec3::Y,
                    hub,
                    dirty,
                )
                .unwrap();
                assert!(
                    (road.point.y - expected).abs() < 0.002,
                    "{mode:?} {dirty} {:?}",
                    road.point
                );
            }
        }
    }
}
