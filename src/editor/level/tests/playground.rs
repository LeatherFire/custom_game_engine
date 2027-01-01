//! The same D1 mount, input and solver as Play. Static close-ups are taken
//! at fixed time with the parked rig, never counted as live performance.
use super::*;
use crate::editor::{Preview, theme::Lang};
use glam::{DQuat, DVec3};
use luma_engine::editor_scene::Viewpoint;

#[test]
#[ignore = "Metal, fresh R12 playground and capture folder"]
fn playground_with_metal() -> crate::editor::Result<()> {
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir(&out)?;
    let mut t = Capture::new(1280, 720)?;
    let mut report = Vec::new();
    for (prefix, car) in [("", "regent"), ("vela-", "coupe"), ("kora-", "kora")] {
        for station in ["left", "right", "side", "roof", "glass"] {
            let name = format!("{prefix}{station}");
            let path = dir.join(format!("scenes/{name}.luma.scene.json"));
            let original = fs::read(&path)?;
            let mut preview = Preview::new(&t.engine, 0, false, false)?;
            preview.document(&mut t.engine, &dir, &name)?;
            let panel = &mut preview.gui.panel;
            panel.layout.lang = Lang::Tr;
            let level = panel.level.as_mut().unwrap();
            level.current.selected = Some(car.into());
            let start = level.current.clone();
            let mask = start
                .doc
                .nodes
                .iter()
                .map(|node| !matches!(node.id.as_str(), "ramp" | "ball" | "weight"))
                .collect::<Vec<_>>();
            let scrape = matches!(station, "left" | "right");
            let side = station == "side";
            let sign = if station == "right" { 1. } else { -1. };
            let roof = station == "roof";
            let (aim, offset) = if scrape {
                (
                    DVec3::new(sign * 0.72, 0.10, 0.),
                    DVec3::new(sign * 3.94, 0.87, -0.97),
                )
            } else if side {
                (DVec3::new(-0.72, 0.25, -0.25), DVec3::new(-2.9, 0.8, -1.5))
            } else if roof {
                (DVec3::new(0., 0.55, 0.05), DVec3::new(-2.38, 2.32, -1.74))
            } else {
                (DVec3::new(0., 0.50, -0.76), DVec3::new(-0.90, 1.42, -2.46))
            };
            let id = t.engine.editor_vehicle(1).ok_or("no car")?;
            let inspection = |t: &mut Capture, tag: &str| -> crate::editor::Result<()> {
                let pose = t.engine.world().vehicle(id).unwrap().clone();
                let q = DQuat::from_array(pose.rotation);
                let focus = DVec3::from_array(pose.position) + q * aim;
                // Hide the striker only in the paired inspection views.
                t.engine.editor_isolate(Some(&mask));
                t.engine.editor_set_viewpoint(
                    Viewpoint {
                        eye: (focus + q * offset).to_array(),
                        target: focus.to_array(),
                        fov: 39.,
                    },
                    true,
                )?;
                for _ in 0..16 {
                    t.engine.editor_render(&t.view, &[], [0.; 4], 0., |_| {})?;
                }
                screenshot(t, out.join(format!("{name}-{tag}.png")))?;
                t.engine.editor_isolate(None);
                Ok(())
            };
            assert_eq!(t.engine.editor_body_marks(id), [None; 2]);
            inspection(&mut t, "before")?;
            level.set_running(&mut t.engine, true)?;
            panel.tools.editing = false;
            t.engine.action_key("KeyW", scrape);
            let mut travelled = 0.;
            for i in 0..100 {
                let dt = 1. / 15.;
                level.drive(&mut t.engine, [0.; 4], [0.; 4], dt)?;
                t.engine.render(&t.view, &[], [0.; 4], dt)?;
                let pose = t.engine.world().vehicle(id).unwrap().clone();
                travelled = -pose.position[2];
                if scrape && travelled > 41. || !scrape && i == if side { 42 } else { 26 } {
                    break;
                }
            }
            t.engine.action_key("KeyW", false);
            if scrape {
                assert!(travelled > 41., "{name} only {travelled}");
            }
            let pose = t.engine.world().vehicle(id).unwrap().clone();
            let marks = t.engine.editor_body_marks(id);
            level.record_telemetry(&t.engine);
            assert_eq!(level.ride.body_marks, marks);
            let mark = marks
                .into_iter()
                .flatten()
                .find(|m| {
                    if scrape {
                        m.scratch_m > 0.35 && m.position[0] * sign as f32 > 0.
                    } else {
                        m.dent > 0.2
                    }
                })
                .unwrap_or_else(|| panic!("{name} {marks:?}"));
            eprintln!("{name} marks={marks:?}");
            let metric=marks.into_iter().flatten().map(|m|serde_json::json!({"zone":format!("{:?}",m.zone),"point":m.position,"length":m.scratch_m,"severity":m.dent})).collect::<Vec<_>>();
            let d = pose.damage.as_ref().unwrap();
            assert!(!d.exploded && !d.disabled, "{name} {d:?}");
            report.push(serde_json::json!({"name":name,"marks":metric,"position":pose.position,"speed":pose.speed,"hits":d.hits,"amount":d.amount}));
            if !scrape {
                let focus = DVec3::from_array(pose.position) + aim;
                t.engine.editor_set_viewpoint(
                    Viewpoint {
                        eye: (focus + offset * 1.7).to_array(),
                        target: focus.to_array(),
                        fov: 39.,
                    },
                    true,
                )?;
                for _ in 0..16 {
                    t.engine.editor_render(&t.view, &[], [0.; 4], 0., |_| {})?;
                }
                screenshot(&t, out.join(format!("{name}-live.png")))?;
            }
            level.ride.inspect_mark(mark);
            level.ride.hide_loads = !scrape;
            for _ in 0..16 {
                level.drive(&mut t.engine, [0.; 4], [0.; 4], 0.)?;
                t.engine.render(&t.view, &[], [0.; 4], 0.)?;
            }
            screenshot(&t, out.join(format!("{name}-focus.png")))?;
            assert_eq!(t.engine.editor_body_marks(id), marks);
            level.recenter_ride();
            level.drive(&mut t.engine, [0.; 4], [0.; 4], 0.)?;
            inspection(&mut t, "after")?;
            level.set_running(&mut t.engine, false)?;
            panel.tools.editing = true;
            assert!(level.current == start && !level.dirty());
            assert_eq!(original, fs::read(&path)?);
            assert_eq!(t.engine.editor_body_marks(id), [None; 2]);
            inspection(&mut t, "restored")?;
            eprintln!("{name} {travelled:.1} m");
        }
    }
    fs::write(
        out.join("records.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}

#[test]
#[ignore = "Metal and a disposable R12 lab"]
fn inspect_playground_dashboard() -> crate::editor::Result<()> {
    use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, VIEW_Y};
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir(&out)?;
    let mut target = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "side")?;
    let panel = &mut preview.gui.panel;
    panel.layout.lang = Lang::Tr;
    let level = panel.level.as_mut().unwrap();
    level.set_running(&mut target.engine, true)?;
    panel.tools.editing = false;
    let dt = 1. / 30.;
    for _ in 0..86 {
        let level = preview.gui.panel.level.as_mut().unwrap();
        level.drive(&mut target.engine, [0.; 4], [0.; 4], dt)?;
        target.engine.render(&target.view, &[], [0.; 4], dt)?;
        preview.paint(&target.engine, &target.view, false)?;
    }
    let level = preview.gui.panel.level.as_mut().unwrap();
    let mark = level.ride.body_marks[0].ok_or("no mark in dashboard")?;
    assert!(mark.dent > 0.2);
    level.ride.inspect_mark(mark);
    level.ride.hide_loads = true;
    for (lang, name) in [
        (Lang::Tr, "inspection-tr.png"),
        (Lang::En, "inspection-en.png"),
    ] {
        preview.gui.panel.layout.lang = lang;
        for _ in 0..16 {
            let level = preview.gui.panel.level.as_mut().unwrap();
            level.drive(&mut target.engine, [0.; 4], [0.; 4], 0.)?;
            target.engine.render(&target.view, &[], [0.; 4], 0.)?;
            preview.paint(&target.engine, &target.view, false)?;
        }
        screenshot(&target, out.join(name))?;
    }
    let level = preview.gui.panel.level.as_mut().unwrap();
    level.recenter_ride();
    assert!(!level.ride.hide_loads);
    level.set_running(&mut target.engine, false)?;
    assert!(!level.dirty());
    Ok(())
}

#[test]
#[ignore = "Metal and a disposable R12 lab"]
fn playground_walls() -> crate::editor::Result<()> {
    use luma_engine::vehicle::ImpactZone;
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir(&out)?;
    let mut t = Capture::new(1280, 720)?;
    for name in ["main", "vela", "kora"] {
        let mut p = Preview::new(&t.engine, 0, false, false)?;
        p.document(&mut t.engine, &dir, name)?;
        let level = p.gui.panel.level.as_mut().unwrap();
        for (key, zone) in [("KeyW", ImpactZone::Front), ("KeyS", ImpactZone::Rear)] {
            level.set_running(&mut t.engine, true)?;
            let id = t.engine.editor_vehicle(1).ok_or("missing car")?;
            assert_eq!(t.engine.editor_body_marks(id), [None; 2]);
            assert!(t.engine.action_key(key, true));
            for _ in 0..180 {
                let dt = 1. / 15.;
                level.drive(&mut t.engine, [0.; 4], [0.; 4], dt)?;
                t.engine.render(&t.view, &[], [0.; 4], dt)?;
                if t.engine
                    .world()
                    .vehicle(id)
                    .unwrap()
                    .damage
                    .as_ref()
                    .unwrap()
                    .hits
                    > 0
                {
                    break;
                }
            }
            t.engine.action_key(key, false);
            let marks = t.engine.editor_body_marks(id);
            eprintln!("{name} {zone:?} {marks:?}");
            let mark = marks
                .into_iter()
                .flatten()
                .find(|m| m.zone == zone && m.dent > 0.)
                .ok_or("missing wall impact")?;
            level.ride.inspect_mark(mark);
            for _ in 0..14 {
                level.drive(&mut t.engine, [0.; 4], [0.; 4], 1. / 30.)?;
                t.engine.render(&t.view, &[], [0.; 4], 1. / 30.)?;
            }
            screenshot(&t, out.join(format!("{name}-{zone:?}.png")))?;
            level.set_running(&mut t.engine, false)?;
            assert!(!level.dirty());
        }
    }
    Ok(())
}
