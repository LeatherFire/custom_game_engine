//! Three real-time camera moves, sampled at 60 Hz for a 30 fps RGBA stream.
//! See output/lake/README.md for the encoding command. Pass --river for W03.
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
    let river = match std::env::args().nth(1).as_deref() {
        Some("--river") => true,
        None => false,
        _ => return Err("lake_clip [--river]".into()),
    };
    let scene = Script::with_scene(if river { 14 } else { 13 })?.frame(1. / 60., 0., [0.; 4])?;
    let mut stream = std::io::stdout().lock();
    let shots = if river {
        // Cross from the mirrored pool to the sloping reach. Then follow
        // the current around the rocks from overhead and from the bank.
        [
            (5, None, [11., -6., -660., 0.]),
            (
                3,
                Some([-1.7, 9.5, -7.7, -1.68, 0.52, -8.25]),
                [21., -17., -231., 0.],
            ),
            (
                3,
                Some([-1.2, 1.25, -4.6, -1.86, 0.66, -10.6]),
                [-19., 8., -152., 0.],
            ),
        ]
    } else {
        [
            // Establishing view, refraction over gravel, and a low arc facing the trees.
            (4, None, [6., -14., -308., 0.]),
            (3, Some([0., 2.4, 26., 0., 0., 23.]), [-27., 13., -110., 0.]),
            (
                4,
                Some([-0.42, 0.38, 24.23, 0., 1.1, 14.]),
                [-18., 5., -95., 0.],
            ),
        ]
    };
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
