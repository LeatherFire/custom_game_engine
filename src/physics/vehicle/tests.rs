use super::*;
use crate::vehicle::Differential;

mod debris;
mod tyres;

fn setup(spec: VehicleSpec, grip: f32, origin: DVec3) -> Physics {
    let mut p = Physics::default();
    let mut world = World::new();
    let mut floor = BodySpec::new(false, &Shape::Ground, Vec3::new(2400., 1., 2400.)).unwrap();
    floor.grip = grip;
    p.insert(world.spawn(()), floor, origin, 0.);
    let spawn = origin + DVec3::Y * (spec.wheels[0].radius - spec.wheels[0].center[1]);
    p.insert_vehicle(
        1,
        world.spawn(()),
        VehicleParts::default(),
        spec,
        (spawn, DQuat::IDENTITY),
    );
    p
}
fn simulate(p: &mut Physics, frames: usize, input: Drive) -> Telemetry {
    p.drive_vehicle(1, input).unwrap();
    for _ in 0..frames {
        let rig = p.vehicles.get_mut(&1).unwrap();
        rig.apply(&mut p.world, p.anchor, p.queries_dirty);
        p.queries_dirty = false;
        p.world.step();
        rig.finish(&p.world, p.anchor);
    }
    p.vehicle(1).unwrap().clone()
}
fn gas(v: f64) -> Drive {
    Drive {
        throttle: v,
        ..Default::default()
    }
}
fn stop() -> Drive {
    Drive {
        brake: 1.,
        ..Default::default()
    }
}
#[test]
fn contact_accelerate_brake_shift_and_reverse() {
    for mode in [Contact::Sphere, Contact::Ray] {
        let mut spec = VehicleSpec::default();
        for w in &mut spec.wheels {
            w.contact = mode;
        }
        let mut p = setup(spec, 1., DVec3::ZERO);
        let first = simulate(&mut p, 1, Drive::default());
        assert!(first.wheels.iter().all(|w| w.contact));
        let rest = simulate(&mut p, 239, Drive::default());
        println!(
            "rest {:?} {} {:?}",
            rest.position, rest.speed, rest.wheels[0]
        );
        assert!(
            rest.wheels
                .iter()
                .all(|w| w.contact && w.load > 3000. && w.compression.abs() < 0.002)
        );
        let mut run = rest;
        for i in 1..=10 {
            run = simulate(&mut p, 120, gas(1.));
            println!(
                "{mode:?} {i} s  {:.2} km/h  g{} {:.0} rpm  y={:.3} slip={:.3}  F={:.1}",
                run.speed * 3.6,
                run.gear,
                run.rpm,
                run.position[1],
                run.wheels[2].slip,
                run.wheels[2].longitudinal
            );
        }
        assert!(run.gear >= 3 && run.speed > 31. && run.position[0].abs() < 0.02);
        let after = simulate(&mut p, 960, stop());
        println!(
            "braking {} {}m",
            after.speed,
            after.position[2] - run.position[2]
        );
        assert!(after.speed.abs() < 0.1 && after.position[2] < run.position[2] - 10.);
        let back = simulate(&mut p, 360, gas(-1.));
        assert_eq!(back.gear, -1);
        assert!(back.speed < -5.);
        p.reset_vehicle(1, None).unwrap();
        let s = p.vehicle(1).unwrap();
        assert_eq!(s.speed, 0.);
        assert_eq!(s.gear, 1);
        assert_eq!(s.position, [0., 0.6, 0.]);
        assert!(s.wheels.iter().all(|w| !w.contact && w.angular_speed == 0.));
    }
}
#[test]
fn ackermann_grip_handbrake_and_airborne() {
    let mut p = setup(VehicleSpec::default(), 1., DVec3::ZERO);
    let mut ice = setup(VehicleSpec::default(), 0.25, DVec3::ZERO);
    let dry = simulate(&mut p, 470, gas(1.));
    let wet = simulate(&mut ice, 470, gas(1.));
    println!("dry={} wet={}", dry.speed, wet.speed);
    assert!(dry.speed > wet.speed * 1.6);
    let turn = simulate(
        &mut p,
        120,
        Drive {
            steer: 0.48,
            ..Default::default()
        },
    );
    println!(
        "turn {:?} {:?} {} {}",
        turn.position, turn.forward, turn.wheels[0].steer, turn.wheels[1].steer
    );
    assert!(turn.wheels[1].steer > turn.wheels[0].steer && turn.position[0] > 1.);
    let slide = simulate(
        &mut p,
        60,
        Drive {
            handbrake: 1.,
            ..Default::default()
        },
    );
    assert!(slide.wheels[2].angular_speed.abs() < 1. && slide.wheels[0].angular_speed.abs() > 3.);
    p.reset_vehicle(1, Some((DVec3::Y * 10., DQuat::IDENTITY)))
        .unwrap();
    let air = simulate(&mut p, 60, gas(1.));
    assert!(
        air.speed.abs() < 1e-4
            && air.position[1] < 9.
            && air
                .wheels
                .iter()
                .all(|w| !w.contact && w.load == 0. && w.angular_speed > 1.)
    );
    assert_eq!(air.gear, 1);
    let fast = simulate(&mut p, 90, gas(1.));
    assert_eq!(fast.gear, 1);
    let landed = simulate(&mut p, 600, stop());
    assert!(landed.wheels.iter().all(|w| w.contact));
}
#[test]
fn extra_axle_manual_clutch_and_far_origin() {
    let mut spec = VehicleSpec::default();
    spec.wheels
        .extend([Wheel::at(-0.8, -0.25, 0., 2), Wheel::at(0.8, -0.25, 0., 2)]);
    spec.transmission.differential = Differential::Locked;
    spec.transmission.automatic = false;
    spec.validate().unwrap();
    let far = DVec3::new(60000., 0., -80000.);
    let mut p = setup(spec.clone(), 1., DVec3::ZERO);
    let mut q = setup(spec, 1., far);
    for command in [
        Drive {
            clutch: 1.,
            ..gas(1.)
        },
        Drive {
            gear: Some(2),
            ..gas(1.)
        },
    ] {
        let a = simulate(&mut p, 300, command);
        let b = simulate(&mut q, 300, command);
        assert!(DVec3::from_array(a.position).distance(DVec3::from_array(b.position) - far) < 1e-8);
        assert_eq!(a.speed, b.speed);
        if command.clutch > 0. {
            assert!(a.speed.abs() < 0.1 && a.rpm > 4000.)
        } else {
            assert!(a.speed > 5. && a.gear == 2 && a.wheels.len() == 6);
        }
    }
}

#[test]
fn locked_differential_conserves_angular_momentum_with_unequal_wheels() {
    let mut spec = VehicleSpec::default();
    spec.transmission.differential = Differential::Locked;
    for w in &mut spec.wheels {
        w.driven = true;
    }
    spec.wheels[0].mass *= 2.;
    spec.wheels[3].driven = false;
    let mut wheels = [WheelState::default(); 4];
    for (w, omega) in wheels.iter_mut().zip([60., -35., 15., 90.]) {
        w.angular_speed = omega;
    }
    let momentum = |wheels: &[WheelState]| {
        spec.wheels
            .iter()
            .zip(wheels)
            .map(|(w, x)| 0.5 * w.mass * w.radius * w.radius * x.angular_speed)
            .sum::<f64>()
    };
    let before = momentum(&wheels);
    Powertrain::new(&spec).couple(&spec, &mut wheels);
    assert!((momentum(&wheels) - before).abs() < 1e-10);
    assert!(
        wheels[..3]
            .iter()
            .all(|w| w.angular_speed == wheels[0].angular_speed)
    );
    assert_eq!(wheels[3].angular_speed, 90.);
    assert!(wheels.iter().map(|w| w.drive_torque).sum::<f64>().abs() < 1e-10);
}

#[test]
fn locked_wheels_do_not_request_a_lower_ratio_at_high_speed() {
    let mut spec = VehicleSpec::default();
    spec.transmission.shift_time = 0.;
    let mut motor = Powertrain::new(&spec);
    let wheels = [WheelState {
        contact: true,
        load: 3000.,
        ..WheelState::default()
    }; 4];
    motor.step(
        &spec,
        Drive {
            gear: Some(3),
            ..stop()
        },
        25.,
        &wheels,
    );
    for _ in 0..90 {
        motor.step(&spec, stop(), 25., &wheels);
    }
    assert_eq!(motor.gear(), 3);
    for _ in 0..90 {
        motor.step(&spec, stop(), 2., &wheels);
    }
    assert_eq!(motor.gear(), 1);
}

#[test]
fn linkage_keeps_both_ends_seated_and_rigid_parts_unscaled() {
    let p = DVec3::new(100_000., 10., -18.);
    let q = DQuat::from_rotation_z(0.75) * DQuat::from_rotation_y(-0.33);
    let mut link = WheelLink {
        model: "assets/rod.glb".into(),
        chassis: [-0.29, 0.1, 0.],
        hub: [0.04, -0.1, 0.1],
        mount: LinkMount::Span,
        length: 0.6,
        steer: true,
        roll_deg: 27.,
    };
    for travel in [-0.264, 0., 0.189] {
        let hub = p + q * DVec3::new(-0.96, -0.34 + travel, 0.);
        for turn in [-0.7, 0., 0.7] {
            let yaw = q * DQuat::from_rotation_y(turn);
            for steer in [true, false] {
                link.steer = steer;
                let a = p + q * DVec3::from_array(link.chassis);
                let b = hub + if steer { yaw } else { q } * DVec3::from_array(link.hub);
                for mode in [LinkMount::Span, LinkMount::Hub, LinkMount::Chassis] {
                    link.mount = mode;
                    let (origin, rot, scale) = link_pose(&link, p, q, hub, yaw);
                    let (start, end) = if mode == LinkMount::Hub {
                        (b, a)
                    } else {
                        (a, b)
                    };
                    assert!(origin.distance(start) < 1e-8);
                    let dir = rot * DVec3::Y;
                    assert!(dir.distance((end - start).normalize()) < 1e-8);
                    if mode == LinkMount::Span {
                        assert!(
                            (origin + dir * f64::from(scale.y) * link.length).distance(end) < 1e-7
                        );
                    } else {
                        assert_eq!(scale, Vec3::ONE);
                    }
                }
            }
        }
    }
}

#[test]
fn suspension_models_are_checked_and_reserve_only_their_own_slots() {
    let mut s = VehicleSpec::default();
    let link: WheelLink =
        serde_json::from_str(r#"{"model":"assets/arm.glb","chassis":[0,0,0],"hub":[0,0,0]}"#)
            .unwrap();
    s.wheels[0].links = vec![link.clone(); crate::vehicle::MAX_LINKS];
    assert_eq!(s.parts(), 8 + crate::vehicle::MAX_LINKS as u32);
    s.validate().unwrap();
    assert_eq!(s.assets().next(), Some("assets/arm.glb"));
    s.wheels[0].links.push(link);
    assert!(s.validate().is_err());
    s.wheels[0].links.truncate(1);
    s.wheels[0].links[0].chassis = s.wheels[0].center;
    assert!(s.validate().is_err());
    s.wheels[0].links[0].chassis = [0.; 3];
    s.wheels[0].links[0].model = "assets/../arm.glb".into();
    assert!(s.validate().is_err());
}

#[test]
fn suspension_releases_over_a_gap_and_reconnects_without_false_grip() {
    for mode in [Contact::Sphere, Contact::Ray] {
        let mut spec = VehicleSpec::default();
        for wheel in &mut spec.wheels {
            wheel.contact = mode;
        }
        let mut p = setup(spec.clone(), 1., DVec3::ZERO);
        let rest = simulate(&mut p, 120, stop());
        // Abrupt drop smaller than the query range. A cast still finds the
        // ground, but the wheel cannot cover the gap in a single step.
        let lifted = DVec3::from_array(rest.position) + DVec3::Y * 0.085;
        p.reset_vehicle(1, Some((lifted, DQuat::IDENTITY))).unwrap();
        let first = simulate(&mut p, 1, gas(0.25));
        for w in &first.wheels {
            assert!(w.compression < 0. && w.compression > -0.01);
            assert!(!w.contact && w.load == 0. && w.grip == 0.);
            assert_eq!((w.longitudinal, w.lateral), (0., 0.));
        }
        let mut prev = first.clone();
        let mut count = 0;
        for _ in 0..90 {
            let state = simulate(&mut p, 1, stop());
            for (w, last) in state.wheels.iter().zip(&prev.wheels) {
                assert!(w.compression - last.compression > -0.012);
                assert_eq!(w.contact, w.load > 0.);
                if w.contact {
                    let gap = DVec3::from_array(w.center).y - DVec3::from_array(w.point).y;
                    assert!((gap - spec.wheels[0].radius).abs() < 0.00001);
                }
                if w.contact && !last.contact {
                    count += 1;
                }
            }
            prev = state;
        }
        assert_eq!(count, 4);
        assert!(
            prev.wheels
                .iter()
                .all(|w| w.contact && w.compression.abs() < 0.0025)
        );
        prev = simulate(&mut p, 150, stop());
        assert!(
            prev.wheels
                .iter()
                .all(|w| w.contact && w.compression.abs() < 0.0001)
        );
        // Reset restores both the vertical velocity and the spring position.
        p.reset_vehicle(1, Some((lifted, DQuat::IDENTITY))).unwrap();
        let again = simulate(&mut p, 1, gas(0.25));
        assert_eq!(again.wheels, first.wheels);
    }
}

fn equipped() -> VehicleSpec {
    serde_json::from_str(r#"{
        "chassis":"assets/body.glb",
        "audio":{"idle":"assets/i.wav","throttle":"assets/t.wav","skid":"assets/s.wav","impact":"assets/h.wav","throttleRpm":2700,"volume":0.9},
        "lamps":{"brake":{"materials":["tail","rear"],"on":21,"off":0.5},"reverse":{"materials":["white"]}}
    }"#).unwrap()
}

#[test]
fn vehicle_effects_validate_untrusted_paths_levels_and_roles() {
    let spec = equipped();
    spec.validate().unwrap();
    assert_eq!(
        spec.assets().collect::<Vec<_>>(),
        [
            "assets/body.glb",
            "assets/i.wav",
            "assets/t.wav",
            "assets/s.wav",
            "assets/h.wav"
        ]
    );
    let empty = serde_json::to_value(VehicleSpec::default()).unwrap();
    assert!(empty.get("lamps").is_none() && empty.get("audio").is_none());
    for invalid in [
        r#"{"audio":{"impact":"assets/../out.wav"}}"#,
        r#"{"audio":{"idle":"assets/no.glb"}}"#,
        r#"{"audio":{"skid":"assets/hi%20.wav"}}"#,
        r#"{"audio":{"volume":1.1}}"#,
        r#"{"audio":{"throttleRpm":0}}"#,
        r#"{"lamps":{"brake":{"materials":["red"]}}}"#,
        r#"{"chassis":"assets/x.glb","lamps":{"brake":{"materials":[]}}}"#,
        r#"{"chassis":"assets/x.glb","lamps":{"brake":{"materials":["  "]}}}"#,
        r#"{"chassis":"assets/x.glb","lamps":{"brake":{"materials":["red"],"on":999}}}"#,
        r#"{"chassis":"assets/x.glb","lamps":{"brake":{"materials":["x"]},"reverse":{"materials":["x"]}}}"#,
    ] {
        assert!(
            serde_json::from_str::<VehicleSpec>(invalid)
                .unwrap()
                .validate()
                .is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn vehicle_lamps_follow_braking_before_reverse_and_only_engaged_gears() {
    let mut p = setup(equipped(), 1., DVec3::ZERO);
    assert_eq!(p.lamp_factor(1, "tail"), Some(0.5));
    assert_eq!(p.lamp_factor(1, "Tail"), None);
    assert_eq!(p.lamp_factor(2, "tail"), None);
    simulate(
        &mut p,
        30,
        Drive {
            handbrake: 1.,
            ..Default::default()
        },
    );
    assert!(!p.lamps_changed());
    simulate(&mut p, 1, stop());
    assert!(p.lamps_changed() && !p.lamps_changed());
    assert_eq!(p.lamp_factor(1, "rear"), Some(21.));
    assert!(simulate(&mut p, 240, gas(1.)).speed > 4.);
    assert_eq!(p.lamp_factor(1, "tail"), Some(0.5));
    let blocked = simulate(&mut p, 1, gas(-1.));
    assert!(blocked.speed > 0.55 && blocked.gear > 0);
    assert_eq!(p.lamp_factor(1, "tail"), Some(21.));
    assert_eq!(p.lamp_factor(1, "white"), Some(0.));
    let mut gap = false;
    for _ in 0..480 {
        let t = simulate(&mut p, 1, gas(-1.));
        if t.shifting && t.gear > 0 && t.speed.abs() < 0.55 {
            gap = true;
            assert_eq!(p.lamp_factor(1, "white"), Some(0.));
        }
        if t.gear < 0 {
            break;
        }
    }
    assert!(gap);
    assert_eq!(p.lamp_factor(1, "white"), Some(12.));
    assert_eq!(p.lamp_factor(1, "rear"), Some(0.5));
    simulate(&mut p, 1, stop());
    assert_eq!(p.lamp_factor(1, "tail"), Some(21.));
    assert_eq!(p.lamp_factor(1, "white"), Some(12.));
    assert!(p.lamps_changed());
    p.reset_vehicle(1, None).unwrap();
    assert!(p.lamps_changed() && !p.lamps_changed());
    assert_eq!(p.lamp_factor(1, "white"), Some(0.));
}

#[test]
fn vehicle_audio_pitches_from_rpm_cuts_in_air_and_hits_once() {
    use crate::vehicle::VoiceKind::*;
    let mut p = setup(equipped(), 1., DVec3::ZERO);
    let sound = |p: &Physics, k| p.vehicle_sound(1, k).unwrap();
    simulate(&mut p, 120, gas(0.));
    assert!(p.take_impacts().next().is_none());
    assert!((sound(&p, Idle).0 - 1.).abs() < 0.001 && sound(&p, Idle).1 > 0.45);
    assert_eq!(sound(&p, Throttle).1, 0.);
    assert_eq!(sound(&p, Skid).1, 0.);
    assert_eq!(p.vehicle_sound(1, Impact), None);
    let t = simulate(&mut p, 180, gas(1.));
    let drive = sound(&p, Throttle);
    assert!(
        (drive.0 - t.rpm / 2700.).abs() < 1e-6 && drive.1 > 0.3,
        "{drive:?}"
    );
    simulate(
        &mut p,
        15,
        Drive {
            steer: 1.,
            handbrake: 1.,
            ..Default::default()
        },
    );
    assert!(sound(&p, Skid).1 > 0. && sound(&p, Throttle).1 < drive.1);
    p.reset_vehicle(1, Some((DVec3::Y * 3., DQuat::IDENTITY)))
        .unwrap();
    simulate(&mut p, 35, gas(1.));
    assert_eq!(sound(&p, Skid).1, 0.);
    assert!(p.take_impacts().next().is_none());
    let mut hits = vec![];
    for tick in 35..130 {
        simulate(&mut p, 1, gas(0.));
        if let Some((_, path, rate, volume)) = p.take_impacts().next() {
            assert_eq!(path, "assets/h.wav");
            assert!((0.8..1.15).contains(&rate) && (0.1..1.).contains(&volume));
            hits.push(tick)
        }
        assert!(p.take_impacts().next().is_none());
    }
    assert_eq!(hits.len(), 1, "{hits:?}");
}

fn crash_into_wall(
    axis: DVec3,
    speed: f64,
    hz: usize,
    explode: bool,
) -> (
    crate::scene::Scene,
    crate::game::Commands,
    crate::game::VehicleId,
) {
    crash_with_cover(
        axis,
        speed,
        hz,
        explode,
        hz / 4,
        crate::game::Breakaway {
            id: "hood".into(),
            center: [0., 0.32, -1.59],
            size: [1.5, 0.1, 1.28],
        },
    )
}

fn crash_with_cover(
    axis: DVec3,
    speed: f64,
    hz: usize,
    explode: bool,
    steps: usize,
    cover: crate::game::Breakaway,
) -> (
    crate::scene::Scene,
    crate::game::Commands,
    crate::game::VehicleId,
) {
    use crate::game::{Body, Object, Vehicle, VehicleDamage, VehiclePanel};
    let mut scene = crate::scene::Scene::default();
    let mut c = crate::game::Commands::default();
    let far = DVec3::new(100_000.12, 0., -50_000.);
    c.camera(
        (far + DVec3::new(0., 4., 8.)).to_array(),
        far.to_array(),
        42.,
    );
    let mut panel = VehiclePanel::new("hood", "assets/bonnet.glb").hinge(
        [0., 0.3, -0.9],
        [1., 0., 0.],
        55.,
        0.5,
    );
    panel.upper_model = Some("assets/metal.glb".into());
    let spec = VehicleSpec {
        damage: Some(VehicleDamage {
            explode,
            panels: vec![cover],
            ..Default::default()
        }),
        panels: vec![panel],
        ..Default::default()
    };
    let id = c
        .vehicle(Vehicle::new(spec).at((far + DVec3::Y * 0.6).to_array()))
        .unwrap();
    c.spawn(
        Object::ground()
            .body(Body::Fixed)
            .at(far.to_array())
            .size([90.; 3]),
    );
    let side = axis.x != 0.;
    c.spawn(
        Object::cube()
            .body(Body::Fixed)
            .at((far + axis * if side { 1.4 } else { 2.66 } + DVec3::Y).to_array())
            .size(if side { [0.56, 2., 7.] } else { [7., 2., 0.56] }),
    );
    scene.apply_commands(&mut c).unwrap();
    for _ in 0..hz {
        scene.advance_physics(1. / hz as f32);
    }
    let p = scene.physics.as_mut().unwrap();
    let handle = p.vehicles[&id.get()].handle;
    p.world.bodies[handle].set_linvel(v(axis * speed), true);
    for _ in 0..steps {
        scene.advance_physics(1. / hz as f32);
    }
    (scene, c, id)
}
#[test]
fn damage_requires_a_contact_above_threshold_and_only_drops_impacted_parts() {
    use crate::vehicle::ImpactZone;
    for hz in [30, 60, 120] {
        for (axis, speed, zone) in [
            (DVec3::NEG_Z, 2., None),
            (DVec3::NEG_Z, 15., Some(ImpactZone::Front)),
            (DVec3::X, 17., Some(ImpactZone::Right)),
            (DVec3::Z, 14., Some(ImpactZone::Rear)),
        ] {
            let (s, _, id) = crash_into_wall(axis, speed, hz, true);
            let d = s.vehicle(id.get()).unwrap().damage.as_ref().unwrap();
            assert_eq!(d.zone, zone, "{hz} Hz {axis:?} · {d:?}");
            if zone.is_none() {
                assert_eq!(d.hits, 0);
                continue;
            }
            assert!(d.smoking && !d.exploded && d.hits == 1, "{d:?}");
            if zone == Some(ImpactZone::Front) {
                assert_eq!(d.detached_panels, ["hood"]);
            } else {
                assert!(
                    d.detached_panels.is_empty() && d.detached_wheels.len() == 1,
                    "{d:?}"
                );
            }
        }
    }
}
#[test]
fn damage_stays_in_the_piece_frame_and_resets_with_the_rig() {
    for speed in [2., 8., 15., 32.] {
        let (mut scene, mut commands, id) = crash_into_wall(DVec3::NEG_Z, speed, 120, true);
        let uid = id.get();
        let hit = speed >= 3.5;
        assert_eq!(
            scene.physics.as_mut().unwrap().prepare_dents(&scene.world),
            (hit, hit)
        );
        let physics = scene.physics.as_ref().unwrap();
        let rig = &physics.vehicles[&uid];
        let panel: Vec<_> = rig.panels[0].entities().collect();
        let marks = |scene: &crate::scene::Scene| {
            let p = scene.physics.as_ref().unwrap();
            p.rig_entities(uid)
                .unwrap()
                .into_iter()
                .filter_map(|e| p.dents(uid, e).map(|(pair, ..)| (e, pair)))
                .collect::<Vec<_>>()
        };
        let start = marks(&scene);
        if speed < 3.5 {
            assert!(start.is_empty());
            continue;
        }
        let (body, first, motion) = physics.dents(uid, rig.root).unwrap();
        assert!(first);
        let (hood, ..) = physics.dents(uid, panel[0]).unwrap();
        let pivot = Vec3::from(rig.spec.panels[0].pivot.map(|v| v as f32));
        assert!((pivot + hood[0].truncate()).abs_diff_eq(body[0].truncate(), 1e-5));
        assert_eq!(physics.dents(uid, panel[1]), Some((hood, true, motion)));
        assert_eq!(hood[1].w < 0., speed >= 15.);
        let (_, loose) = physics.reflection_rig(|e| e == rig.root).unwrap();
        assert!(loose.iter().all(|&e| physics.dents(uid, e).is_some()));
        let p = scene.physics.as_mut().unwrap();
        assert_eq!(p.prepare_dents(&scene.world), (true, false));
        assert!(!p.dents(uid, panel[0]).unwrap().1);
        for _ in 0..35 {
            scene.advance_physics(1. / 60.);
        }
        assert_eq!(marks(&scene), start);
        commands.reset_vehicle(id, None);
        scene.apply_commands(&mut commands).unwrap();
        assert!(marks(&scene).is_empty());
        assert_eq!(
            scene.physics.as_mut().unwrap().prepare_dents(&scene.world),
            (false, false)
        );
    }
}

#[test]
fn damage_stops_engine_bounds_debris_and_clears_on_reset_or_removal() {
    for explode in [false, true] {
        let (mut s, mut c, id) = crash_into_wall(DVec3::NEG_Z, 32., 60, explode);
        let d = s.vehicle(id.get()).unwrap().damage.as_ref().unwrap();
        assert!(d.disabled && d.exploded == explode && d.smoking, "{d:?}");
        assert_eq!(
            s.physics.as_ref().unwrap().world.bodies.len(),
            3 + if explode { 4 } else { 1 }
        );
        let physics = s.physics.as_ref().unwrap();
        assert!(physics.debris_effects().count() <= 96);
        let all = physics.rig_entities(id.get()).unwrap();
        let (owner, loose) = physics.reflection_rig(|root| root == all[0]).unwrap();
        assert!(!loose.contains(&owner));
        assert!(loose.iter().all(|e| all.contains(e)));
        assert!(loose.len() >= d.detached_panels.len() + d.detached_wheels.len());
        assert!(!loose.is_empty() && physics.reflection_rig(|_| false).is_none());
        c.drive_vehicle(id, gas(-1.));
        s.apply_commands(&mut c).unwrap();
        for _ in 0..240 {
            s.advance_physics(1. / 60.);
        }
        let t = s.vehicle(id.get()).unwrap();
        assert!(t.rpm == 0. && t.gear == 0 && t.wheels.iter().all(|w| w.drive_torque == 0.));
        if explode {
            c.reset_vehicle(id, None);
            s.apply_commands(&mut c).unwrap();
            assert_eq!(s.physics.as_ref().unwrap().world.bodies.len(), 3);
            assert!(
                s.physics
                    .as_ref()
                    .unwrap()
                    .reflection_rig(|root| root == owner)
                    .unwrap()
                    .1
                    .is_empty()
            );
            assert!(
                s.physics
                    .as_ref()
                    .unwrap()
                    .debris_effects()
                    .next()
                    .is_none()
            );
            assert_eq!(
                s.vehicle(id.get()).unwrap().damage.as_ref().unwrap(),
                &Default::default()
            );
        }
        c.remove_vehicle(id);
        s.apply_commands(&mut c).unwrap();
        assert_eq!(s.physics.as_ref().unwrap().world.bodies.len(), 2);
    }
}
