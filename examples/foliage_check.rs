//! npm run build && cargo run --release --locked --example foliage_check
//! Optional arguments after -- are [--fast] [--hd] [frame-directory].
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use support::{Capture, Record};

    // Same poses at different phases of the 16-frame TAA and 32-frame
    // lighting sequences. No flow estimation or interpolation of readback.
    const PERIOD: usize = 17;
    const CYCLES: usize = 3;
    let mut args = std::env::args_os().skip(1).peekable();
    let fast = args.next_if(|s| s == "--fast").is_some();
    let hd = args.next_if(|s| s == "--hd").is_some();
    let folder = args.next().map(std::path::PathBuf::from);
    if args.next().is_some()
        || folder
            .as_ref()
            .is_some_and(|p| p.as_os_str().to_string_lossy().starts_with("--"))
    {
        return Err("Expected [--fast] [--hd] [frame-directory]".into());
    }
    if let Some(path) = &folder {
        std::fs::create_dir_all(path)?;
    }

    let scale = if hd { 3 } else { 1 };
    let (width, height) = (640 * scale, 360 * scale);
    let mut capture = Capture::new(width as u32, height as u32)?;
    capture.engine.set_dynamic_sky(false);
    // Revisit the same geometry to isolate temporal sampling noise.
    capture.engine.set_wind(false);
    let mut packet = Script::with_scene(3)?.frame(1. / 60., 0., [0.; 4])?;
    let pose = |phase: usize| -> Record {
        let amplitude = if fast { 0.045 } else { 0.016 };
        let angle = 5.8 + amplitude * (std::f32::consts::TAU * phase as f32 / PERIOD as f32).cos();
        let (s, c) = angle.sin_cos();
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[4.85 * s, 1.22, 4.85 * c, 0., 0.93, 0.]);
        camera[14] = 42.;
        camera
    };
    packet.extend(pose(0));
    capture.settle(&packet)?;

    // Upper canopy plus a two-pixel border for contrast. Retain only
    // the integer sum R + 2G + B in this crop, even in the 1080p run.
    let (w, h) = (376 * scale, 102 * scale);
    let mut frames = Vec::new();
    for i in 0..PERIOD * CYCLES {
        capture.tick(&pose(i % PERIOD))?;
        let pixels = capture.read()?;
        if let Some(path) = &folder {
            image::save_buffer(
                path.join(format!("{i:03}.png")),
                &pixels,
                width as u32,
                height as u32,
                image::ColorType::Rgba8,
            )?;
        }
        let mut crop = Vec::with_capacity((w + 2) * (h + 2));
        for y in 0..h + 2 {
            let start = ((y + 12 * scale) * width + 136 * scale) * 4;
            for c in pixels[start..start + (w + 2) * 4].chunks_exact(4) {
                crop.push(u16::from(c[0]) + 2 * u16::from(c[1]) + u16::from(c[2]));
            }
        }
        frames.push(crop);
    }

    let (mut energy, mut flashes, mut contrast, mut mean) = (0., 0, 0., 0.);
    for phase in 0..PERIOD {
        // Measure detail on the mean of the three visits to avoid rewarding noise.
        let avg = |i: usize| {
            (0..CYCLES)
                .map(|k| f64::from(frames[phase + k * PERIOD][i]))
                .sum::<f64>()
                / (4 * CYCLES) as f64
        };
        for y in 0..h {
            for x in 0..w {
                let i = y * (w + 2) + x;
                let value = avg(i);
                mean += value;
                contrast += (value - avg(i + 2)).powi(2) + (value - avg(i + 2 * (w + 2))).powi(2);
                for k in 1..CYCLES {
                    let f = phase + k * PERIOD;
                    let delta = f64::from(frames[f][i].abs_diff(frames[f - PERIOD][i])) * 0.25;
                    energy += delta * delta;
                    flashes += usize::from(delta > 32.);
                }
            }
        }
    }
    let pixels = (PERIOD * h * w) as f64;
    let pairs = pixels * (CYCLES - 1) as f64;
    let rms = (energy / pairs).sqrt();
    let flashes = 100. * flashes as f64 / pairs;
    let detail = (contrast / (2. * pixels)).sqrt();
    let mean = mean / pixels;
    let speed = if fast { "fast" } else { "normal" };
    println!(
        "Canopy {width}×{height} {speed} · registered RMS {rms:.3} · jumps above 32/255 {flashes:.3}% · two-pixel contrast {detail:.3} · mean {mean:.3}"
    );
    // Catch both a return to single-sample edges and a trivially smooth
    // (or empty) image. Leave some headroom for differences between GPUs.
    let (max_rms, max_flashes) = if fast { (20., 8.) } else { (16., 5.) };
    if rms > max_rms || flashes > max_flashes {
        return Err("Unstable canopy during camera movement".into());
    }
    if detail < 24. || !(55.0..85.0).contains(&mean) {
        return Err("Check canopy sharpness, exposure and scene assets".into());
    }
    Ok(())
}
