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
    // Use the project's named actions without a fallback movement packet.
    assert!(target.engine.action_key("KeyW", true));
    for _ in 0..24 {
        let level = preview.gui.panel.level.as_mut().unwrap();
        level.drive(&mut target.engine, [0.; 4], [0.; 4], dt)?;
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
    target.engine.action_key("KeyW", false);
    assert!(target.engine.action_key("KeyR", true));
    level.drive(&mut target.engine, [0.; 4], [0.; 4], dt)?;
    target.engine.render(&target.view, &[], [0.; 4], dt)?;
    snap.sync(&target.engine);
    assert!(level.ride.panels.is_empty());
    assert!((rotation(&snap, &hood.model) - rotation(&snap, chassis)).abs() < 0.01);
    level.ride.camera = 5;
    target.engine.action_key("KeyR", false);
    target.engine.action_key("KeyW", true);
    let mut seat_error = 0_f64;
    for frame in 0..106 {
        let dt = [1. / 47., 1. / 30., 1. / 21., 1. / 29.][frame % 4];
        let level = preview.gui.panel.level.as_mut().unwrap();
        if frame == 102 {
            assert!(target.engine.action_key("KeyD", true));
        }
        level.drive(&mut target.engine, [0.; 4], [0.; 4], dt)?;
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

#[test]
#[ignore = "requires Metal and a disposable R07 project"]
fn pointer_look_with_metal() -> crate::editor::Result<()> {
    use luma_engine::input::Input;
    use winit::dpi::{PhysicalPosition as Cursor, PhysicalSize};
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let captures = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir_all(&captures)?;
    let size = PhysicalSize::new(1472, 900);
    let mut target = Capture::new(size.width + EXTRA_WIDTH, size.height + EXTRA_HEIGHT)?;
    target
        .engine
        .set_editor_viewport([0, VIEW_Y, size.width, size.height]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "main")?;
    preview.gui.panel.layout.lang = Lang::Tr;
    let mut report = Vec::new();
    // Review the same sampled frames as the orientation assertions. No
    // interpolation, cursor warp or simulated camera for the film.
    let mut film = std::env::var_os("LUMA_DRAG_MOVIE")
        .map(|_| fs::File::create_new(captures.join("orbit.rgba")))
        .transpose()?;
    for (name, camera, studio) in [("chase", 0, false), ("seat", 5, false), ("studio", 0, true)] {
        let panel = &mut preview.gui.panel;
        let level = panel.level.as_mut().unwrap();
        level.studio_requested = studio;
        level.set_running(&mut target.engine, true)?;
        panel.tools.editing = false;
        level.ride.camera = camera;
        assert_eq!(level.in_studio(), studio);
        let mut pointer = Input::default();
        let mut yaw = 0.;
        let mut delta = 0.;
        let mut worst: f64 = 0.;
        if !studio {
            assert!(target.engine.action_key("KeyW", true));
        }
        // W remains down. Cross a dock boundary on the first drag, release
        // and move freely before dragging back at a different refresh rate.
        for f in 0..128 {
            let dt = [1. / 120., 1. / 30., 1. / 47., 1. / 60.][f % 4];
            match f {
                24 => {
                    pointer.motion(Cursor::new(1470., 310.), 2.);
                    pointer.button(true);
                }
                25..=48 => {
                    pointer.motion(Cursor::new(1470. + (f - 24) as f64 * 10., 310.), 2.);
                    delta += 10.;
                }
                49 => {
                    pointer.button(false);
                    pointer.motion(Cursor::new(421., 415.), 2.);
                }
                58 => pointer.button(true),
                59..=78 => {
                    pointer.motion(Cursor::new(421. - (f - 58) as f64 * 12., 415.), 2.);
                    delta -= 12.;
                }
                79 => pointer.button(false),
                102 => pointer.button(true),
                103 => {
                    pointer.motion(Cursor::new(261., 455.), 2.);
                    pointer.zoom = 180.;
                    delta = 80.;
                }
                104 => pointer.button(false),
                110 => {
                    // Same camera-only reset as the toolbar. It must leave
                    // the current shot, body state and held gas alone.
                    pointer.reset_pointer();
                    let level = preview.gui.panel.level.as_mut().unwrap();
                    assert!(level.recenter_ride());
                    assert_eq!(level.ride.camera, camera);
                    if !studio {
                        assert!(target.engine.input_actions().held("throttle"));
                    }
                    target.engine.reset_frame_history();
                    delta = 0.;
                }
                _ => {}
            }
            let (pixels, extra) = pointer.take(dt, size);
            let level = preview.gui.panel.level.as_mut().unwrap();
            level.drive(&mut target.engine, extra, pixels, dt)?;
            target.engine.render(&target.view, &[], pixels, dt)?;
            preview.paint(&target.engine, &target.view, false)?;
            let view = target.engine.editor_viewpoint();
            let dir = glam::DVec3::from_array(view.target) - glam::DVec3::from_array(view.eye);
            let heading = dir.x.atan2(-dir.z);
            if f == 24 {
                yaw = heading;
            }
            if f >= 24 {
                let error = heading - yaw - delta / 320.;
                let err_deg = error.sin().atan2(error.cos()).to_degrees().abs();
                worst = worst.max(err_deg);
                assert!(
                    err_deg < 0.15,
                    "{name} frame {f} {delta} px error {err_deg}°"
                );
            }
            if (12..=101).contains(&f)
                && let Some(output) = &mut film
            {
                use std::io::Write;
                output.write_all(&target.read()?)?;
            }
            if let Some(s) = match f {
                24 => Some("start"),
                57 => Some("look"),
                101 => Some("return"),
                127 => Some("reset"),
                _ => None,
            } {
                screenshot(&target, captures.join(format!("{name}-{s}.png")))?;
            }
        }
        let level = preview.gui.panel.level.as_mut().unwrap();
        let speed = level.ride.telemetry().unwrap().speed;
        if !studio {
            assert!(speed > 2.0);
        }
        report.push(serde_json::json!({"view":name,"maxErrorDeg":worst,"speedMps":speed,"frames":128,"reset":true}));
        target.engine.action_key("KeyW", false);
        level.set_running(&mut target.engine, false)?;
        preview.gui.panel.tools.editing = true;
    }
    println!("Pointer · {report:?}");
    fs::write(
        captures.join("drag.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}

#[test]
#[ignore = "requires Metal, a disposable R07 project and a real H15 idle trace"]
fn timing_history_with_metal() -> crate::editor::Result<()> {
    use crate::editor::dock::Tab;
    #[derive(serde::Deserialize)]
    struct Interval {
        age: u64,
        us: [u64; 6],
        #[serde(rename = "surfaceUs")]
        surface: u64,
    }
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let captures = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir_all(&captures)?;
    let frames: Vec<Interval> =
        serde_json::from_slice(&fs::read(std::env::var("LUMA_VEHICLE_TIMING")?)?)?;
    // Replay 240 measured frames including the longest drawable wait after
    // warm-up. This is a frozen history, independent of the offline render.
    let start = frames
        .iter()
        .position(|f| f.age >= 5_000_000)
        .ok_or("short trace")?;
    let peak = frames
        .iter()
        .enumerate()
        .skip(start)
        .max_by_key(|(_, f)| f.surface)
        .unwrap()
        .0;
    let begin = peak
        .saturating_sub(120)
        .min(frames.len().saturating_sub(240))
        .max(start);
    let mut target = Capture::new(1472 + EXTRA_WIDTH, 900 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1472, 900]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "main")?;
    let panel = &mut preview.gui.panel;
    panel.tab(Tab::Stats);
    for frame in &frames[begin..begin + 240] {
        panel.rates.record(
            frame.us.iter().sum::<u64>() as f32 / 1e6,
            frame.surface as f32 / 1e6,
            frame.us[2..].iter().sum::<u64>() as f32 / 1e6,
        );
    }
    panel.rates.hold(true);
    panel.rates.standby = true;
    for _ in 0..64 {
        target.engine.render(&target.view, &[], [0.; 4], 0.)?;
    }
    for (lang, file, scenes) in [
        (Lang::Tr, "timing-tr.png", false),
        (Lang::En, "timing-en.png", false),
        (Lang::Tr, "picker-tr.png", true),
        (Lang::En, "picker-en.png", true),
    ] {
        if scenes {
            preview.gui.panel.tab(Tab::Content);
            preview.gui.panel.open_scenes();
        }
        preview.gui.panel.layout.lang = lang;
        // RawInput advances by 1/60 per draw. Let the foreground popup
        // finish its opening animation in both language captures.
        for _ in 0..if scenes { 16 } else { 3 } {
            preview.gui.drawn = None;
            target.engine.render(&target.view, &[], [0.; 4], 0.)?;
            preview.paint(&target.engine, &target.view, false)?;
        }
        screenshot(&target, captures.join(file))?;
    }
    println!("Stats · frames {begin}..{} · peak {peak}", begin + 240);
    Ok(())
}

// Run the editable impact document through the native preview, not a demo
// player. Keep W down through the collision and the mapped reset.
#[test]
#[ignore = "requires Metal and a disposable vehicle project with an impact scene"]
fn impact_preview_with_metal() -> crate::editor::Result<()> {
    crash_preview(false)
}

#[test]
#[ignore = "requires Metal and a disposable impact project"]
fn wheel_impact_preview_with_metal() -> crate::editor::Result<()> {
    crash_preview(true)
}

fn crash_preview(tyres: bool) -> crate::editor::Result<()> {
    let prefix = if tyres { "tyre" } else { "editor" };
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let captures = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir_all(&captures)?;
    let path = dir.join("scenes/impact.luma.scene.json");
    let original = fs::read(&path)?;
    let mut target = Capture::new(1472 + EXTRA_WIDTH, 900 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1472, 900]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "impact")?;
    let level = preview.gui.panel.level.as_mut().unwrap();
    let cars = level
        .current
        .doc
        .nodes
        .iter()
        .filter(|o| o.vehicle.is_some())
        .map(|o| o.id.clone())
        .collect::<Vec<_>>();
    assert!(!cars.is_empty());
    let dt = 1. / 30.;
    for car in &cars {
        let panel = &mut preview.gui.panel;
        panel.layout.lang = if car == "coupe" { Lang::En } else { Lang::Tr };
        let level = panel.level.as_mut().unwrap();
        level.current.selected = Some(car.clone());
        let starting = level.current.clone();
        let eye = target.engine.editor_viewpoint();
        level.set_running(&mut target.engine, true)?;
        panel.tools.editing = false;
        let driver = target
            .engine
            .editor_vehicle(starting.doc.index(car)? as u32 + 1)
            .unwrap();
        assert!(target.engine.action_key("KeyW", true));
        if tyres {
            level.ride.camera = 3;
            level.ride.wheel = 0;
        }
        let mut collision = None;
        let mut samples = Vec::new();
        for frame in 0..600 {
            let age = collision.map_or(-1, |f: i32| frame - f);
            if matches!(age, 90 | 91) {
                assert!(target.engine.action_key("KeyR", age == 90));
            }
            if tyres {
                let speed = target.engine.world().vehicle(driver).unwrap().speed;
                let gas = age >= 91 || (age < 0 && speed < 13.9);
                target.engine.action_key("KeyW", gas);
            }
            let pixels = if !tyres && (22..63).contains(&frame) {
                [if car == "kora" { -6. } else { 6. }, 0., 0., 0.]
            } else {
                [0.; 4]
            };
            let level = preview.gui.panel.level.as_mut().unwrap();
            if tyres && frame == 20 {
                let spec = starting.doc.nodes[starting.doc.index(car)?]
                    .vehicle
                    .as_ref()
                    .unwrap();
                level.ride.wheel_side_view(&spec.wheels[0]);
            }
            level.drive(&mut target.engine, [0.; 4], pixels, dt)?;
            target.engine.render(&target.view, &[], pixels, dt)?;
            preview.paint(&target.engine, &target.view, false)?;
            let level = preview.gui.panel.level.as_ref().unwrap();
            let t = target.engine.world().vehicle(driver).unwrap().clone();
            let d = t.damage.as_ref().unwrap();
            if collision.is_none() && d.hits != 0 {
                collision = Some(frame);
            }
            let shot = match age {
                10 => Some("hit"),
                76 => Some(if tyres { "flat" } else { "disabled" }),
                116 => Some("reset"),
                _ => None,
            };
            if let Some(name) = shot {
                // The dashboard is painted from the current telemetry. It
                // must agree with the simulated chassis, not a detached prop.
                assert_eq!(level.ride.telemetry().unwrap().damage.as_ref(), Some(d));
                if age == 116 {
                    assert!(
                        d.hits == 0
                            && d.amount == 0.
                            && !d.disabled
                            && !d.exploded
                            && !d.smoking
                            && t.speed > 1.
                    );
                    assert!(d.detached_panels.is_empty() && d.detached_wheels.is_empty());
                    assert!(
                        t.wheels
                            .iter()
                            .all(|w| w.pressure == 1. && w.rim_damage == 0. && w.toe_offset == 0.)
                    );
                } else if tyres {
                    assert!(!d.disabled && !d.exploded && d.smoking && t.rpm > 0.);
                    assert!(d.detached_wheels.is_empty());
                    assert!(t.wheels[..2].iter().all(|w| w.pressure < 1.
                        && w.rim_damage > 0.
                        && w.toe_offset.abs() > 0.01));
                    assert!(
                        t.wheels[2..]
                            .iter()
                            .all(|w| w.pressure == 1. && w.rim_damage == 0. && w.toe_offset == 0.)
                    );
                    assert_eq!(level.ride.telemetry().unwrap().wheels, t.wheels);
                } else {
                    assert!(d.disabled && d.exploded && d.smoking && t.rpm == 0.);
                    assert!(!d.detached_panels.is_empty() && !d.detached_wheels.is_empty());
                }
                for other in cars.iter().filter(|other| *other != car) {
                    let other_id = target
                        .engine
                        .editor_vehicle(starting.doc.index(other)? as u32 + 1)
                        .unwrap();
                    let world = target.engine.world();
                    assert_eq!(
                        world
                            .vehicle(other_id)
                            .unwrap()
                            .damage
                            .as_ref()
                            .unwrap()
                            .hits,
                        0
                    );
                }
                screenshot(&target, captures.join(format!("{prefix}-{car}-{name}.png")))?;
                let mut row = serde_json::json!({"frame":frame,"stage":name,"speed":t.speed,"rpm":t.rpm,"damage":d});
                if tyres {
                    row["wheels"] = serde_json::json!(t.wheels);
                }
                samples.push(row);
            }
            if age == 116 {
                break;
            }
        }
        assert_eq!(samples.len(), 3, "{car} did not reach the wall");
        target.engine.action_key("KeyW", false);
        let panel = &mut preview.gui.panel;
        let level = panel.level.as_mut().unwrap();
        level.set_running(&mut target.engine, false)?;
        panel.tools.editing = true;
        assert!(level.current == starting);
        assert!(!level.dirty() && !level.live_vehicle());
        assert_eq!(target.engine.editor_viewpoint(), eye);
        assert_eq!(fs::read(&path)?, original);
        fs::write(
            captures.join(format!("{prefix}-{car}.json")),
            serde_json::to_vec_pretty(&samples)?,
        )?;
    }
    Ok(())
}
