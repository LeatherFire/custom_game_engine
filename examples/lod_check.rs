//! cargo run --release --locked --example lod_check
//! Append -- --clip to stream six seconds of 1280×720 RGBA at 30 fps.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::io::Write;
    use support::{Capture, Record};

    // Ease in and back along the original nature.ts camera axis. A fixed
    // target lets the normal shadow caches stay live throughout the shot.
    fn camera(tick: usize, ticks: usize) -> Record {
        let phase = std::f32::consts::TAU * tick as f32 / ticks as f32;
        let z = 4.85 - 1.8 * (1. - phase.cos());
        let (s, c) = 5.8_f32.sin_cos();
        let mut pose = [0.; 16];
        pose[0] = 6.;
        pose[2..8].copy_from_slice(&[s * z, 1.22, c * z, 0., 0.93, 0.]);
        pose[14] = 42.;
        pose
    }

    let mut args = std::env::args_os().skip(1);
    let clip = match args.next() {
        None => false,
        Some(arg) if arg == "--clip" && args.next().is_none() => true,
        _ => return Err("Expected only the optional --clip flag".into()),
    };
    let mut scene = Script::with_scene(3)?.frame(1. / 60., 0., [0.; 4])?;
    scene.extend(camera(0, 1));
    let start = |w, h, lod| -> support::Result<Capture> {
        let mut capture = Capture::new(w, h)?;
        capture.engine.set_vegetation_lod(lod);
        capture.engine.set_tree_impostors(false);
        capture.engine.set_wind(true);
        capture.engine.set_sky_time(0.);
        capture.settle(&scene)?;
        Ok(capture)
    };
    if clip {
        let mut capture = start(1280, 720, true)?;
        let mut raw = std::io::stdout().lock();
        for tick in 1..=360 {
            capture.tick(&camera(tick, 360))?;
            if tick % 2 == 0 {
                raw.write_all(&capture.read()?)?;
            }
        }
        return Ok(());
    }

    // Separate runs start with identical wind, jitter and temporal history.
    const FRAMES: usize = 120;
    const PIXELS: usize = 640 * 360;
    let mut reference = Vec::with_capacity(FRAMES);
    {
        let mut capture = start(640, 360, false)?;
        for tick in 1..=FRAMES {
            capture.tick(&camera(tick, FRAMES))?;
            reference.push(capture.read()?);
        }
    }
    let mut capture = start(640, 360, true)?;
    let mut removed = 0;
    let mut previous = vec![[0i16; 3]; PIXELS];
    let (mut total, mut changed) = (0., 0usize);
    let (mut worst, mut worst_delta) = (0.0_f64, 0.0_f64);
    for (i, full) in reference.into_iter().enumerate() {
        capture.tick(&camera(i + 1, FRAMES))?;
        let (drawn, full_detail) = capture.engine.vegetation_triangles()[0];
        removed += full_detail - drawn;
        let lod = capture.read()?;
        let (mut error, mut delta) = (0u64, 0u64);
        for ((a, b), last) in lod
            .chunks_exact(4)
            .zip(full.chunks_exact(4))
            .zip(&mut previous)
        {
            let mut visible = false;
            for channel in 0..3 {
                let diff = i16::from(a[channel]) - i16::from(b[channel]);
                error += u64::from(diff.unsigned_abs());
                visible |= diff.abs() > 8;
                // Change in signed error equals the difference between
                // the two frame-to-frame changes, cancelling shared motion.
                delta += u64::from(diff.abs_diff(last[channel]));
                last[channel] = diff;
            }
            changed += usize::from(visible);
        }
        let mean = error as f64 / (3 * PIXELS) as f64;
        total += mean;
        worst = worst.max(mean);
        if i > 0 {
            worst_delta = worst_delta.max(delta as f64 / (3 * PIXELS) as f64);
        }
    }
    let mean = total / FRAMES as f64;
    let percent = 100. * changed as f64 / (FRAMES * PIXELS) as f64;
    println!(
        "Forest 640×360 · {FRAMES} frames · RGB MAE {mean:.4} /255 · worst frame {worst:.4} · any channel >8 {percent:.3}% · worst frame delta MAE {worst_delta:.4}"
    );
    if removed == 0 {
        return Err("No camera triangles saved on the forest route.".into());
    }
    if mean > 0.75 || worst > 1.5 || percent > 2. {
        return Err("Forest LOD diverged from full detail".into());
    }
    if worst_delta > 1.5 {
        return Err("Forest LOD introduced a sudden frame-to-frame change".into());
    }
    Ok(())
}
