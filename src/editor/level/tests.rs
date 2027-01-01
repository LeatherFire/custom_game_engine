use super::*;
use crate::editor::support::Capture;
use std::fs;

pub(super) fn sandbox(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("luma-scene-{}-{label}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let root = path.canonicalize().unwrap();
    fs::write(
        root.join("Game.json"),
        r#"{"schema":1,"title":"Test","language":"ts","assets":[],"id":"test"}"#,
    )
    .unwrap();
    root
}

#[test]
fn new_scene_and_transaction_conflict() {
    let root = sandbox("conflict");
    assert!(files::create(&root, "../outside").is_err());
    files::create(&root, "main").unwrap();
    assert!(files::create(&root, "MAIN").is_err());
    let mut a = Level::open(&root, "main").unwrap();
    let mut b = Level::open(&root, "main").unwrap();
    let name = root.join("scenes/main.luma.scene.json");
    let original = fs::read(&name).unwrap();
    a.current.doc.nodes.push(a.current.doc.nodes[0].clone());
    assert!(a.save().is_err());
    a.current.doc.nodes.pop();
    a.current.doc.schema = 2;
    assert!(a.save().is_err());
    a.current.doc.schema = 1;
    a.current.doc.nodes[0].mesh = Some(Mesh::Model("assets/missing.glb".into()));
    assert!(a.save().is_err());
    assert_eq!(fs::read(&name).unwrap(), original);
    a.current.doc = a.source.baseline.clone();
    a.current.doc.nodes[0].transform.position[1] = 1.;
    assert_eq!(a.diff(), ["~  floor    transform"]);
    a.save().unwrap();
    b.current.doc.nodes[0].transform.position[1] = 2.;
    assert!(b.save().unwrap_err().contains("dışarıdan"));
    assert_eq!(
        Level::open(&root, "main").unwrap().current.doc,
        a.current.doc
    );
    fs::write(root.join("Game.json"), "{}").unwrap();
    assert!(a.save().is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fog_round_trips_and_inheritance_does_not_rewrite_old_documents() {
    let root = sandbox("fog");
    files::create(&root, "main").unwrap();
    for (before, after, change) in [
        (None, Some(false), "— → false"),
        (Some(false), Some(true), "false → true"),
        (Some(true), None, "true → —"),
    ] {
        let mut level = Level::open(&root, "main").unwrap();
        assert_eq!(level.current.doc.fog, before);
        level.current.doc.fog = after;
        assert_eq!(level.diff(), [format!("~  /fog    {change}")]);
        level.save().unwrap();
        assert!(level.diff().is_empty());
        assert_eq!(Level::open(&root, "main").unwrap().current.doc.fog, after);
    }
    let content = fs::read_to_string(root.join("scenes/main.luma.scene.json")).unwrap();
    assert!(!content.contains("\"fog\""));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn project_budget_counts_only_listed_documents_and_replaces_in_place() {
    let root = sandbox("project-budget");
    let scene = |id: &str| root.join(format!("scenes/{id}.luma.scene.json"));
    for key in ["main", "a", "b", "c", "d"] {
        files::create(&root, key).unwrap();
    }
    let before = fs::read(scene("main")).unwrap();
    let limit = luma_engine::document::MAX_BYTES;
    for key in ["a", "b", "c", "d", "draft"] {
        let mut padded = before.clone();
        padded.resize(
            if key == "d" {
                limit - before.len()
            } else {
                limit
            },
            b' ',
        );
        fs::write(scene(key), padded).unwrap();
    }
    let mut level = Level::open(&root, "main").unwrap();
    let manifest = fs::read(root.join("Game.json")).unwrap();
    assert!(
        files::create(&root, "extra")
            .unwrap_err()
            .contains("16 MiB")
    );
    assert!(!scene("extra").exists());
    assert_eq!(fs::read(root.join("Game.json")).unwrap(), manifest);
    level.current.doc.nodes[0].name = "Büyüyen dosya".into();
    assert!(level.save().unwrap_err().contains("16 MiB"));
    assert_eq!(fs::read(scene("main")).unwrap(), before);
    fs::write(scene("d"), fs::read(scene("a")).unwrap()).unwrap();
    assert!(
        files::Source::open(&root, "main")
            .err()
            .unwrap()
            .contains("16 MiB")
    );
    fs::write(scene("d"), &before).unwrap();
    let lock = fs::File::open(root.join("Game.json")).unwrap();
    lock.try_lock().unwrap();
    assert!(level.save().is_err());
    drop(lock);
    level.save().unwrap();
    assert_eq!(
        Level::open(&root, "main").unwrap().current.doc,
        level.current.doc
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn branch_keeps_children_and_cannot_cross_project_boundary() {
    let root = sandbox("links");
    files::create(&root, "main").unwrap();
    let mut v = Level::open(&root, "main").unwrap().current;
    v.add("set", Node::default());
    v.add(
        "child",
        Node {
            parent: Some("set-1".into()),
            mesh: Some(Mesh::Box),
            ..Default::default()
        },
    );
    v.duplicate("set-1").unwrap();
    assert_eq!(v.doc.nodes.last().unwrap().parent.as_deref(), Some("set-2"));
    assert_eq!(v.branch("set-2").len(), 2);
    v.doc.resolve().unwrap();
    let mut undo = v.clone();
    v.doc.nodes.retain(|n| n.id != "child-1");
    v.add("child", Node::default());
    assert_eq!(v.selected.as_deref(), Some("child-3"));
    undo.add("child", Node::default());
    assert_eq!(undo.selected.as_deref(), Some("child-4"));
    fs::rename(root.join("scenes"), root.join("real")).unwrap();
    std::os::unix::fs::symlink(root.join("real"), root.join("scenes")).unwrap();
    assert!(Level::open(&root, "main").is_err());
    assert!(files::create(&root, "other").is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires Metal and an isolated UI07 fixture"]
fn edit_save_reopen_with_metal() -> crate::editor::Result<()> {
    let dir = std::path::PathBuf::from(std::env::var("LUMA_SCENE_TEST_PROJECT")?).canonicalize()?;
    assert!(
        dir.join(".luma-scene-test").is_file(),
        "Disposable fixture required"
    );
    let mut target = Capture::new(640, 360)?;
    let e = &mut target.engine;
    let mut l = Level::open(&dir, "main")?;
    l.apply(e, l.current.clone(), true, false)?;
    let before = l.current.clone();
    let chair = l.current.doc.index("chair-east")?;
    let west = l.current.doc.index("chair-west")?;
    for (i, shift) in [0.05, 0.1, 0.22].into_iter().enumerate() {
        let mut next = l.current.clone();
        next.doc.nodes[chair].transform.position[0] =
            before.doc.nodes[chair].transform.position[0] + shift;
        l.change(e, next, i == 2)?;
    }
    assert_eq!(l.undo.len(), 1);
    assert_eq!(l.diff(), ["~  chair-east    transform"]);
    l.step(e, false)?;
    assert!(!l.dirty());
    l.step(e, true)?;
    for id in ["pendant", "reading"] {
        let mut next = l.current.clone();
        let idx = next.doc.index(id)?;
        next.doc.nodes[idx].light.as_mut().unwrap().shadow = false;
        l.change(e, next, true)?;
        l.step(e, false)?;
        assert!(l.current.doc.nodes[idx].light.as_ref().unwrap().shadow);
        l.step(e, true)?;
    }
    assert_eq!(l.current.doc.nodes[west], before.doc.nodes[west]);
    assert_eq!(l.diff().len(), 3);
    l.save()?;
    let mut reopened = Level::open(&dir, "main")?;
    reopened.apply(e, reopened.current.clone(), true, false)?;
    assert_eq!(reopened.current.doc, l.current.doc);
    e.render(&target.view, &[], [0.; 4], 0.)?;
    let mut snapshot = luma_engine::editor_scene::Snapshot::default();
    snapshot.sync(e);
    let inventory = e.editor_inventory(&snapshot);
    assert_eq!(inventory["documents"][0]["name"], "main");
    assert!(snapshot.lights.iter().all(|x| !x.spec.shadow));
    fs::write(
        dir.join(".luma-scene-test"),
        serde_json::to_vec_pretty(&inventory)?,
    )?;
    e.editor_leave_document();
    Ok(())
}

pub(super) fn screenshot(
    target: &Capture,
    file: impl AsRef<std::path::Path>,
) -> crate::editor::Result<()> {
    let size = target.view.texture().size();
    image::save_buffer(
        file,
        &target.read()?,
        size.width,
        size.height,
        image::ColorType::Rgba8,
    )?;
    Ok(())
}

// Verify the selected spring on the actual submitted GLB transform, not a
// second copy of the kinematic calculation used by the viewport markers.
fn check_meter(engine: &Engine, level: &Level) -> f64 {
    use glam::{DVec3, EulerRot, Quat, Vec3};
    let measure = level.ride.measure.sample.as_ref().unwrap();
    assert_eq!((measure.wheel, measure.link), (3, 8));
    let [a, b] = measure.pivots.unwrap().map(DVec3::from_array);
    let mut snap = luma_engine::editor_scene::Snapshot::default();
    snap.sync(engine);
    let spring = snap
        .objects
        .iter()
        .filter(|i| i.path.as_deref() == Some("assets/vehicles/kora-spring.glb"))
        .nth(3)
        .unwrap()
        .pose();
    let [x, y, z] = spring.rotation.map(f32::to_radians);
    let q = Quat::from_euler(EulerRot::YXZ, y, x, z);
    assert!(a.distance(DVec3::from_array(spring.position)) < 1e-6);
    let i = level.current.doc.index("kora").unwrap();
    let w = &level.current.doc.nodes[i].vehicle.as_ref().unwrap().wheels[3];
    let length = w.links[8].length * f64::from(spring.scale[1]);
    let end = a + (q * Vec3::Y).as_dvec3() * length;
    assert!(
        end.distance(b) < 0.00001,
        "visible spring ends at {end:?}, measured {b:?}"
    );
    let [low, high] = measure.limits.map(DVec3::from_array);
    assert!((low.distance(high) - w.raise - w.drop).abs() < 1e-6);
    assert!(
        (low.distance(DVec3::from_array(measure.center)) - w.drop - measure.compression).abs()
            < 1e-6
    );
    length * 1000.
}

#[test]
#[ignore = "requires Metal and a disposable R03 project"]
fn drive_and_restore_with_metal() -> crate::editor::Result<()> {
    use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y};
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let captures = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir_all(&captures)?;
    let scene = dir.join("scenes/main.luma.scene.json");
    let original = fs::read(&scene)?;
    let mut target = Capture::new(1280 + EXTRA_WIDTH, 720 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1280, 720]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "main")?;
    let panel = &mut preview.gui.panel;
    let level = panel.level.as_mut().unwrap();
    let before = level.current.clone();
    let first = level.current.doc.index("coupe")?;
    let second = level.current.doc.index("kora")?;
    let mut tune = before.clone();
    tune.doc.nodes[first].vehicle.as_mut().unwrap().mass = 0.;
    assert!(
        level
            .change(&mut target.engine, tune.clone(), true)
            .is_err()
    );
    assert!(!level.dirty());
    tune.doc.nodes[first].vehicle.as_mut().unwrap().mass = 1528.;
    level.change(&mut target.engine, tune, true)?;
    assert!(level.dirty());
    level.step(&mut target.engine, false)?;
    assert_eq!(level.current.doc, before.doc);
    // An invalid part must not disturb the previous rig. Check a gesture
    // across two frames, sparse save, undo, redo and slot cleanup as well.
    let count = target.engine.world().len();
    let mut rig = before.clone();
    let kora = rig.doc.nodes[second].vehicle.as_mut().unwrap();
    let links: usize = kora.wheels.iter().map(|w| w.links.len()).sum();
    assert_eq!(links, 40);
    let arm = &mut kora.wheels[0].links[0];
    arm.model = "assets/vehicles/missing-link.glb".to_owned();
    assert!(level.change(&mut target.engine, rig, true).is_err());
    assert_eq!(level.current.doc, before.doc);
    assert_eq!(target.engine.world().len(), count);
    for delta in [0.5, 1.5] {
        let mut next = before.clone();
        let w = &mut next.doc.nodes[second].vehicle.as_mut().unwrap().wheels[0];
        w.links[6].roll_deg += delta;
        level.change(&mut target.engine, next, delta == 1.5)?;
    }
    assert_eq!(level.diff(), ["~  kora    vehicle"]);
    assert_eq!(level.undo.len(), 1);
    let encoded = write::update(&original, &before.doc, &level.current.doc)?;
    let edited = Document::parse(std::str::from_utf8(&encoded)?)?;
    let old = std::str::from_utf8(&original)?;
    let new = std::str::from_utf8(&encoded)?;
    let fields = old
        .lines()
        .zip(new.lines())
        .filter(|(a, b)| a != b)
        .collect::<Vec<_>>();
    assert_eq!(old.lines().count(), new.lines().count());
    assert_eq!(fields.len(), 1);
    assert!(fields[0].1.contains("rollDeg"));
    level.step(&mut target.engine, false)?;
    assert!(!level.dirty());
    level.step(&mut target.engine, true)?;
    assert_eq!(level.current.doc, edited);
    let mut fewer = level.current.clone();
    fewer.doc.nodes[second].vehicle.as_mut().unwrap().wheels[0]
        .links
        .remove(2);
    level.change(&mut target.engine, fewer, true)?;
    assert_eq!(target.engine.world().len() + 1, count);
    level.step(&mut target.engine, false)?;
    assert_eq!(target.engine.world().len(), count);
    level.step(&mut target.engine, false)?;
    assert_eq!(level.current.doc, before.doc);
    let viewpoint = target.engine.editor_viewpoint();
    for warm in 0..15 {
        target.engine.render(&target.view, &[], [0.; 4], 0.)?;
        if warm == 14 {
            let size = target.view.texture().size();
            let image =
                image::RgbaImage::from_raw(size.width, size.height, target.read()?).unwrap();
            image::imageops::crop_imm(&image, 0, VIEW_Y, 1280, 720)
                .to_image()
                .save(captures.join("circuit.png"))?;
        }
        preview.paint(&target.engine, &target.view, false)?;
    }
    screenshot(&target, captures.join("tuning.png"))?;
    let panel = &mut preview.gui.panel;
    panel
        .level
        .as_mut()
        .unwrap()
        .set_running(&mut target.engine, true)?;
    panel.tools.editing = false;
    let mut flight = None;
    let mut landed = false;
    let mut fast = 0_f64;
    let mut grip = 1_f64;
    let mut abs = false;
    let mut shot = false;
    let mut lengths = Vec::new();
    // The same drive and preview paths as the interactive editor. Exercise
    // both buttons, the speed axis, the ramp and braking after touchdown.
    for frame in 0..518 {
        let level = preview.gui.panel.level.as_mut().unwrap();
        if frame == 43 {
            level.ride.reset = true;
        }
        if frame == 46 {
            level.ride.next = true;
        }
        level.ride.camera = match frame {
            0..=18 => 4,
            19..=42 | 125..=178 => 1,
            65..=91 | 246..=286 => 3,
            424..=468 => 2,
            _ => 0,
        };
        if frame == 246 {
            level.ride.wheel = 3;
        }
        if frame == 287 {
            level.ride.wheel = 0;
        }
        let braking = frame >= 46 && landed;
        let throttle = !braking && !(43..46).contains(&frame);
        target.engine.action_key("KeyW", throttle);
        target.engine.action_key("ArrowLeft", braking);
        level.drive(&mut target.engine, [0.; 4], [0.; 4], 1. / 30.)?;
        target.engine.render(&target.view, &[], [0.; 4], 1. / 30.)?;
        let i = if frame < 46 { first } else { second };
        let id = target.engine.editor_vehicle(i as u32 + 1).unwrap();
        let world = target.engine.world();
        let t = world.vehicle(id).unwrap();
        if frame == 42 {
            assert!(t.speed > 8.)
        }
        if frame == 45 {
            assert!(t.speed.abs() < 0.01 && (t.position[2] - 4.1).abs() < 0.01)
        }
        let mut save = match frame {
            17 => Some("coupe-exterior.png"),
            42 => Some("coupe-hood.png"),
            90 => Some("kora-front-wheel.png"),
            268 => Some("kora-rear-wheel.png"),
            463 => Some("overhead.png"),
            175 => Some("kora-hood.png"),
            _ => None,
        };
        if frame >= 46 {
            assert_eq!(level.current.selected.as_deref(), Some("kora"));
            fast = fast.max(t.speed);
            for w in &t.wheels {
                if w.contact {
                    grip = grip.min(w.grip);
                }
                abs |= w.abs;
            }
            if t.position[2] < -150. && t.wheels.iter().all(|w| !w.contact) {
                flight.get_or_insert(frame);
            }
            if let Some(start) = flight {
                if frame == start + 16 {
                    save = Some("flight.png");
                }
                if t.position[2] < -160. && t.wheels.iter().all(|w| w.contact) {
                    landed = true;
                }
            }
            if !shot && t.position[2] < -62. {
                shot = true;
                save = Some("telemetry.png");
            }
            if frame == 517 {
                assert!(t.speed.abs() < 0.05 && t.wheels.iter().all(|w| w.contact));
            }
        }
        level.ride.contacts = save == Some("telemetry.png");
        level.ride.measure.enabled = (246..=286).contains(&frame) && frame != 268;
        level.ride.measure.index = 8;
        if frame == 270 {
            save = Some("wheel-measure.png");
        }
        preview.paint(&target.engine, &target.view, false)?;
        let level = preview.gui.panel.level.as_ref().unwrap();
        assert_eq!(level.ride.telemetry(), Some(t));
        if level.ride.measure.enabled {
            lengths.push(check_meter(&target.engine, level));
        }
        if let Some(name) = save {
            screenshot(&target, captures.join(name))?;
        }
    }
    let lo = lengths.iter().copied().fold(f64::MAX, f64::min);
    let hi = lengths.iter().copied().fold(f64::MIN, f64::max);
    assert_eq!(lengths.len(), 40);
    assert!(hi - lo > 50., "measured span {lo}..{hi}");
    assert!(
        fast > 25. && grip < 0.5 && landed && abs,
        "speed={fast} grip={grip} landed={landed} ABS={abs}"
    );
    let panel = &mut preview.gui.panel;
    panel
        .level
        .as_mut()
        .unwrap()
        .set_running(&mut target.engine, false)?;
    panel.tools.editing = true;
    let level = panel.level.as_ref().unwrap();
    assert!(!level.live_vehicle() && !level.dirty());
    assert_eq!(before.doc, level.current.doc);
    assert_eq!(viewpoint, target.engine.editor_viewpoint());
    assert_eq!(fs::read(&scene)?, original);
    for i in [first, second] {
        let id = target.engine.editor_vehicle(i as u32 + 1).unwrap();
        let world = target.engine.world();
        let car = world.vehicle(id).unwrap();
        assert_eq!(car.position, level.current.doc.nodes[i].transform.position);
    }
    fs::write(
        captures.join("editor.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "frames":518,"step":1./30.,"maxKmh":fast*3.6,"minimumGrip":grip,
            "firstAirFrame":flight,"landed":landed,"abs":abs,"restored":true,
            "measures":lengths.len(),"minMountMm":lo,"maxMountMm":hi,
            "links":links,"linkLinesChanged":fields.len(),"linkUndoRedo":true,"missingLinkRejected":true
        }))?,
    )?;
    Ok(())
}

#[test]
#[ignore = "requires Metal and an isolated R03 project"]
fn studio_returns_to_unsaved_circuit_with_metal() -> crate::editor::Result<()> {
    use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, theme::Lang};
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let captures = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir_all(&captures)?;
    let scene = dir.join("scenes/main.luma.scene.json");
    let original = fs::read(&scene)?;
    let mut target = Capture::new(1280 + EXTRA_WIDTH, 720 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1280, 720]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "main")?;
    let panel = &mut preview.gui.panel;
    let level = panel.level.as_mut().unwrap();
    let mut pending = level.current.clone();
    let first = pending.doc.index("coupe")?;
    pending.doc.nodes[first].transform.position[0] -= 0.12;
    pending.selected = Some("coupe".into());
    level.change(&mut target.engine, pending.clone(), true)?;
    let revision = level.revision.clone();
    let view = target.engine.editor_viewpoint();
    let count = target.engine.world().len();
    // Click the actual toolbar control using the same 2x scaling as Preview.
    for pressed in [None, None, Some(true), Some(false)] {
        use egui::{Event, Pos2, RawInput, Rect, pos2, vec2};
        let size = target.view.texture().size();
        let points = vec2(size.width as f32, size.height as f32) * 0.5;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, points)),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(2.);
        if let Some(pressed) = pressed {
            let pos = pos2(points.x * 0.5 + 121., 56.);
            input.events = vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: egui::Modifiers::NONE,
                },
            ];
        }
        preview
            .gui
            .paint(&target.engine, &target.view, 0, input, None)?;
    }
    let panel = &mut preview.gui.panel;
    let level = panel.level.as_mut().unwrap();
    assert!(level.studio_requested);
    level.set_running(&mut target.engine, true)?;
    panel.tools.editing = false;
    assert!(level.in_studio() && level.dirty());
    assert_ne!(revision, level.revision);
    assert!(target.engine.world().len() < count);
    for (index, id) in ["coupe", "kora"].into_iter().enumerate() {
        preview.gui.panel.layout.lang = if index == 0 { Lang::En } else { Lang::Tr };
        let level = preview.gui.panel.level.as_mut().unwrap();
        level.ride.next = index != 0;
        level.drive(&mut target.engine, [0.; 4], [0.; 4], 1. / 30.)?;
        assert_eq!(level.current.selected.as_deref(), Some(id));
        for angle in [0, 1, 2, 3, 4, 5] {
            let level = preview.gui.panel.level.as_mut().unwrap();
            let stage = level.ride.studio.as_mut().unwrap();
            stage.angle = angle;
            stage.steer = if angle == 4 { 0.7 } else { 0. };
            level.ride.wheel = if angle == 5 { 3 } else { 0 };
            for f in 0..18 {
                let level = preview.gui.panel.level.as_mut().unwrap();
                let drag = if angle == 2 && f == 0 {
                    [-38.4, 12.8, 21., 0.]
                } else {
                    [0.; 4]
                };
                level.drive(&mut target.engine, [1., 0., 0., 0.], drag, 1. / 30.)?;
                target.engine.render(&target.view, &[], [0.; 4], 1. / 30.)?;
                preview.paint(&target.engine, &target.view, false)?;
            }
            let level = preview.gui.panel.level.as_ref().unwrap();
            let t = level.ride.telemetry().unwrap();
            assert!(t.speed.abs() < 0.1 && t.wheels.iter().all(|w| w.contact));
            if angle == 4 {
                assert!(t.wheels[0].steer.abs() > 0.1);
            }
            let name = format!("studio-{id}-{angle}.png");
            screenshot(&target, captures.join(name))?;
            if angle == 5 && index == 1 {
                let level = preview.gui.panel.level.as_mut().unwrap();
                level.ride.measure.enabled = true;
                level.ride.measure.index = 8;
                for _ in 0..2 {
                    preview.paint(&target.engine, &target.view, false)?;
                }
                let level = preview.gui.panel.level.as_ref().unwrap();
                assert!((check_meter(&target.engine, level) - 793.).abs() < 5.);
                screenshot(&target, captures.join("studio-measure.png"))?;
            }
        }
    }
    let level = preview.gui.panel.level.as_mut().unwrap();
    level.set_running(&mut target.engine, false)?;
    assert!(!level.in_studio() && level.dirty() && level.can_undo());
    assert_eq!(level.current.doc, pending.doc);
    assert_eq!(level.current.selected, pending.selected);
    assert_eq!(level.revision, revision);
    assert_eq!(target.engine.editor_viewpoint(), view);
    assert_eq!(target.engine.world().len(), count);
    level.step(&mut target.engine, false)?;
    assert!(!level.dirty());
    assert_eq!(fs::read(&scene)?, original);
    Ok(())
}

mod area;
mod collision;
mod obstacle;
mod panels;
mod prefabs;
mod rules;
mod selection;
mod sets;
mod style;
mod turning;
mod visibility;

#[test]
#[ignore = "requires Metal"]
fn document_drop_places_on_surface_and_undoes_with_metal() -> crate::editor::Result<()> {
    let dir = models("document-drop")?;
    let mut target = Capture::new(960, 540)?;
    let engine = &mut target.engine;
    let mut l = Level::open(&dir, "main")?;
    l.apply(engine, l.current.clone(), true, false)?;
    engine.render(&target.view, &[], [0.; 4], 0.)?;
    let at = [0.26, 0.72];
    let contact = engine.editor_place_point(at[0], at[1]).unwrap();
    assert!(contact[0].abs() > 0.5 && contact[1].abs() < 1e-4);
    let old = l.current.doc.clone();
    let model = |path: &str| PlaceKind::Object(SpawnKind::Model { path: path.into() });
    assert!(
        l.place(engine, model("assets/unlisted.glb"), Some(at))
            .is_err()
    );
    assert!(!l.can_undo() && !l.dirty());
    l.place(engine, model("assets/moss-chair.glb"), Some(at))?;
    let idx = l.selection().unwrap();
    let pose = l.current.doc.nodes[idx].transform;
    let bottom = engine.editor_scatter_bottom(l.current.doc.nodes[idx].mesh.as_ref().unwrap())?;
    assert_eq!(pose.position[0], contact[0]);
    assert_eq!(pose.position[2], contact[2]);
    assert!((pose.position[1] + bottom).abs() < 1e-4);
    assert_eq!(l.undo.len(), 1);
    let id = l.current.selected.clone();
    l.act(engine, Action::Undo)?;
    assert_eq!(l.current.doc, old);
    l.act(engine, Action::Redo)?;
    assert_eq!(l.current.selected, id);
    l.save()?;
    assert_eq!(l.current.doc, Level::open(&dir, "main")?.current.doc);
    l.act(engine, Action::AddBox)?;
    l.act(engine, Action::AddPointLight)?;
    assert!(l.current.doc.nodes[l.selection().unwrap()].light.is_some());
    engine.editor_leave_document();
    fs::remove_dir_all(dir)?;
    Ok(())
}

pub(super) fn models(label: &str) -> crate::editor::Result<std::path::PathBuf> {
    let dir = sandbox(label);
    fs::create_dir_all(dir.join("assets"))?;
    fs::create_dir_all(dir.join("licenses"))?;
    fs::copy("assets/interiors/LICENSE.md", dir.join("licenses/items.md"))?;

    for entry in fs::read_dir("assets/interiors/maps")? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::create_dir_all(dir.join("assets/maps"))?;
            fs::copy(
                entry.path(),
                dir.join("assets/maps").join(entry.file_name()),
            )?;
        }
    }
    let mut game: serde_json::Value = serde_json::from_slice(&fs::read(dir.join("Game.json"))?)?;
    for model in ["moss-chair", "floor-lamp"] {
        let file = format!("assets/{model}.glb");
        fs::copy(format!("assets/interiors/{model}.glb"), dir.join(&file))?;
        game["assets"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"path":file,"license":"licenses/items.md"}));
    }
    fs::write(dir.join("Game.json"), serde_json::to_vec(&game)?)?;
    files::create(&dir, "main")?;
    Ok(dir)
}

mod playground;
