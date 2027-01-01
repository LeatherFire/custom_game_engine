//! Isolate post-impact handling from the collision impulse itself. Start
//! mirrored runs at rest with the same single corner strike in chassis space.
use super::*;

fn strike(p: &mut Physics, point: DVec3, direction: DVec3, strength: f64) {
    let rig = p.vehicles.get_mut(&1).unwrap();
    let mut hit = damage::Hit {
        delta: 0.,
        point,
        direction,
    };
    let cfg = rig.spec.damage.as_ref().unwrap();
    hit.delta = cfg.threshold_mps + (cfg.destroy_mps - cfg.threshold_mps) * strength;
    rig.crash
        .tyres
        .strike(&rig.spec, &mut rig.state.wheels, &[], &hit, strength);
}

fn start(mode: Contact) -> Physics {
    let mut spec = VehicleSpec {
        damage: Some(Default::default()),
        ..Default::default()
    };
    for w in &mut spec.wheels {
        w.contact = mode;
    }
    setup(spec, 0.6, DVec3::ZERO)
}

#[test]
fn one_corner_pulls_under_power_and_reset_restores_handling() {
    for mode in [Contact::Ray, Contact::Sphere] {
        let clean = simulate(&mut start(mode), 360, gas(0.8));
        let mut tracks = Vec::new();
        for (i, side) in [(0, -1.), (1, 1.)] {
            let mut p = start(mode);
            strike(
                &mut p,
                DVec3::new(side * 0.84, -0.25, -2.16),
                DVec3::NEG_Z,
                0.52,
            );
            let first = simulate(&mut p, 12, gas(0.8));
            assert!((first.wheels[i].pressure - 0.7).abs() < 1e-8);
            let run = simulate(&mut p, 348, gas(0.8));
            let w = &run.wheels[i];
            assert_eq!(w.pressure, 0.);
            assert!(w.rim_damage > 0.6 && w.grip < 0.45 && w.toe_offset * side > 0.06);
            assert_eq!(w.steer, w.toe_offset);
            for (j, w) in run.wheels.iter().enumerate() {
                if j != i {
                    assert_eq!((w.pressure, w.rim_damage, w.toe_offset), (1., 0., 0.));
                }
            }
            println!(
                "{mode:?} side {side} lateral {:.3} m, speed {:.3} vs {:.3} m/s, toe {:.3} deg",
                run.position[0],
                run.speed,
                clean.speed,
                w.toe_offset.to_degrees()
            );
            assert!(run.position[0] * side > 0.3 && run.speed > 2. && run.speed < clean.speed);
            tracks.push(run.position[0]);
            p.reset_vehicle(1, None).unwrap();
            let repaired = simulate(&mut p, 360, gas(0.8));
            assert!(repaired.position[0].abs() < 0.1);
            assert!((repaired.speed - clean.speed).abs() < 0.1);
            for w in &repaired.wheels {
                assert_eq!((w.pressure, w.rim_damage, w.toe_offset), (1., 0., 0.));
            }
        }
        assert!((tracks[0] + tracks[1]).abs() < 0.05);
    }
}

#[test]
fn local_stress_accumulates_and_stays_with_the_correct_axle() {
    let mut p = start(Contact::Ray);
    let point = DVec3::new(0.89, -0.25, 1.32);
    strike(&mut p, point, DVec3::Y, 1.);
    assert!(
        simulate(&mut p, 50, stop())
            .wheels
            .iter()
            .all(|s| s.pressure == 1.)
    );
    strike(&mut p, point, DVec3::X, 0.15);
    let first = simulate(&mut p, 50, stop());
    assert!((0.5..1.).contains(&first.wheels[3].pressure));
    strike(&mut p, point, DVec3::X, 0.22);
    let second = simulate(&mut p, 50, stop());
    assert_eq!(second.wheels[3].pressure, 0.);
    assert!(second.wheels[3].toe_offset < 0. && second.wheels[3].rim_damage > 0.);
    assert!(
        second.wheels[..3]
            .iter()
            .all(|w| w.pressure == 1. && w.rim_damage == 0. && w.toe_offset == 0.)
    );
    assert!(second.speed.abs() < 0.1);
}

#[test]
fn actual_impact_leaks_consistently_and_does_not_invent_airborne_forces() {
    for hz in [30, 60, 120] {
        let (mut scene, _, id) = crash_into_wall(DVec3::NEG_Z, 15., hz, true);
        for _ in 0..hz {
            scene.advance_physics(1. / hz as f32);
        }
        let t = scene.vehicle(id.get()).unwrap();
        assert!(
            t.wheels[..2]
                .iter()
                .all(|w| w.pressure == 0. && w.rim_damage > 0. && w.toe_offset.abs() > 0.01)
        );
        assert!(t.wheels[2..].iter().all(|w| w.pressure == 1.));
    }
    let mut p = start(Contact::Sphere);
    p.reset_vehicle(1, Some((DVec3::Y * 30., DQuat::IDENTITY)))
        .unwrap();
    strike(&mut p, DVec3::new(-0.84, -0.25, -2.16), DVec3::NEG_Z, 0.52);
    let airborne = simulate(&mut p, 60, gas(1.));
    assert_eq!(airborne.wheels[0].pressure, 0.);
    for s in airborne.wheels {
        assert!(!s.contact && s.load == 0. && s.longitudinal == 0. && s.lateral == 0.);
    }
}

#[test]
fn flat_patch_tracks_the_presented_mesh_while_the_rim_stays_local() {
    let (mut scene, _, id) = crash_into_wall(DVec3::NEG_Z, 15., 120, true);
    for _ in 0..120 {
        scene.advance_physics(1. / 120.);
    }
    let p = scene.physics.as_mut().unwrap();
    let wheel = p.vehicles[&id.get()].parts[0].wheel;
    // Rotate only the presentation, leaving the simulation sample unchanged.
    let mut last_rim = None;
    for angle in [0., 0.43, 1.57, -2.3] {
        scene.world.get::<&mut Object>(wheel).unwrap().transform = Mat4::from_rotation_x(angle);
        assert_eq!(p.prepare_dents(&scene.world), (true, true));
        let ([patch, rim, rest @ ..], ..) = p.dents(id.get(), wheel).unwrap();
        assert!(rest.iter().all(|v| *v == glam::Vec4::ZERO));
        assert_eq!(patch.w, -1.);
        let local = Vec3::new(0., patch.x, patch.y);
        let down = Mat4::from_rotation_x(angle).transform_vector3(local);
        assert!(down.abs_diff_eq(Vec3::NEG_Y * patch.z * 0.205, 1e-5));
        if let Some(prior) = last_rim.replace(rim) {
            assert_eq!(prior, rim);
        }
    }
}

#[test]
fn wheel_opt_out_keeps_the_body_damage_path() {
    let (mut scene, _, id) = crash_with_cover(
        DVec3::NEG_Z,
        32.,
        120,
        true,
        0,
        crate::game::Breakaway {
            id: "hood".into(),
            center: [0., 0.32, -1.59],
            size: [1.5, 0.1, 1.28],
        },
    );
    let p = scene.physics.as_mut().unwrap();
    let rig = p.vehicles.get_mut(&id.get()).unwrap();
    rig.spec.damage.as_mut().unwrap().wheels = false;
    for _ in 0..120 {
        scene.advance_physics(1. / 120.);
    }
    let t = scene.vehicle(id.get()).unwrap();
    let d = t.damage.as_ref().unwrap();
    assert!(d.exploded && d.disabled && d.detached_panels == ["hood"]);
    assert!(d.detached_wheels.is_empty());
    assert!(
        t.wheels
            .iter()
            .all(|w| w.pressure == 1. && w.rim_damage == 0. && w.toe_offset == 0.)
    );
}

#[test]
fn a_light_second_contact_cannot_strip_the_next_wheel() {
    let (mut scene, _, id) = crash_into_wall(DVec3::NEG_Z, 14.3, 120, true);
    let p = scene.physics.as_mut().unwrap();
    let rig = &p.vehicles[&id.get()];
    let initial = rig.state.damage.as_ref().unwrap();
    assert_eq!(initial.detached_panels, ["hood"]);
    assert!(initial.detached_wheels.is_empty());
    // Repeat the small follow-up bump observed against the WebGPU barrier.
    p.world.bodies[rig.handle].set_linvel(v(DVec3::NEG_Z * 4.35), true);
    for _ in 0..120 {
        scene.advance_physics(1. / 120.);
    }
    let t = scene.vehicle(id.get()).unwrap();
    let d = t.damage.as_ref().unwrap();
    assert_eq!(d.hits, 2, "{d:?}");
    assert!(d.amount > 0.4 && d.detached_wheels.is_empty(), "{d:?}");
    assert!(t.wheels[..2].iter().all(|w| w.contact && w.pressure == 0.));
}
