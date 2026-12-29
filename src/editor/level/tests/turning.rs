//! Feed actual intervals between acquired Metal frames into a controlled turn.
//! Measure relative motion from the displayed mesh, never the previous telemetry.
use super::*;
use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y};
use glam::{DQuat, DVec3};
use luma_engine::{editor_scene::Snapshot, input::Input};
use winit::dpi::{PhysicalPosition as Cursor, PhysicalSize};

#[test]
#[ignore = "requires Metal, disposable R07 and H15 drive intervals"]
fn turning_look_with_metal() -> crate::editor::Result<()> {
    let dir = std::path::PathBuf::from(std::env::var_os("LUMA_VEHICLE_TEST_PROJECT").unwrap())
        .canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var_os("LUMA_VEHICLE_CAPTURE").unwrap());
    let times: Vec<u64> = serde_json::from_slice(&fs::read(out.join("intervals.json"))?)?;
    let size = PhysicalSize::new(1472, 900);
    let mut target = Capture::new(size.width + EXTRA_WIDTH, size.height + EXTRA_HEIGHT)?;
    target
        .engine
        .set_editor_viewport([0, VIEW_Y, size.width, size.height]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "main")?;
    let mut report = vec![];
    let heading = |v: DVec3| v.x.atan2(-v.z);
    let wrap = |v: f64| v.sin().atan2(v.cos());
    for (view, seat) in [("chase", false), ("seat", true)] {
        for (side, key) in [("left", "KeyA"), ("right", "KeyD")] {
            let panel = &mut preview.gui.panel;
            let level = panel.level.as_mut().unwrap();
            level.set_running(&mut target.engine, true)?;
            panel.tools.editing = false;
            level.ride.camera = if seat { 5 } else { 0 };
            let spec = level.current.doc.nodes[0].vehicle.as_ref().unwrap();
            let chassis = spec.chassis.clone().unwrap();
            let pivot = spec
                .instruments
                .as_ref()
                .unwrap()
                .steering_wheel
                .as_ref()
                .unwrap()
                .pivot;
            let mut snap = Snapshot::default();
            let mut input = Input::default();
            assert!(target.engine.action_key("KeyW", true));
            assert!(target.engine.action_key(key, true));
            let mut last: Option<(DVec3, DVec3)> = None;
            let mut turn = 0.;
            let mut max_back = 0_f64;
            let mut max_yaw = 0_f64;
            let mut max_drift = 0_f64;
            let mut longest = 0_f64;
            let sign = if key == "KeyA" { -1. } else { 1. };
            let mut px = 0.;
            for (frame, us) in times.iter().enumerate() {
                // Deltas are physical pixels. Re-grab from a different point while
                // holding both keys and turning through the ±π heading discontinuity.
                match frame {
                    16 => {
                        input.motion(Cursor::new(735., 400.), 2.);
                        input.button(true);
                    }
                    17..=40 => {
                        px += sign * 10.;
                        input.motion(Cursor::new(735. + px, 400.), 2.);
                    }
                    41 => {
                        input.button(false);
                        input.motion(Cursor::new(571., 327.), 2.);
                    }
                    61 => input.button(true),
                    62..=85 => {
                        px -= sign * 10.;
                        input.motion(Cursor::new(571. + px - sign * 240., 327.), 2.);
                    }
                    86 => input.button(false),
                    _ => {}
                }
                let dt = (*us as f32 * 1e-6).min(0.1);
                let (pixels, extra) = input.take(dt, size);
                preview.gui.panel.level.as_mut().unwrap().drive(
                    &mut target.engine,
                    extra,
                    pixels,
                    dt,
                )?;
                target.engine.render(&target.view, &[], pixels, dt)?;
                snap.sync(&target.engine);
                let body = snap
                    .objects
                    .iter()
                    .find(|o| o.path.as_deref() == Some(chassis.as_str()))
                    .unwrap()
                    .pose();
                let pos = DVec3::from_array(body.position);
                let [x, y, z] = body.rotation.map(|d| f64::from(d).to_radians());
                let q = DQuat::from_euler(glam::EulerRot::YXZ, y, x, z);
                let forward = q * DVec3::NEG_Z;
                if let Some((prev, f)) = last {
                    let distance = (pos - prev).dot(f);
                    longest = longest.max(distance);
                    max_back = max_back.max(-distance);
                    turn += wrap(heading(forward) - heading(f));
                }
                last = Some((pos, forward));
                let camera = target.engine.editor_viewpoint();
                let eye = DVec3::from_array(camera.eye);
                let aim = DVec3::from_array(camera.target) - eye;
                let (local_angle, expected) = if seat {
                    (
                        heading(q.inverse() * aim),
                        pos + q * (DVec3::from_array(pivot) + DVec3::new(0., 0.302, 0.557)),
                    )
                } else {
                    let angle = heading(forward) + px / 320.;
                    (
                        heading(aim) - heading(forward),
                        pos + DVec3::new(-6.85 * angle.sin(), 1.86, 6.85 * angle.cos()),
                    )
                };
                let angle = wrap(local_angle - px / 320.).to_degrees().abs();
                max_yaw = max_yaw.max(angle);
                max_drift = max_drift.max(eye.distance(expected));
                preview.paint(&target.engine, &target.view, false)?;
                if frame == 56 {
                    screenshot(&target, out.join(format!("turn-{view}-{side}.png")))?;
                }
            }
            let level = preview.gui.panel.level.as_mut().unwrap();
            let speed = level.ride.telemetry().unwrap().speed;
            let row = serde_json::json!({"view":view,"key":key,"degrees":turn.to_degrees(),"speedMps":speed,"maxBackM":max_back,"longestStepM":longest,"maxYawErrorDeg":max_yaw,"maxDriftM":max_drift});
            println!("{row}");
            assert!(turn * sign > std::f64::consts::PI && speed > 2.);
            assert!(max_yaw < 0.001 && max_drift < 0.00003 && max_back < 0.001);
            report.push(row);
            target.engine.action_key("KeyW", false);
            target.engine.action_key(key, false);
            level.set_running(&mut target.engine, false)?;
            preview.gui.panel.tools.editing = true;
        }
    }
    fs::write(
        out.join("turning.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}
