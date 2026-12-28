//! Optional offscreen camera test for the two sample rigs. Every output frame
//! comes from the Metal render target. No image projection or interpolation.
use super::support::{Capture, Result};
use luma_engine::game::{CameraLook, CameraSettings, Commands, Drive, VehicleId};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

struct Shot {
    eye: [f64; 3],
    target: [f64; 3],
    fov: f32,
    f_stop: Option<f32>,
    wheel: f64,
}

// The origin is at ground level in the studio. Distances in metres.
fn shot(i: usize, t: f64, coupe: bool) -> Shot {
    let height = if coupe { 0.603 } else { 0.925 };
    let mut wheel = 0.;
    let (eye, target, fov, f_stop) = match i {
        0 => {
            // Sweep from almost head on to a three-quarter view.
            let a: f64 = 0.094 + t * 0.856;
            let r = 8.37 + 0.59 * t;
            (
                [-r * a.sin(), height + 0.16 + 1.37 * t, -r * a.cos()],
                [0., height, -0.21],
                19.65,
                None,
            )
        }
        1 => {
            // Steering input, not a scripted rotation of the wheel mesh.
            wheel = -0.65 * (std::f64::consts::PI * t).sin().powi(2);
            let a = 0.52 - 0.62 * t;
            let x = if coupe { -0.976 } else { -0.962 };
            let z = if coupe { -1.485 } else { -1.47 };
            let y = if coupe { 0.384 } else { 0.472 };
            let r = if coupe { 2.03 } else { 2.55 };
            (
                [x - r * a.cos(), y + 0.36 - t * 0.32, z - r * a.sin()],
                [x - 0.12, y + 0.07, z],
                29.,
                Some(6.3),
            )
        }
        2 if coupe => (
            [1.446 - t * 0.93, 1.31 - 0.33 * t, 3.89 - 0.23 * t],
            [0.28 - t * 0.41, 0.889, 1.964],
            23.,
            Some(7.1),
        ),
        2 => (
            [1.31 - 1.18 * t, 0.422 + t * 0.21, 3.21 - 0.17 * t],
            [0.632 - 0.132 * t, 0.625 + 0.033 * t, 1.516],
            30.,
            Some(8.),
        ),
        3 => {
            let a = 0.39 + t * 1.13;
            let r = 9.69 + 0.83 * t;
            (
                [r * a.sin(), height + 1.12 - t * 0.91, r * a.cos()],
                [0., height, 0.03 - 0.18 * t],
                17.85,
                None,
            )
        }
        _ => {
            let a = 0.888 - 0.314 * t;
            wheel = 0.46 * t;
            (
                [8.8 * a.sin(), height + 2.94 - 2.32 * t, -8.8 * a.cos()],
                [0., height, -0.18],
                20.,
                None,
            )
        }
    };
    Shot {
        eye,
        target,
        fov,
        f_stop,
        wheel,
    }
}

pub fn encoder(output: &Path) -> Result<std::process::Child> {
    Ok(Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-n",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1920x1080",
            "-r",
            "30",
            "-i",
            "pipe:0",
            "-an",
            "-codec:v",
            "libx264",
            "-threads",
            "3",
            "-preset",
            "medium",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "16",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
            "-colorspace",
            "bt709",
            "-vf",
            "scale=out_color_matrix=bt709",
            "-movflags",
            "+faststart",
        ])
        .arg(output)
        .stdin(Stdio::piped())
        .spawn()?)
}

pub fn film(
    target: &mut Capture,
    car: VehicleId,
    output: &Path,
    coupe: bool,
    exposure: f32,
) -> Result<()> {
    let mut writer = encoder(output)?;
    let mut stream = writer.stdin.take().ok_or("encoder")?;
    let mut count = 0;
    let result = (|| -> Result<()> {
        for (i, frames) in [114, 72, 75, 123, 96].into_iter().enumerate() {
            target.engine.reset_frame_history();
            for frame in -28..frames {
                let t = f64::from(frame.max(0)) / f64::from(frames - 1);
                let shot = shot(i, 0.3 * t + 0.7 * t * t * (3. - 2. * t), coupe);
                let mut commands = Commands::default();
                commands.drive_vehicle(
                    car,
                    Drive {
                        steer: shot.wheel,
                        brake: 1.,
                        ..Default::default()
                    },
                );
                commands.camera_with(
                    shot.eye,
                    shot.target,
                    shot.fov,
                    CameraSettings {
                        look: CameraLook::Natural,
                        manual: true,
                        exposure_ev: exposure,
                        f_stop: shot.f_stop,
                        ..Default::default()
                    },
                );
                target.engine.apply_commands(&mut commands)?;
                target.engine.render(&target.view, &[], [0.; 4], 1. / 30.)?;
                if frame >= 0 {
                    stream.write_all(&target.read()?)?;
                    count += 1;
                }
            }
        }
        Ok(())
    })();
    drop(stream);
    let status = writer.wait()?;
    result?;
    if !status.success() || count != 480 {
        return Err("incomplete studio film".into());
    }
    println!("{count} studio frames");
    Ok(())
}
