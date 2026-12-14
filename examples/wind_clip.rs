//! Stationary cameras for inspecting the forest at real speed.
//! Pipe 1280x720 RGBA frames to an encoder at 30 fps (reference/README.md).
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This example requires macOS.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::io::Write;
    use support::{Capture, Record};

    let mut capture = Capture::new(1280, 720)?;
    let scene = Script::with_scene(3)?.frame(1. / 60., 0., [0.; 4])?;
    let mut raw = std::io::stdout().lock();
    // Use the trail coordinates from game/nature.ts.
    let (s, c) = 5.8_f32.sin_cos();
    let world = |[x, y, z]: [f32; 3]| [c * x + s * z, y, -s * x + c * z];
    for (i, (eye, target, fov)) in [
        ([0., 3., 3.], [0., 11., -5.1], 48.),
        ([0.5, 0.67, 4.05], [1.58, 0.42, 2.35], 33.),
        ([1.92, 1.7, 3.6], [1.8, 0.1, 2.4], 43.),
        ([0., 1.22, 4.85], [0., 0.93, 0.], 42.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut packet = scene.clone();
        let mut camera: Record = [0.; 16];
        camera[0] = 6.;
        camera[2..5].copy_from_slice(&world(eye));
        camera[5..8].copy_from_slice(&world(target));
        camera[14] = fov;
        packet.extend(camera);
        capture.engine.set_sky_time(i as f32 * 4.);
        capture.settle(&packet)?;
        for _ in 0..120 {
            capture.tick(&[])?;
            capture.tick(&[])?;
            raw.write_all(&capture.read()?)?;
        }
    }
    Ok(())
}
