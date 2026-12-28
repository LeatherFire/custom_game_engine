//! Regent LX, a tour of the editable studio. Render each frame from the
//! running vehicle; only the camera, controls and choice of assemblies vary.
use super::{
    reel::encoder,
    stage::BodyView,
    support::{Capture, Result},
};
use glam::DVec3;
use luma_engine::game::{CameraLook, CameraSettings, Commands, Drive, VehicleSpec};
use std::{fs, io::Write, path::Path};

const CUTS: [i32; 12] = [66, 120, 72, 108, 81, 75, 90, 81, 90, 84, 117, 96];

struct Shot {
    eye: [f64; 3],
    aim: [f64; 3],
    lens_mm: f32,
    f_stop: Option<f32>,
    drive: Drive,
}

fn shot(i: usize, t: f64, frame: i32) -> Shot {
    // Lightly ease the dolly at the edits, without easing mechanical time.
    let t = t * (0.38 + 0.62 * t * (3. - 2. * t));
    let mut drive = Drive {
        handbrake: 1.,
        ..Default::default()
    };
    let turn = (t * std::f64::consts::PI).sin().powi(2);
    let (eye, aim, lens_mm, f_stop) = match i {
        0 => (
            [-1.44 + 0.789 * t, 0.917 + 0.092 * t, -3.81 - 0.133 * t],
            [-0.594 + 0.219 * t, 0.712, -2.449],
            58.,
            Some(7.1),
        ),
        1 => {
            let a = 0.134 + t * 0.978;
            let r = 10.33 + t * 1.64;
            (
                [-r * a.sin(), 1.073 + 0.91 * t, -r * a.cos()],
                [0., 0.79, -0.22 + t * 0.14],
                70.,
                None,
            )
        }
        2 => {
            drive.steer = -0.68 * turn;
            (
                [-2.423 + 0.083 * t, 0.537 - 0.153 * t, -2.193 + 0.85 * t],
                [-0.823, 0.372, -1.586],
                41.,
                Some(7.1),
            )
        }
        3 => {
            let a = 1.067 - 0.548 * t;
            let r = 11.35;
            (
                [-r * a.sin(), 2.53 + 1.951 * t, -r * a.cos()],
                [0., 0.94, -0.073],
                57.,
                None,
            )
        }
        4 => (
            [0.45 - 0.883 * t, 2.817 + 0.318 * t, -3.855 + 0.312 * t],
            [0.06 - 0.12 * t, 0.848, -1.815 + 0.14 * t],
            49.,
            Some(9.),
        ),
        5 => (
            [-2.269 + 0.521 * t, 1.287 + 0.05 * t, 0.061 - 0.268 * t],
            [-0.307, 0.846, -0.283 - 0.079 * t],
            26.,
            Some(9.),
        ),
        6 => (
            [-0.113 + 0.255 * t, 1.217 - 0.052 * t, 0.208 - 0.08 * t],
            [-0.071 + 0.082 * t, 0.933, -0.797],
            15.62,
            None,
        ),
        7 => {
            drive.steer = -0.169 * turn;
            drive.gear = Some(if frame < 12 {
                1
            } else if frame < 38 {
                0
            } else {
                -1
            });
            (
                [-0.412 + 0.039 * t, 1.083, -0.016 - 0.029 * t],
                [-0.398, 0.934, -0.711],
                39.,
                None,
            )
        }
        8 => {
            drive.gear = Some(-1);
            drive.brake = f64::from((14..76).contains(&frame));
            (
                [1.88 - 1.478 * t, 1.36 + 0.825 * t, 4.643 - 0.45 * t],
                [0.162 - 0.16 * t, 0.758 + 0.094 * t, 2.17 - 0.182 * t],
                35.,
                Some(8.),
            )
        }
        9 => (
            [-3.335 + 2.992 * t, 11.864, 0.0],
            [0., 0.764, 0.],
            70.,
            None,
        ),
        10 => {
            let a = 1.167 - 0.782 * t;
            let r = 6.715 - 0.89 * t;
            drive.steer = 0.74 * turn;
            (
                [-r * a.sin(), 4.67 - 1.62 * t, -r * a.cos()],
                [0., 0.447, -0.249],
                42.,
                None,
            )
        }
        _ => {
            let a = 1.13 - t * 0.677;
            let r = 11.68 - 0.885 * t;
            drive.brake = f64::from(frame >= 45);
            (
                [r * a.sin(), 1.97 - 0.976 * t, r * a.cos()],
                [0., 0.77, 0.068 + 0.206 * t],
                70.,
                None,
            )
        }
    };
    Shot {
        eye,
        aim,
        lens_mm,
        f_stop,
        drive,
    }
}

fn render(target: &mut Capture, spec: &VehicleSpec, output: &mut dyn Write) -> Result<usize> {
    let mut last = None;
    let mut car = None;
    let mut count = 0;
    for (i, frames) in CUTS.into_iter().enumerate() {
        let mode = match i {
            9 => BodyView::Section,
            10 => BodyView::Frame,
            _ => BodyView::Complete,
        };
        let mut c = Commands::default();
        if last != Some(mode) {
            c.reset();
            let doc = mode.setup(spec, true);
            c.register_scene("shoot", &serde_json::to_string(&doc)?)?;
            car = Some(c.load("shoot")?.vehicle("subject")?);
            last = Some(mode);
        } else if let Some(id) = car {
            c.reset_vehicle(id, None);
        }
        let id = car.ok_or("Studio vehicle")?;
        if i == 4 || i == 5 {
            c.panel(id, if i == 4 { "hood" } else { "front-left" }, 1.);
        }
        target.engine.apply_commands(&mut c)?;
        target.engine.reset_frame_history();
        let mut gears = Vec::new();
        for frame in -42..frames {
            let t = f64::from(frame.max(0)) / f64::from(frames - 1);
            let Shot {
                eye,
                aim,
                lens_mm,
                f_stop,
                drive,
            } = shot(i, t, frame);
            let mut c = Commands::default();
            if i == 3 {
                // Let the hood clear the front edge before the doors open.
                for (at, key) in [
                    (9, "hood"),
                    (22, "front-left"),
                    (22, "front-right"),
                    (34, "rear-left"),
                    (34, "rear-right"),
                    (43, "trunk"),
                ] {
                    if frame == at {
                        c.panel(id, key, 1.);
                    }
                }
            }
            if i == 8 && frame == 19 {
                c.panel(id, "trunk", 1.);
            }
            c.drive_vehicle(id, drive);
            c.camera_with(
                eye,
                aim,
                (2. * (10.125 / lens_mm).atan()).to_degrees(),
                CameraSettings {
                    look: CameraLook::Natural,
                    manual: true,
                    exposure_ev: 0.62,
                    focus_distance: f_stop
                        .map(|_| DVec3::from(eye).distance(DVec3::from(aim)) as f32),
                    f_stop,
                    ..Default::default()
                },
            );
            target.engine.apply_commands(&mut c)?;
            target.engine.render(&target.view, &[], [0.; 4], 1. / 30.)?;
            if frame < 0 {
                continue;
            }
            let world = target.engine.world();
            let state = world.vehicle(id).ok_or("Missing subject")?;
            assert!(state.wheels.iter().all(|w| w.contact) && state.speed.abs() < 0.05);
            if gears.last() != Some(&state.gear) {
                gears.push(state.gear);
            }
            output.write_all(&target.read()?)?;
            count += 1;
        }
        if i == 7 {
            assert_eq!(gears, [1, 0, -1]);
        }
        if i == 8 {
            assert_eq!(gears, [-1]);
        }
        println!(
            "Regent · shot {} · {mode:?} · {frames} frames · {gears:?}",
            i + 1
        );
    }
    Ok(count)
}

pub fn record(target: &mut Capture, spec: VehicleSpec, out: &Path) -> Result<()> {
    fs::create_dir_all(out)?;
    let mut writer = encoder(&out.join("showcase.mp4"))?;
    let mut stream = writer.stdin.take().ok_or("encoder")?;
    let result = render(target, &spec, &mut stream);
    drop(stream);
    let status = writer.wait()?;
    if result? != 1080 || !status.success() {
        return Err("Incomplete Regent studio film".into());
    }
    Ok(())
}
