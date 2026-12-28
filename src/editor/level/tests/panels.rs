//! Inspect actual submitted GLB transforms with the desktop UI present.
//! No persistent changes to a developer's settings or document.
use super::*;
use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, theme::Lang};
use luma_engine::editor_scene::Snapshot;
use vehicle::stage::BodyView::{Complete, Frame, Section};

#[test]
#[ignore = "requires Metal and a disposable R07 project"]
fn panel_studio_restores_document_with_metal() -> crate::editor::Result<()> {
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let captures = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir_all(&captures)?;
    let path = dir.join("scenes/main.luma.scene.json");
    let original = fs::read(&path)?;
    let mut target = Capture::new(1472 + EXTRA_WIDTH, 900 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1472, 900]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "main")?;
    let panel = &mut preview.gui.panel;
    panel.layout.lang = Lang::Tr;
    let level = panel.level.as_mut().unwrap();
    let mut pending = level.current.clone();
    let i = pending.doc.index("regent")?;
    pending.doc.nodes[i].transform.position[0] += 0.044;
    pending.selected = Some("regent".into());
    level.change(&mut target.engine, pending.clone(), true)?;
    let spec = pending.doc.nodes[i].vehicle.as_ref().unwrap();
    let cluster = spec.instruments.as_ref().unwrap();
    let hand = cluster.speedometer.as_ref().unwrap();
    let rim = cluster.steering_wheel.as_ref().unwrap();
    let revision = level.revision.clone();
    let eye = target.engine.editor_viewpoint();
    let count = target.engine.world().len();
    for _ in 0..15 {
        target.engine.render(&target.view, &[], [0.; 4], 1. / 30.)?;
        preview.paint(&target.engine, &target.view, false)?;
    }
    screenshot(&target, captures.join("editor-track.png"))?;
    let panel = &mut preview.gui.panel;
    let level = panel.level.as_mut().unwrap();
    level.studio_requested = true;
    level.set_running(&mut target.engine, true)?;
    panel.tools.editing = false;
    assert!(level.in_studio() && level.can_undo());
    let mut snap = Snapshot::default();
    let hinges = spec
        .panels
        .iter()
        .filter(|p| p.angle_deg != 0.)
        .collect::<Vec<_>>();
    assert_eq!(hinges.len(), 6);
    let dt = 1. / 30.;
    for (name, mode, camera, panels, light, en) in [
        ("body", Complete, 0, "", false, false),
        ("open", Complete, 0, "*", true, false),
        ("bay", Complete, 7, "hood", true, true),
        ("trunk", Complete, 8, "trunk", true, false),
        ("room", Complete, 6, "", true, false),
        ("plan", Section, 9, "", true, true),
        ("section-door", Section, 9, "front-left", true, false),
        ("chassis", Frame, 3, "", true, true),
        ("lamps", Complete, 1, "", true, false),
    ] {
        let panel = &mut preview.gui.panel;
        panel.layout.lang = if en { Lang::En } else { Lang::Tr };
        let stage = panel.level.as_mut().unwrap().ride.studio.as_mut().unwrap();
        stage.mode = mode;
        stage.paper = light;
        stage.brake = name == "lamps";
        stage.reverse = name == "lamps";
        stage.steer = if name == "room" { 0.12 } else { 0. };
        stage.panels.openings.clear();
        stage.inspect(camera, spec);
        if matches!(camera, 7 | 8) {
            assert_eq!(stage.panels.openings.len(), 1);
            assert_eq!(stage.panels.openings.get(panels), Some(&1.));
        }
        for piece in &hinges {
            if panels == "*" || panels == piece.id {
                stage.panels.openings.insert(piece.id.clone(), 1.);
            }
        }
        // Simulate a full hinge stroke, then let temporal history settle.
        for frame in 0..25 {
            let level = preview.gui.panel.level.as_mut().unwrap();
            let step = if frame < 12 { 1. / 12. } else { dt };
            level.drive(&mut target.engine, [0.; 4], [0.; 4], step)?;
            target.engine.render(&target.view, &[], [0.; 4], step)?;
            preview.paint(&target.engine, &target.view, false)?;
        }
        snap.sync(&target.engine);
        let find = |file: &str| {
            snap.objects
                .iter()
                .find(|o| o.path.as_deref() == Some(file))
        };
        assert_eq!(find(&hand.model).is_some(), mode != Frame);
        assert_eq!(find(&rim.model).is_some(), mode != Frame);
        for piece in &spec.panels {
            let hidden = mode == Frame || mode == Section && piece.cutaway;
            let item = find(&piece.model);
            assert_eq!(item.is_none(), hidden, "{name} {}", piece.id);
            if let Some(piece_mesh) = item {
                let pose = piece_mesh.pose();
                assert!(piece_mesh.loaded);
                let a = pose.rotation.into_iter().map(f32::abs).fold(0., f32::max);
                let expected = if panels == "*" || panels == piece.id {
                    piece.angle_deg.abs() as f32
                } else {
                    0.
                };
                assert!(
                    (a - expected).abs() < 0.2,
                    "{name}: {} {a}° instead of {expected}°",
                    piece.id
                );
                if let Some(ref upper) = piece.upper_model {
                    if mode == Complete {
                        let sash = find(upper).unwrap().pose();
                        assert_eq!(sash.rotation, pose.rotation);
                        assert_eq!(sash.position, pose.position);
                    } else {
                        assert!(find(upper).is_none())
                    }
                }
            }
        }
        let level = preview.gui.panel.level.as_ref().unwrap();
        let t = level.ride.telemetry().unwrap();
        assert!(t.speed.abs() < 0.1 && t.wheels.iter().all(|w| w.contact));
        if name == "lamps" {
            assert_eq!(t.gear, -1);
        }
        screenshot(&target, captures.join(format!("editor-{name}.png")))?;
    }
    let level = preview.gui.panel.level.as_mut().unwrap();
    level.set_running(&mut target.engine, false)?;
    assert_eq!(level.current.doc, pending.doc);
    assert_eq!(level.current.selected, pending.selected);
    assert_eq!(level.revision, revision);
    assert_eq!(target.engine.editor_viewpoint(), eye);
    assert_eq!(target.engine.world().len(), count);
    assert!(level.dirty() && level.can_undo());
    level.set_running(&mut target.engine, true)?;
    let id = target.engine.editor_vehicle(i as u32 + 1).unwrap();
    let hood = spec.panels.iter().find(|p| p.id == "hood").unwrap();
    level
        .ride
        .panels
        .entry(id.get())
        .or_default()
        .openings
        .insert(hood.id.clone(), 0.5);
    level.ride.camera = 5;
    for _ in 0..24 {
        let level = preview.gui.panel.level.as_mut().unwrap();
        level.drive(&mut target.engine, [1., 0., 0., 0.], [0.; 4], dt)?;
        target.engine.render(&target.view, &[], [0.; 4], dt)?;
        preview.paint(&target.engine, &target.view, false)?;
    }
    screenshot(&target, captures.join("editor-live-hood.png"))?;
    let level = preview.gui.panel.level.as_mut().unwrap();
    snap.sync(&target.engine);
    let rotation = |s: &Snapshot, model: &str| {
        s.objects
            .iter()
            .find(|o| o.path.as_deref() == Some(model))
            .unwrap()
            .pose()
            .rotation[0]
    };
    let chassis = spec.chassis.as_deref().unwrap();
    let opening = rotation(&snap, &hood.model) - rotation(&snap, chassis);
    assert!(
        (opening - hood.angle_deg as f32 * 0.5).abs() < 0.25,
        "live hinge {opening}"
    );
    level.ride.reset = true;
    level.drive(&mut target.engine, [0.; 4], [0.; 4], dt)?;
    target.engine.render(&target.view, &[], [0.; 4], dt)?;
    snap.sync(&target.engine);
    assert!(level.ride.panels.is_empty());
    assert!((rotation(&snap, &hood.model) - rotation(&snap, chassis)).abs() < 0.01);
    level.ride.camera = 5;
    let mut seat_error = 0_f64;
    for frame in 0..106 {
        let dt = [1. / 47., 1. / 30., 1. / 21., 1. / 29.][frame % 4];
        let level = preview.gui.panel.level.as_mut().unwrap();
        let keys = if frame >= 102 { 9. } else { 1. };
        level.drive(&mut target.engine, [keys, 0., 0., 0.], [0.; 4], dt)?;
        target.engine.render(&target.view, &[], [0.; 4], dt)?;
        snap.sync(&target.engine);
        let body = snap
            .objects
            .iter()
            .find(|o| o.path.as_deref() == Some(chassis))
            .unwrap()
            .pose();
        let [x, y, z] = body.rotation.map(|d| f64::from(d).to_radians());
        let q = glam::DQuat::from_euler(glam::EulerRot::YXZ, y, x, z);
        let eye = glam::DVec3::from_array(target.engine.editor_viewpoint().eye);
        let local = q.inverse() * (eye - glam::DVec3::from_array(body.position));
        let expected = glam::DVec3::from_array(rim.pivot) + glam::DVec3::new(0., 0.302, 0.557);
        seat_error = seat_error.max(local.distance(expected));
        preview.paint(&target.engine, &target.view, false)?;
    }
    snap.sync(&target.engine);
    let find = |file: &str| {
        snap.objects
            .iter()
            .find(|o| o.path.as_deref() == Some(file))
            .unwrap()
            .pose()
    };
    let t = preview
        .gui
        .panel
        .level
        .as_ref()
        .unwrap()
        .ride
        .telemetry()
        .unwrap();
    let angle = find(&hand.model).rotation[2];
    let steering = find(&rim.model).rotation[2];
    println!(
        "Regent / driver {:.2} m/s · speedometer {angle:.2}° · steering {steering:.2}°",
        t.speed
    );
    assert!(t.speed > 8. && angle < -20. && steering.abs() > 20.);
    println!("Seat / variable step · 106 frames · maximum drift {seat_error:.9} m");
    assert!(seat_error < 0.00002);
    screenshot(&target, captures.join("editor-driver.png"))?;
    let level = preview.gui.panel.level.as_mut().unwrap();
    level.set_running(&mut target.engine, false)?;
    level.step(&mut target.engine, false)?;
    assert!(!level.dirty());
    assert_eq!(fs::read(&path)?, original);
    Ok(())
}
