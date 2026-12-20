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
