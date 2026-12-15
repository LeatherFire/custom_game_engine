//! Three real-time camera moves, sampled at 60 Hz for a 30 fps RGBA stream.
//! See output/lake/README.md for the encoding command. Pass --river, --sea
//! --ocean or --valley for the other scenes. --bank visits the valley shore.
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
    let arg = std::env::args().nth(1);
    let scene_id = match arg.as_deref() {
        Some("--valley" | "--bank") => 17,
        Some("--ocean") => 16,
        Some("--sea") => 15,
        Some("--river") => 14,
        None => 13,
        _ => return Err("lake_clip [--river|--sea|--ocean|--valley|--bank]".into()),
    };
    let scene = Script::with_scene(scene_id)?.frame(1. / 60., 0., [0.; 4])?;
    let mut stream = std::io::stdout().lock();
    let shots = if arg.as_deref() == Some("--bank") {
        // Walk past the boulders, skim the wet margin, then turn to the peaks.
        [
            (
                4,
                Some([0.15, 2., 20.4, 4., 1.1, 14.]),
                [-27., -15., -227., 0.],
            ),
            (
                4,
                Some([8.8, 0.7, 12.3, 12., 0.52, 9.1]),
                [23., 7., -183., 0.],
            ),
            (
                4,
                Some([5.6, 0.95, 17.9, 0.5, 1.65, 7.]),
                [25., 17., -164., 0.],
            ),
        ]
    } else if scene_id == 17 {
        // Cross the shared edge at x=0 in both directions. Hold the
        // reflected peaks in view as the camera approaches the water.
        [
            (5, None, [12., -13., -425., 0.]),
            (
                4,
                Some([-10., 16., 15., 5., 5., -20.]),
                [-47., 7., -227., 0.],
            ),
            (
                5,
                Some([-3., 1.75, 10., 3., 3.5, -14.]),
                [-42., -3., -285., 0.],
            ),
        ]
    } else if scene_id == 16 {
        // Push across the swells, turn towards the stacks from above, then
        // skim the crests along the sun's reflection.
        [
            (5, None, [13., -2., -390., 0.]),
            (
                4,
                Some([6., 34., -25., -19., 12., -76.]),
                [-39., 12., -210., 0.],
            ),
            (
                4,
                Some([4., 2.25, 6., 10.8, 0.2, -14.]),
                [-15., 2., -130., 0.],
            ),
        ]
    } else if scene_id == 15 {
        // Approach the break, follow a complete cycle from overhead, then
        // look across the beach as the wash passes the rocks.
        [
            (5, None, [6., -2., -218., 0.]),
            (
                4,
                Some([0., 9., 0.52, 0., 0.01, -0.35]),
                [-19., -11., -145., 0.],
            ),
            (
                4,
                Some([1.22, 1.04, 1.17, -5.1, 0.01, -1.58]),
                [9., -4., -134., 0.],
            ),
        ]
    } else if scene_id == 14 {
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
    for (shot, (seconds, camera, total)) in shots.into_iter().enumerate() {
        // Keep the live wave state running through camera cuts.
        let mut packet = if shot > 0 && matches!(scene_id, 15..=17) && camera.is_some() {
            Vec::new()
        } else {
            scene.clone()
        };
        if let Some(pose) = camera {
            let mut cmd: Record = [0.; 16];
            cmd[0] = 6.;
            cmd[2..8].copy_from_slice(&pose);
            cmd[14] = match scene_id {
                17 => 52.,
                16 => 54.,
                _ => 46.,
            };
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
