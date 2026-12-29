use super::*;

#[test]
fn typed_and_wire_commands_agree_at_origin_and_100km() {
    for offset in [0., 100_000.] {
        let mut typed = Scene::default();
        let mut wire = Scene::default();
        let mut commands = Commands::default();
        let position = [offset + 0.000_488_281_25, 1., 0.];
        let target = [offset, 1., 0.];
        let eye = [offset, 2., 5.];
        commands.reset();
        commands.camera(eye, target, 42.);
        commands.sun([-2.8, 3.3, 3.6], 1.);
        let id = commands.spawn(Object::cube().at(position).yaw(0.25).body(Body::Fixed));
        commands.sound(Sound::new("wings.wav").follow(id).looping(true));
        commands.claim_movement();

        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[offset as f32, 2., 5., offset as f32, 1., 0.]);
        camera[14] = 42.;
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[-2.8, 3.3, 3.6]);
        sun[14] = 1.;
        let mut cube = [0.; 16];
        cube[..9].copy_from_slice(&[17., 1., offset as f32, 1., 0., 1., 1., 1., 0.25]);
        cube[9..12].copy_from_slice(&[228. / 255., 214. / 255., 188. / 255.]);
        cube[13] = 0.39;
        cube[14] = 1.;
        let mut packet = [[0.; 16], camera, sun, cube].as_flattened().to_vec();
        packet.extend_from_slice(&[0.000_488_281_25, 0., 0.]);
        let path = "assets/audio/wings.wav";
        let mut sound = [0.; 16];
        sound[..3].copy_from_slice(&[11., 1., 1.]);
        sound[15] = path.len() as f32;
        packet.extend(sound);
        packet.extend(path.bytes().map(f32::from));
        let mut claim = [0.; 16];
        claim[0] = 12.;
        packet.extend(claim);

        typed.apply_commands(&mut commands).unwrap();
        wire.apply(&packet).unwrap();
        assert!(commands.is_empty());
        assert_eq!(World(&typed).position(id), Some(position));
        assert_eq!(typed.origin, wire.origin);
        assert!(typed.camera == wire.camera);
        assert_eq!(typed.sun, wire.sun);
        assert!(typed.wants_movement && wire.wants_movement);
        assert_eq!(typed.audio_generation, wire.audio_generation);
        assert_eq!(typed.sounds[0].path, wire.sounds[0].path);
        assert_eq!(typed.sounds[0].looping, wire.sounds[0].looping);
        assert_eq!(typed.sounds[0].follow, wire.sounds[0].follow);
        {
            let a = typed.object(id.get()).unwrap();
            let b = wire.object(id.get()).unwrap();
            assert_eq!(a.position, b.position);
            assert_eq!(a.transform, b.transform);
            assert_eq!(a.previous, b.previous);
            assert_eq!(a.color, b.color);
            assert_eq!(a.roughness, b.roughness);
        }
        commands.remove(id);
        let mut remove = [0.; 16];
        remove[..2].copy_from_slice(&[8., 1.]);
        typed.apply_commands(&mut commands).unwrap();
        wire.apply(&remove).unwrap();
        for scene in [&typed, &wire] {
            let world = World(scene);
            assert!(world.is_empty() && scene.physics.is_none());
            assert_eq!(world.position(id), None);
            assert_eq!(world.sound_count(), 0);
        }
    }
}

#[test]
fn batch_queries_see_the_previous_step_and_reuse_storage() {
    let mut scene = Scene::default();
    let mut c = Commands::default();
    let ids: Vec<_> = (0..1000)
        .map(|i| c.spawn(Object::sphere().at([i as f64, 0., 0.])))
        .collect();
    let capacity = c.pending.capacity();
    assert!(World(&scene).is_empty());
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(World(&scene).len(), 1000);
    World(&scene).for_each(|id, mut position| {
        position[1] += 1.5;
        c.set(
            id,
            Transform {
                position,
                ..Default::default()
            },
        );
    });
    assert_eq!(c.len(), 1000);
    assert_eq!(World(&scene).position(ids[50]), Some([50., 0., 0.]));
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(c.pending.capacity(), capacity);
    assert_eq!(World(&scene).position(ids[50]), Some([50., 1.5, 0.]));
    c.reset();
    c.clear();
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(World(&scene).len(), 1000);
    c.reset();
    let current = c.spawn(Object::sphere());
    assert!(!ids.contains(&current));
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(World(&scene).len(), 1);
    c.set(ids[0], Transform::default());
    assert!(scene.apply_commands(&mut c).is_err());
    assert!(c.is_empty());
}

#[test]
fn duplicate_rust_ids_preserve_the_existing_object_and_its_bindings() {
    let mut scene = Scene::default();
    let mut first = Commands::default();
    let id = first.spawn(Object::cube().at([3.; 3]).body(Body::Fixed));
    first.sound(Sound::new("wings.wav").follow(id));
    scene.apply_commands(&mut first).unwrap();
    let mut other = Commands::default();
    assert_eq!(other.spawn(Object::sphere()), id);
    other.remove(id);
    assert!(
        scene
            .apply_commands(&mut other)
            .unwrap_err()
            .contains("already exists")
    );
    assert!(other.is_empty());
    assert_eq!(World(&scene).position(id), Some([3.; 3]));
    assert!(scene.physics.is_some());
    assert_eq!(World(&scene).sound_count(), 1);
    assert_eq!(World(&scene).sound_events(), 1);
}

#[test]
fn wire_keeps_missing_transform_and_replacement_semantics() {
    let mut scene = Scene::default();
    let mut missing = [0.; 16];
    missing[..8].copy_from_slice(&[7., 1., 8., 0., 0., 1., 1., 1.]);
    let mut cube = missing;
    cube[0] = 1.;
    cube[2] = 2.;
    let mut sphere = cube;
    sphere[0] = 2.;
    sphere[2] = 4.;
    // An exception discarded the creation packet. Later commands still apply.
    scene.apply(&[missing, cube].concat()).unwrap();
    assert_eq!(World(&scene).position(Id(1)), Some([2., 0., 0.]));
    scene.apply(&sphere).unwrap();
    assert_eq!(World(&scene).len(), 1);
    assert_eq!(World(&scene).position(Id(1)), Some([4., 0., 0.]));
    assert!(matches!(scene.object(1).unwrap().shape, Shape::Sphere));
}

#[test]
fn invalid_commands_reject_before_replacing_state() {
    let mut scene = Scene::default();
    let mut c = Commands::default();
    let id = c.spawn(Object::cube());
    scene.apply_commands(&mut c).unwrap();
    c.set(
        id,
        Transform {
            size: [0.; 3],
            ..Default::default()
        },
    );
    let mut update = [0.; 16];
    update[..2].copy_from_slice(&[7., 1.]);
    let typed = scene.apply_commands(&mut c).unwrap_err();
    assert_eq!(typed, scene.apply(&update).unwrap_err());
    assert_eq!(World(&scene).position(id), Some([0.; 3]));
    for item in [
        Object::cube().surface(1.5, 0.2),
        Object::sphere().at([0., f64::NAN, 0.]),
        Object::sphere().body(Body::Dynamic).size([1., 2., 1.]),
        Object::ground().body(Body::Dynamic),
        Object::model("assets/../outside.glb"),
    ] {
        c.spawn(item);
        c.remove(id);
        assert!(scene.apply_commands(&mut c).is_err());
        assert!(c.is_empty());
        assert_eq!(World(&scene).len(), 1);
    }
}

#[test]
fn clip_sound_and_paint_are_owned_by_the_model() {
    let mut scene = Scene::default();
    let mut c = Commands::default();
    let id = c.spawn(Object::model("assets/animation/crane.glb"));
    c.animate(id, Animation::new("Flight"));
    c.sound(Sound::new("wings.wav").follow(id).clip("Flight"));
    c.play(id, "Glide", 0.35);
    c.paint(id, 2, Some([255, 0, 0]));
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(scene.sounds[0].clip.as_deref(), Some("Flight"));
    assert_eq!(scene.paint[&id.get()][&2], glam::Vec3::X);
    c.remove(id);
    scene.apply_commands(&mut c).unwrap();
    assert!(scene.sounds.is_empty() && scene.paint.is_empty());
}

#[test]
fn typed_and_wire_lights_agree_at_origin_and_100km() {
    for (offset, shadow) in [(0., false), (0., true), (100_000., false), (100_000., true)] {
        let mut typed = Scene::default();
        let mut wire = Scene::default();
        let mut c = Commands::default();
        let pos = [offset + 0.000_488_281_25, 2.5, -1.];
        let p_id = c.spawn_light(
            Light::point()
                .at(pos)
                .color([255, 128, 64])
                .intensity(12.)
                .range(15.)
                .shadow(shadow),
        );
        let s_id = c.spawn_light(
            Light::spot()
                .at([offset, 4., 2.])
                .aim_at([offset, 0., 0.])
                .color([64, 160, 255])
                .intensity(25.)
                .range(20.)
                .angle_deg(30.)
                .penumbra(0.4)
                .shadow(shadow),
        );

        let mut p_wire = [0.; 16];
        p_wire[0] = if shadow { 57. } else { 49. };
        p_wire[1] = 1.;
        p_wire[2..5].copy_from_slice(&[offset as f32, 2.5, -1.]);
        p_wire[5..8].copy_from_slice(&[0., -1., 0.]);
        p_wire[8] = 15.;
        p_wire[9..12].copy_from_slice(&[1., 128. / 255., 64. / 255.]);
        p_wire[12] = 12.;

        let dir = glam::DVec3::new(0., -4., -2.).normalize().as_vec3();
        let mut s_wire = [0.; 16];
        s_wire[0] = if shadow { 42. } else { 34. };
        s_wire[1] = 2.;
        s_wire[2..5].copy_from_slice(&[offset as f32, 4., 2.]);
        s_wire[5..8].copy_from_slice(&dir.to_array());
        s_wire[8] = 20.;
        s_wire[9..12].copy_from_slice(&[64. / 255., 160. / 255., 1.]);
        s_wire[12] = 25.;
        s_wire[13] = 30_f32.to_radians();
        s_wire[14] = 0.4;

        let mut packet = p_wire.to_vec();
        packet.extend_from_slice(&[0.000_488_281_25, 0., 0.]);
        packet.extend_from_slice(&s_wire);

        typed.apply_commands(&mut c).unwrap();
        wire.apply(&packet).unwrap();
        assert_eq!(World(&typed).light_count(), 2);
        assert_eq!(World(&wire).light_count(), 2);
        assert_eq!(World(&typed).light_position(p_id), Some(pos));
        assert_eq!(typed.lights, wire.lights);
        assert!(typed.lights.iter().all(|l| l.shadow == shadow));

        c.set_light(p_id, Light::point().at(pos).intensity(4.).range(8.));
        c.remove_light(s_id);
        typed.apply_commands(&mut c).unwrap();
        assert_eq!(World(&typed).light_count(), 1);
        assert_eq!(typed.light(p_id.get()).unwrap().intensity, 4.);
        assert!(!typed.light(p_id.get()).unwrap().shadow);

        // Invalid light parameters must be rejected cleanly.
        for bad in [
            Light::point().intensity(-1.),
            Light::point().range(0.),
            Light::spot().direction([0., 0., 0.]),
            Light::spot().angle_deg(95.),
            Light::spot().penumbra(1.5),
        ] {
            c.spawn_light(bad);
            assert!(typed.apply_commands(&mut c).is_err());
        }
        assert_eq!(World(&typed).light_count(), 1);
    }
}

#[test]
fn manual_camera_consumes_no_viewer_motion_and_orbit_can_resume() {
    for offset in [0., 100_000.] {
        let mut commands = Commands::default();
        let mut typed = Scene::default();
        let mut wire = Scene::default();
        // Both sides receive the same f32 residual before rebasing to f64.
        let delta = 0.00025_f32;
        let eye = [offset + f64::from(delta), 1.5, 3.];
        let focus = [offset + f64::from(delta), 1.5, 0.];
        commands.manual_camera(eye, focus, 52.);
        typed.apply_commands(&mut commands).unwrap();
        let mut c = vec![0.; 22];
        c[..9].copy_from_slice(&[22., 0., offset as f32, 1.5, 3., offset as f32, 1.5, 0., 1.]);
        c[14] = 52.;
        c[16] = delta;
        c[19] = delta;
        wire.apply(&c).unwrap();
        assert_eq!(typed.origin, wire.origin);
        assert!(typed.camera == wire.camera);
        let input = [83., 12., 70., 0.1];
        let pose = typed.camera;
        for scene in [&mut typed, &mut wire] {
            for dt in [0., 0.016, 0.025] {
                scene.update_view(input, dt);
                assert!(scene.camera == pose);
            }
            #[cfg(all(target_os = "macos", feature = "editor"))]
            {
                scene.inspect_manual_camera();
                scene.update_view(input, 0.);
                assert!(scene.camera != pose);
                scene.reset_camera();
                assert!(scene.camera == pose);
            }
        }
        c[8] = 2.;
        assert!(wire.apply(&c).is_err());
        wire.update_view(input, 0.01);
        assert!(wire.camera == pose);
        c[8] = 0.;
        wire.apply(&c).unwrap();
        commands.camera(eye, focus, 52.);
        typed.apply_commands(&mut commands).unwrap();
        for scene in [&mut typed, &mut wire] {
            scene.update_view(input, 0.016);
            assert!(scene.camera != pose);
            commands.manual_camera(eye, focus, 52.);
            scene.apply_commands(&mut commands).unwrap();
            scene.apply(&[0.; 16]).unwrap();
            let start = scene.camera;
            scene.update_view(input, 0.016);
            assert!(scene.camera != start);
        }
    }
}

#[test]
fn lens_in_rust_and_ts_resets_with_the_next_plain_camera() {
    let settings = CameraSettings {
        manual: true,
        look: CameraLook::Natural,
        exposure_ev: -0.5,
        focus_distance: Some(2.25),
        f_stop: Some(4.),
    };
    let mut cmd = Commands::default();
    let mut typed = Scene::default();
    let mut ts = Scene::default();
    let eye = [100_000.25, 1., 4.];
    let target = [100_000.25, 0., 0.];
    cmd.camera_with(eye, target, 43., settings);
    typed.apply_commands(&mut cmd).unwrap();
    let mut packet = [
        22., 0., 100_000., 1., 4., 100_000., 0., 0., 1., 2.25, 4., -0.5, 1., 1., 43., 0., 0.25, 0.,
        0., 0.25, 0., 0.,
    ];
    ts.apply(&packet).unwrap();
    assert!(ts.camera == typed.camera);
    assert_eq!(typed.camera_settings, settings);
    assert_eq!(ts.camera_settings, settings);
    for (k, v) in [(9, -1.), (10, 0.69), (11, 9.), (12, 2.), (13, 0.5)] {
        let mut bad = packet;
        bad[k] = v;
        assert!(ts.apply(&bad).is_err());
        assert_eq!(ts.camera_settings, settings);
    }
    for bad in [
        CameraSettings {
            exposure_ev: f32::NAN,
            ..settings
        },
        CameraSettings {
            f_stop: Some(0.),
            ..settings
        },
        CameraSettings {
            focus_distance: Some(f32::INFINITY),
            ..settings
        },
    ] {
        cmd.camera_with(eye, target, 43., bad);
        assert!(typed.apply_commands(&mut cmd).is_err());
        assert_eq!(typed.camera_settings, settings);
    }
    packet[8..14].copy_from_slice(&[0., 1., 1., 1., 0., 1.]);
    ts.apply(&packet).unwrap();
    cmd.camera(eye, target, 43.);
    typed.apply_commands(&mut cmd).unwrap();
    for scene in [ts, typed] {
        assert_eq!(scene.camera_settings, CameraSettings::default());
    }
}

#[test]
fn styled_camera_matches_document_and_restores_standard_look() {
    let style = CameraStyle {
        palette: Some([[1, 2, 3], [250; 3], [0; 3], [255; 3]]),
        contour: 96,
        tones: 4,
        ..CameraStyle::print()
    };
    let expected = CameraSettings {
        manual: true,
        look: CameraLook::Natural,
        ..Default::default()
    }
    .with_style(Some(style));
    let doc:crate::document::Camera=serde_json::from_str(r##"{
        "manual":true,"natural":true,"style":{"preset":"print","tones":4,"contour":96,"palette":["#010203","#fafafa","#000000","#ffffff"]}
    }"##).unwrap();
    assert_eq!(doc.settings(), expected);
    let v = serde_json::to_value(doc).unwrap();
    assert_eq!(v["style"]["palette"][1], "#fafafa");
    let mut packet = [
        6., 0., 4., 2., 1., 0., 0., 0., 1., 0., 0., 0., 2., 1., 46., 7., 2., 96., 4., 66051.,
        16448250., 0., 16777215.,
    ];
    let mut scene = Scene::default();
    scene.apply(&packet).unwrap();
    assert_eq!(scene.camera_settings, expected);
    let mut c = Commands::default();
    c.camera([5., 1., 1.], [0.; 3], 45.);
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(scene.camera_settings.style(), None);
    assert!(scene.apply(&packet[..20]).is_err());
    for (i, x) in [
        (15, 8.),
        (16, 3.),
        (17, 101.),
        (18, 0.),
        (18, 3.4),
        (19, -1.),
        (21, f32::NAN),
    ] {
        let old = packet[i];
        packet[i] = x;
        assert!(scene.apply(&packet).is_err());
        packet[i] = old;
    }
}
