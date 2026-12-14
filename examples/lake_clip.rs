//! Three real-time camera moves, sampled at 60 Hz for a 30 fps RGBA stream.
//! See output/lake/README.md for the encoding command.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Bu kayıt macOS ve Metal gerektirir.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::io::Write;
    use support::{Capture, Record};

    let mut target = Capture::new(1920, 1080)?;
    let scene = Script::with_scene(13)?.frame(1. / 60., 0., [0.; 4])?;
    let mut stream = std::io::stdout().lock();
    let shots = [
        // Establishing view, refraction over gravel, and a low arc facing the trees.
        (4, None, [6., -14., -308., 0.]),
        (3, Some([0., 2.4, 26., 0., 0., 23.]), [-27., 13., -110., 0.]),
        (
            4,
            Some([-0.42, 0.38, 24.23, 0., 1.1, 14.]),
            [-18., 5., -95., 0.],
        ),
    ];
    for (seconds, camera, total) in shots {
        let mut packet = scene.clone();
        if let Some(pose) = camera {
            let mut cmd: Record = [0.; 16];
            cmd[0] = 6.;
            cmd[2..8].copy_from_slice(&pose);
            cmd[14] = 46.;
            packet.extend(cmd);
        }
        target.settle(&packet)?;
        let ticks = seconds * 60;
        let ease = |i| {
            let u = i as f32 / ticks as f32;
            u * u * (3. - 2. * u)
        };
        for i in 1..=ticks {
            let step = ease(i) - ease(i - 1);
            target.tick_with_input(&[], total.map(|v| v * step))?;
            if i % 2 == 0 {
                stream.write_all(&target.read()?)?;
            }
        }
    }
    Ok(())
}
