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
            assert_eq!(
                t.engine.editor_body_marks(id),
                [None; luma_engine::vehicle::MAX_BODY_MARKS]
            );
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
            assert_eq!(
                t.engine.editor_body_marks(id),
                [None; luma_engine::vehicle::MAX_BODY_MARKS]
            );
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
            assert_eq!(
                t.engine.editor_body_marks(id),
                [None; luma_engine::vehicle::MAX_BODY_MARKS]
            );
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

#[test]
#[ignore = "Metal, fresh R13 playground and capture folder"]
fn playground_multi() -> crate::editor::Result<()> {
    use luma_engine::vehicle::{ImpactZone, MAX_BODY_MARKS};
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir(&out)?;
    let mut t = Capture::new(1280, 720)?;
    let mut report = Vec::new();
    for name in ["multi", "vela-multi", "kora-multi"] {
        let path = dir.join(format!("scenes/{name}.luma.scene.json"));
        let original = fs::read(&path)?;
        let mut preview = Preview::new(&t.engine, 0, false, false)?;
        preview.document(&mut t.engine, &dir, name)?;
        let panel = &mut preview.gui.panel;
        let level = panel.level.as_mut().unwrap();
        let id = t.engine.editor_vehicle(1).ok_or("missing car")?;
        let mask = level
            .current
            .doc
            .nodes
            .iter()
            .map(|n| !n.body.as_ref().is_some_and(|b| b.dynamic))
            .collect::<Vec<_>>();
        assert_eq!(mask.iter().filter(|&&visible| !visible).count(), 8);
        assert_eq!(t.engine.editor_body_marks(id), [None; MAX_BODY_MARKS]);
        if name == "multi" {
            for _ in 0..16 {
                t.engine.editor_render(&t.view, &[], [0.; 4], 0., |_| {})?;
            }
            screenshot(&t, out.join("multi-layout.png"))?;
        }
        // The same rest-space camera sees both the undamaged and dented
        // door. Hide only moving loads in these inspection frames.
        let inspect = |t: &mut Capture, side: f64, tag: &str| -> crate::editor::Result<()> {
            let pose = t.engine.world().vehicle(id).unwrap().clone();
            let q = DQuat::from_array(pose.rotation);
            let focus = DVec3::from_array(pose.position) + q * DVec3::new(side * 0.70, 0.08, 0.);
            // Orbit up at roughly the same distance to clear the fixed
            // runout on the raised Kora banks. Keep that geometry visible.
            let offset = if name == "kora-multi" {
                DVec3::new(side * 3.42, 2.52, -0.66)
            } else {
                DVec3::new(side * 4.23, 0.99, -0.66)
            };
            let eye = focus + q * offset;
            t.engine.editor_isolate(Some(&mask));
            t.engine.editor_set_viewpoint(
                Viewpoint {
                    eye: eye.to_array(),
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
        inspect(&mut t, -1., "before")?;
        level.set_running(&mut t.engine, true)?;
        panel.tools.editing = false;
        let mut events = Vec::new();
        let mut seen = 0;
        for frame in 1..=57 {
            let dt = 1. / 15.;
            level.drive(&mut t.engine, [0.; 4], [0.; 4], dt)?;
            t.engine.render(&t.view, &[], [0.; 4], dt)?;
            let count = t.engine.editor_body_marks(id).iter().flatten().count();
            if count > seen {
                events.push([frame, count]);
                seen = count;
            }
            if frame == 36 {
                screenshot(&t, out.join(format!("{name}-live.png")))?;
            }
        }
        let marks = t.engine.editor_body_marks(id);
        eprintln!("{name} {events:?} {marks:?}");
        level.record_telemetry(&t.engine);
        assert_eq!(level.ride.body_marks, marks);
        inspect(&mut t, -1., "left")?;
        inspect(&mut t, 1., "right")?;
        assert_eq!(t.engine.editor_body_marks(id), marks);
        for zone in [ImpactZone::Left, ImpactZone::Right] {
            let struck = [-1.68, -0.56, 0.56, 1.68]
                .into_iter()
                .filter(|&z| {
                    marks
                        .iter()
                        .flatten()
                        .any(|m| m.zone == zone && m.dent > 0.15 && (m.position[2] - z).abs() < 0.2)
                })
                .count();
            assert!(struck >= 3, "{name} {zone:?} hit just {struck} lanes");
        }
        assert!(events.len() >= 3);
        let vehicle = t.engine.world().vehicle(id).unwrap().clone();
        let damage = vehicle.damage.unwrap();
        assert_eq!(damage.hits, 0);
        assert_eq!(damage.amount, 0.);
        let rows = marks
            .into_iter()
            .flatten()
            .map(|m| {
                serde_json::json!({
                    "zone": format!("{:?}",m.zone), "point": m.position,
                    "length": m.scratch_m, "severity": m.dent,
                })
            })
            .collect::<Vec<_>>();
        report.push(serde_json::json!({
            "name": name, "marks": rows, "frameAndCount": events, "hz": 15,
            "hits": damage.hits, "amount": damage.amount,
        }));
        level.ride.reset = true;
        level.drive(&mut t.engine, [0.; 4], [0.; 4], 0.)?;
        assert_eq!(t.engine.editor_body_marks(id), [None; MAX_BODY_MARKS]);
        inspect(&mut t, -1., "reset")?;
        level.set_running(&mut t.engine, false)?;
        assert!(!level.dirty());
        assert_eq!(original, fs::read(&path)?);
    }
    fs::write(
        out.join("records.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    drop(t);
    inspect_multi_dashboard(&dir, &out)
}

// Submit full offscreen renders at a stopped simulation clock. The interval
// includes CPU submission and final GPU completion, not presentation or UI.
#[test]
#[ignore = "Metal, fresh R13 playground and capture folder"]
fn playground_draw_cost() -> crate::editor::Result<()> {
    const WARM: usize = 16;
    const DRAWS: usize = 100;
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir(&out)?;
    let mut t = Capture::new(1280, 720)?;
    let mut preview = Preview::new(&t.engine, 0, false, false)?;
    preview.document(&mut t.engine, &dir, "multi")?;
    let panel = &mut preview.gui.panel;
    let level = panel.level.as_mut().unwrap();
    let mask = level
        .current
        .doc
        .nodes
        .iter()
        .map(|n| !n.body.as_ref().is_some_and(|b| b.dynamic))
        .collect::<Vec<_>>();
    assert_eq!(mask.iter().filter(|&&v| !v).count(), 8);
    level.set_running(&mut t.engine, true)?;
    panel.tools.editing = false;
    let id = t.engine.editor_vehicle(1).ok_or("missing Regent")?;
    let camera = Viewpoint {
        eye: [-4.93, 1.696, -0.66],
        target: [-0.70, 0.706, 0.],
        fov: 39.,
    };
    let mut rows = Vec::new();
    let mut first = None;
    // Allow the suspension to settle before the first strike. Continue the
    // same rollout to frame 57, as in the separate multi-impact inspection.
    for (tag, steps, expected) in [("clean", 20, 0), ("dented", 37, 8)] {
        for _ in 0..steps {
            let dt = 1. / 15.;
            level.drive(&mut t.engine, [0.; 4], [0.; 4], dt)?;
            t.engine.render(&t.view, &[], [0.; 4], dt)?;
        }
        let marks = t.engine.editor_body_marks(id);
        assert_eq!(marks.iter().flatten().count(), expected);
        t.engine.editor_isolate(Some(&mask));
        t.engine.editor_set_viewpoint(camera, true)?;
        for _ in 0..WARM {
            t.engine.editor_render(&t.view, &[], [0.; 4], 0., |_| {})?;
        }
        let actual = t.engine.editor_viewpoint();
        let pose = t.engine.world().vehicle(id).unwrap().clone();
        let p = DVec3::from_array(pose.position);
        let q = DQuat::from_array(pose.rotation);
        let (ref_p, ref_q, ref_camera) = *first.get_or_insert((p, q, actual));
        assert_eq!(actual, ref_camera);
        t.engine.device.poll(wgpu::PollType::Wait)?;
        let start = std::time::Instant::now();
        for _ in 0..DRAWS {
            t.engine.editor_render(&t.view, &[], [0.; 4], 0., |_| {})?;
        }
        t.engine.device.poll(wgpu::PollType::Wait)?;
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.;
        assert_eq!(t.engine.editor_viewpoint(), actual);
        assert_eq!(t.engine.editor_body_marks(id), marks);
        assert_eq!(
            t.engine.world().vehicle(id).unwrap().position,
            pose.position
        );
        let row = serde_json::json!({
            "state":tag, "marks":expected, "camera":actual,
            "position":pose.position, "rotation":pose.rotation,
            "shiftMm": p.distance(ref_p)*1000., "turnDeg":q.angle_between(ref_q).to_degrees(),
            "totalMs":elapsed_ms, "msPerDraw":elapsed_ms / DRAWS as f64,
        });
        eprintln!("{row}");
        rows.push(row);
        screenshot(&t, out.join(format!("{tag}.png")))?;
        t.engine.editor_isolate(None);
    }
    level.set_running(&mut t.engine, false)?;
    assert!(!level.dirty());
    let report = serde_json::json!({
        "scene":"multi", "size":[1280,720], "warmup":WARM, "draws":DRAWS,
        "method":"offscreen wall time with queue drain, dt=0, dynamic props hidden",
        "samples":rows,
    });
    fs::write(out.join("cost.json"), serde_json::to_vec_pretty(&report)?)?;
    Ok(())
}

fn inspect_multi_dashboard(
    dir: &std::path::Path,
    out: &std::path::Path,
) -> crate::editor::Result<()> {
    use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, VIEW_Y};
    use luma_engine::vehicle::ImpactZone;
    let mut target = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, dir, "multi")?;
    let panel = &mut preview.gui.panel;
    panel.layout.lang = Lang::Tr;
    let level = panel.level.as_mut().unwrap();
    level.set_running(&mut target.engine, true)?;
    panel.tools.editing = false;
    for _ in 0..57 {
        let dt = 1. / 15.;
        level.drive(&mut target.engine, [0.; 4], [0.; 4], dt)?;
        target.engine.render(&target.view, &[], [0.; 4], dt)?;
    }
    level.record_telemetry(&target.engine);
    let marks = level.ride.body_marks;
    for (zone, lang, tag) in [
        (ImpactZone::Left, Lang::Tr, "tr"),
        (ImpactZone::Right, Lang::En, "en"),
    ] {
        let mark = marks
            .into_iter()
            .skip(2)
            .flatten()
            .filter(|m| m.zone == zone && m.dent > 0.)
            .max_by(|a, b| a.dent.total_cmp(&b.dent))
            .ok_or("no secondary mark")?;
        preview.gui.panel.layout.lang = lang;
        let level = preview.gui.panel.level.as_mut().unwrap();
        level.ride.inspect_mark(mark);
        if lang == Lang::Tr {
            level.ride.hide_loads = true;
        }
        assert!(level.ride.hide_loads);
        for _ in 0..16 {
            let level = preview.gui.panel.level.as_mut().unwrap();
            level.drive(&mut target.engine, [0.; 4], [0.; 4], 0.)?;
            target.engine.render(&target.view, &[], [0.; 4], 0.)?;
            preview.paint(&target.engine, &target.view, false)?;
        }
        screenshot(&target, out.join(format!("multi-panel-{tag}.png")))?;
    }
    let level = preview.gui.panel.level.as_mut().unwrap();
    level.set_running(&mut target.engine, false)?;
    assert!(!level.dirty());
    Ok(())
}

// Use the editor's own drive actions, preview, fixed step and Reset command.
// The two trials only diverge after the first accepted impact.
#[test]
#[ignore = "Metal, new R15 playground and unused output directory"]
fn playground_mechanics() -> crate::editor::Result<()> {
    use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, VIEW_Y};
    let dir =
        std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_TEST_PROJECT")?).canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var("LUMA_VEHICLE_CAPTURE")?);
    fs::create_dir(&out)?;
    let mut t = Capture::new(1280 + EXTRA_WIDTH, 720 + EXTRA_HEIGHT)?;
    t.engine.set_editor_viewport([0, VIEW_Y, 1280, 720]);
    let mut records = Vec::new();
    for name in ["mechanics", "vela-mechanics", "kora-mechanics"] {
        let path = dir.join(format!("scenes/{name}.luma.scene.json"));
        let original = fs::read(&path)?;
        let mut first = None;
        for idle in [false, true] {
            let mut preview = Preview::new(&t.engine, 0, false, false)?;
            preview.document(&mut t.engine, &dir, name)?;
            preview.gui.panel.layout.lang = if idle { Lang::En } else { Lang::Tr };
            preview
                .gui
                .panel
                .level
                .as_mut()
                .unwrap()
                .set_running(&mut t.engine, true)?;
            preview.gui.panel.tools.editing = false;
            let id = t.engine.editor_vehicle(1).ok_or("missing car")?;
            assert!(t.engine.action_key("KeyW", true));
            let mut start = None;
            let mut warning = None;
            let mut stopped = None;
            let mut rows = Vec::new();
            for frame in 0..320 {
                let dt = 1. / 15.;
                let level = preview.gui.panel.level.as_mut().unwrap();
                level.drive(&mut t.engine, [0.; 4], [0.; 4], dt)?;
                t.engine.render(&t.view, &[], [0.; 4], dt)?;
                let pose = t.engine.world().vehicle(id).unwrap().clone();
                let d = pose.damage.as_ref().unwrap();
                let sys = d.systems.as_ref().unwrap();
                if d.hits == 0 {
                    continue;
                }
                let initial = start.is_none();
                let ticks = frame - *start.get_or_insert(frame);
                if initial {
                    eprintln!("{name} idle={idle} frame={frame} {d:?}");
                    assert!(!d.disabled && sys.cooling > 0.5);
                    let strength = *first.get_or_insert(d.last_impact_mps);
                    assert!((strength - d.last_impact_mps).abs() < 0.01);
                    if idle {
                        t.engine.action_key("KeyW", false);
                    }
                }
                let alert = sys.temperature_c >= 108. && warning.is_none();
                if alert {
                    warning = Some(ticks)
                }
                if d.disabled {
                    stopped = Some(ticks)
                }
                if alert || d.disabled || ticks % 15 == 0 {
                    rows.push(serde_json::json!({"tick":ticks,"temperature":sys.temperature_c,"power":sys.power,"rpm":pose.rpm,"speed":pose.speed,"hits":d.hits,"disabled":d.disabled}));
                }
                if alert || d.disabled || idle && ticks == 225 {
                    let tag = if idle {
                        "idle"
                    } else if d.disabled {
                        "stop"
                    } else {
                        "hot"
                    };
                    level.record_telemetry(&t.engine);
                    for _ in 0..3 {
                        preview.paint(&t.engine, &t.view, false)?;
                    }
                    screenshot(&t, out.join(format!("{name}-{tag}.png")))?;
                    eprintln!(
                        "{name} {tag} t={} T={} power={}",
                        ticks as f64 / 15.,
                        sys.temperature_c,
                        sys.power
                    );
                }
                if d.disabled || ticks >= 225 {
                    assert!(!d.exploded && d.hits == 1);
                    if !idle {
                        assert_eq!(pose.rpm, 0.);
                        assert_eq!(sys.power, 0.);
                    }
                    break;
                }
            }
            t.engine.action_key("KeyW", false);
            assert!(start.is_some());
            assert_eq!(warning.is_none(), idle);
            assert_eq!(stopped.is_none(), idle);
            let level = preview.gui.panel.level.as_mut().unwrap();
            level.ride.reset = true;
            level.drive(&mut t.engine, [0.; 4], [0.; 4], 0.)?;
            let reset = t
                .engine
                .world()
                .vehicle(id)
                .unwrap()
                .damage
                .clone()
                .unwrap();
            let clean = reset.systems.as_ref().unwrap();
            assert_eq!((reset.hits, clean.temperature_c, clean.power), (0, 88., 1.));
            assert!(!reset.disabled && !reset.smoking);
            records.push(serde_json::json!({"scene":name,"idle":idle,"hz":15,"initialDelta":first,"warning":warning,"stopped":stopped,"trace":rows,"reset":reset}));
            level.set_running(&mut t.engine, false)?;
            assert!(!level.dirty());
            assert_eq!(original, fs::read(&path)?);
        }
    }
    fs::write(
        out.join("systems.json"),
        serde_json::to_vec_pretty(&records)?,
    )?;
    Ok(())
}
