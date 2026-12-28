use super::*;
use crate::document::Document;
use crate::game::{Object as GameObject, World as ViewWorld};
const DATA: &str = r##"{"schema":1,"nodes":[
 {"id":"seat","parent":"set","transform":{"position":[1,0,0]},"mesh":{"model":"assets/chair.glb"},"sound":{"path":"assets/room.wav","loop":true}},
 {"id":"set","transform":{"position":[100000.125,0,0],"rotation":[0,1.5707963267948966,0]}},
 {"id":"other","mesh":{"model":"assets/chair.glb"}},
 {"id":"floor","mesh":"box","body":{},"transform":{"rotation":[0.2,0,0]}},
 {"id":"spot","parent":"set","light":{"kind":"spot","shadow":true}},
 {"id":"point","light":{"kind":"point","shadow":true}},
 {"id":"eye","camera":{"natural":true}},
 {"id":"sun","sun":{"intensity":0.43}}
]}"##;

#[test]
fn hierarchy_instances_and_despawn_are_scoped() {
    let mut scene = Scene::default();
    let mut c = Commands::default();
    c.register_scene("test", DATA).unwrap();
    let before = c.spawn(GameObject::cube());
    let a = c.load("test").unwrap();
    let b = c.load("test").unwrap();
    let after = c.spawn(GameObject::sphere());
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(scene.sounds.len(), 2);
    let seat = a.object("seat").unwrap();
    let second = b.object("seat").unwrap();
    let spot = a.light("spot").unwrap();
    assert_eq!(
        ViewWorld(&scene).position(seat).unwrap(),
        [100000.125, 0., -1.]
    );
    assert_ne!(seat, second);
    assert!(scene.light(spot.0).unwrap().shadow);
    a.set(
        &mut c,
        "set",
        Local {
            position: [3., 4., 5.],
            ..Default::default()
        },
    )
    .unwrap();
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(ViewWorld(&scene).position(seat).unwrap(), [4., 4., 5.]);
    assert_eq!(
        ViewWorld(&scene)
            .position(a.object("other").unwrap())
            .unwrap(),
        [0.; 3]
    );
    assert_eq!(
        ViewWorld(&scene).position(second).unwrap(),
        [100000.125, 0., -1.]
    );
    assert_eq!(
        ViewWorld(&scene).light_position(spot).unwrap(),
        [3., 4., 5.]
    );
    c.camera([3., 3., 3.], [0.; 3], 55.);
    c.sun([0., 1., 0.], 0.75);
    a.unload(&mut c);
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(scene.sounds.len(), 1);
    assert_eq!(scene.lights.len(), 2);
    assert!(ViewWorld(&scene).position(seat).is_none());
    b.unload(&mut c);
    scene.apply_commands(&mut c).unwrap();
    assert!(scene.sounds.is_empty() && scene.lights.is_empty() && scene.physics.is_none());
    assert_eq!(scene.camera.fov, 55.);
    assert_eq!(scene.power, 0.75);
    assert!(
        ViewWorld(&scene).position(before).is_some() && ViewWorld(&scene).position(after).is_some()
    );
    assert_eq!(ViewWorld(&scene).len(), 2);
}

#[test]
fn document_wire_rejects_invalid_headers_and_removes_all_bindings() {
    let mut scene = Scene::default();
    let text = format!("main\n{DATA}");
    let mut data = vec![0.; 16];
    data[0] = 43.;
    data[1] = 1.;
    data[2] = 1.;
    data[3] = 8.;
    data[15] = text.len() as f32;
    data.extend(text.bytes().map(f32::from));
    for index in [1, 2, 3, 4, 15] {
        let mut bad = data.clone();
        bad[index] = -1.;
        assert!(scene.apply(&bad).is_err());
    }
    scene.apply(&data).unwrap();
    assert!(scene.apply(&data).is_err());
    assert_eq!(ViewWorld(&scene).len(), 3);
    let mut unload = [0.; 16];
    unload[0] = 44.;
    unload[1] = 1.;
    scene.apply(&unload).unwrap();
    assert!(scene.apply(&unload).is_err());
    assert!(scene.sounds.is_empty() && scene.lights.is_empty() && scene.physics.is_none());
    assert!(ViewWorld(&scene).is_empty());
    assert_eq!(scene.camera.fov, Camera::default().fov);
    assert_eq!(scene.power, 1.);
}

#[test]
fn invalid_files_and_reparent_keep_world_pose_or_original() {
    let mut d = Document::parse(DATA).unwrap();
    let old = d.clone();
    assert!(d.reparent("set", Some("seat")).is_err());
    assert_eq!(d, old);
    d.reparent("seat", Some("other")).unwrap();
    assert!(
        d.resolve().unwrap()[0]
            .matrix()
            .abs_diff_eq(old.resolve().unwrap()[0].matrix(), 1e-8)
    );
    for source in [
        DATA.replace("\"schema\":1", "\"schema\":2"),
        DATA.replace("other", "seat"),
        DATA.replace("\"parent\":\"set\"", "\"parent\":\"missing\""),
        DATA.replace("assets/chair", "assets/../chair"),
        DATA.replace("0.43", "-1"),
        DATA.replace("rotation", "unknown"),
    ] {
        assert!(Document::parse(&source).is_err(), "{source}");
    }
}

#[test]
fn vehicle_lifetimes_rotated_wheels_and_independent_game_objects() {
    use crate::game::{Drive, Vehicle};
    let mut scene = Scene::default();
    let mut c = Commands::default();
    let doc = r#"{"schema":1,"nodes":[{"id":"car","vehicle":{},"transform":{"position":[0,0.6,0]}},
    {"id":"road","mesh":"ground","body":{},"transform":{"scale":[400,1,400]}}]}"#;
    c.register_scene("main", doc).unwrap();
    let level = c.load("main").unwrap();
    assert!(level.vehicle("road").is_err());
    let id = level.vehicle("car").unwrap();
    let direct = c.vehicle(Vehicle::default().at([6., 0.6, 0.])).unwrap();
    c.drive_vehicle(
        id,
        Drive {
            throttle: 1.,
            ..Default::default()
        },
    );
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(scene.ids.len(), 11);
    assert_eq!(direct.get(), 11);
    let rim = scene.ids[&3];
    let original = scene.world.get::<&Object>(rim).unwrap().transform;
    for _ in 0..180 {
        scene.advance_physics(1. / 60.);
    }
    assert!(ViewWorld(&scene).vehicle(id).unwrap().speed > 16.);
    assert!(ViewWorld(&scene).vehicle(direct).unwrap().speed.abs() < 0.1);
    assert_ne!(scene.world.get::<&Object>(rim).unwrap().transform, original);
    c.reset_vehicle(id, Some(([1., 0.6, -10.], 1.)));
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(scene.vehicle(id.get()).unwrap().position, [1., 0.6, -10.]);
    c.reset_vehicle(id, None);
    scene.apply_commands(&mut c).unwrap();
    assert_eq!(scene.world.get::<&Object>(rim).unwrap().transform, original);
    level.unload(&mut c);
    scene.apply_commands(&mut c).unwrap();
    assert!(ViewWorld(&scene).vehicle(id).is_none() && !scene.world.contains(rim));
    assert_eq!(scene.ids.len(), 5);
    assert!(ViewWorld(&scene).vehicle(direct).is_some());
    c.remove_vehicle(direct);
    scene.apply_commands(&mut c).unwrap();
    assert!(scene.physics.is_none() && scene.world.is_empty());
}

#[test]
fn vehicles_wire_sizes_inputs_and_stale_handles() {
    let mut scene = Scene::default();
    let mut create = vec![0.; 16];
    create[0] = 46.;
    create[1] = 17.;
    create[2] = 9.;
    create[15] = 2.;
    create.extend([123., 125.]);
    let mut bad = create.clone();
    bad[2] = 7.;
    assert!(scene.apply(&bad).is_err());
    assert!(scene.world.is_empty());
    scene.apply(&create).unwrap();
    let mut op = [0.; 16];
    op[1] = 17.;
    op[0] = 47.;
    op[7] = 9.;
    assert!(scene.apply(&op).is_err());
    op[7] = -2.;
    op[2] = 1.;
    scene.apply(&op).unwrap();
    op[2] = 0.;
    op[7] = 0.;
    op[0] = 64.;
    scene.apply(&op).unwrap();
    op[0] = 8.;
    op[1] = 18.;
    assert!(scene.apply(&op).is_err());
    op[0] = 65.;
    op[1] = 17.;
    scene.apply(&op).unwrap();
    assert!(scene.physics.is_none() && scene.world.is_empty());
    op[0] = 47.;
    assert!(scene.apply(&op).is_err());
    for parts in [
        r#""vehicle":{"chassis":"../bad.glb"}"#,
        r#""vehicle":{"wheels":[]}"#,
        r#""vehicle":{},"mesh":"box""#,
        r#""vehicle":{"engine":{"torqueCurve":[[300,4],[200,5]]}}"#,
        r#""vehicle":{},"transform":{"scale":[2,2,2]}"#,
    ] {
        assert!(
            Document::parse(&format!(r#"{{"schema":1,"nodes":[{{"id":"x",{parts}}}]}}"#)).is_err()
        );
    }
}

#[test]
fn fixed_step_independent_of_render_rate() {
    let sample = |hz: u32| {
        let mut scene = Scene::default();
        let mut c = Commands::default();
        c.register_scene(
            "main",
            r#"{"schema":1,"nodes":[{"id":"car","vehicle":{},"transform":{"position":[0,0.6,0]}},
            {"id":"road","mesh":"ground","body":{},"transform":{"scale":[500,1,500]}}]}"#,
        )
        .unwrap();
        let car = c.load("main").unwrap().vehicle("car").unwrap();
        c.drive_vehicle(
            car,
            crate::game::Drive {
                throttle: 1.,
                steer: 0.15,
                ..Default::default()
            },
        );
        scene.apply_commands(&mut c).unwrap();
        for _ in 0..(5 * hz) {
            scene.advance_physics(1. / hz as f32);
        }
        scene.vehicle(car.get()).unwrap().clone()
    };
    let reference = sample(120);
    assert_eq!(reference, sample(60));
    assert_eq!(reference, sample(30));
}

#[test]
fn vehicle_links_reuse_models_but_not_entities_across_mounts() {
    use crate::game::{LinkMount, VehicleSpec, WheelLink};
    let mut c = Commands::default();
    let mut scene = Scene::default();
    let mut spec = VehicleSpec::default();
    for w in &mut spec.wheels {
        w.upright = Some("assets/upright.glb".to_string());
        w.links = vec![
            WheelLink {
                model: "assets/tie.glb".to_string(),
                chassis: [0., 0., w.center[2]],
                hub: [0., 0.1, 0.],
                mount: LinkMount::Span,
                steer: true,
                length: 0.7,
                roll_deg: -90.
            };
            10
        ];
    }
    let source = serde_json::json!({"schema":1,"nodes":[
        {"id":"marker","mesh":"box"},{"id":"car","vehicle":spec}
    ]});
    c.register_scene("show", &source.to_string()).unwrap();
    let one = c.load("show").unwrap();
    let two = c.load("show").unwrap();
    let after = c.spawn(GameObject::cube());
    let first = one.vehicle("car").unwrap();
    let second = two.vehicle("car").unwrap();
    let (base, end) = (one.0.base, two.0.base);
    assert_eq!(end - base, 50);
    assert_eq!(after.get(), end + 50);
    scene.apply_commands(&mut c).unwrap();
    let before = scene
        .physics
        .as_ref()
        .unwrap()
        .rig_entities(first.get())
        .unwrap();
    let kept = scene
        .physics
        .as_ref()
        .unwrap()
        .rig_entities(second.get())
        .unwrap();
    assert_eq!(before.len(), 49);
    assert_eq!(kept.len(), 49);
    assert_eq!(scene.ids.len(), 101);
    one.unload(&mut c);
    scene.apply_commands(&mut c).unwrap();
    assert!(before.into_iter().all(|e| !scene.world.contains(e)));
    assert!(kept.into_iter().all(|e| scene.world.contains(e)));
    assert_eq!(scene.ids.len(), 51);
    assert!((base..end).all(|key| !scene.ids.contains_key(&key)));
    two.unload(&mut c);
    scene.apply_commands(&mut c).unwrap();
    assert!(scene.physics.is_none());
    assert_eq!(scene.ids.len(), 1);
    assert!(scene.ids.contains_key(&after.get()));
}

#[test]
fn scene_fog_is_inherited_and_restored() {
    let mut scene = Scene::default();
    let mut cmd = Commands::default();
    let base = r#"{"schema":1,"nodes":[{"id":"root"}]}"#;
    let setting = |v: &str| base.replace("\"nodes\"", &format!("\"fog\":{v},\"nodes\""));
    assert!(Document::parse(&setting("1")).is_err());
    assert!(
        serde_json::to_value(Document::parse(base).unwrap())
            .unwrap()
            .get("fog")
            .is_none()
    );
    cmd.register_scene("base", base).unwrap();
    cmd.register_scene("clear", &setting("false")).unwrap();
    cmd.register_scene("mist", &setting("true")).unwrap();
    assert!(scene.documents.fog_enabled());
    let clear = cmd.load("clear").unwrap();
    let inherited = cmd.load("base").unwrap();
    scene.apply_commands(&mut cmd).unwrap();
    assert!(!scene.documents.fog_enabled());
    scene.dirty = false;
    let mist = cmd.load("mist").unwrap();
    scene.apply_commands(&mut cmd).unwrap();
    assert!(scene.documents.fog_enabled() && scene.dirty);
    scene.dirty = false;
    mist.unload(&mut cmd);
    scene.apply_commands(&mut cmd).unwrap();
    assert!(!scene.documents.fog_enabled() && scene.dirty);
    clear.unload(&mut cmd);
    scene.apply_commands(&mut cmd).unwrap();
    assert!(scene.documents.fog_enabled());
    inherited.unload(&mut cmd);
    scene.apply_commands(&mut cmd).unwrap();
    assert!(scene.documents.fog_enabled());
}
