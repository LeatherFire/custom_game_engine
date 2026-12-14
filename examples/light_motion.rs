//! Compare two builds along the same camera path. Use --record DIR on the
//! reference build, then --compare DIR on the candidate. Keep the TS bundle fixed.
#[cfg(target_os = "macos")]
mod support;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The lighting sequence uses the native Metal renderer.");
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::{env, fs, path::PathBuf};
    use support::{Capture, Record};

    const W: u32 = 640;
    const H: u32 = 360;
    const FRAMES: u32 = 36;
    let mut args = env::args_os().skip(1);
    let record = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("--record") => true,
        Some("--compare") => false,
        _ => return Err("Expected --record DIR or --compare DIR".into()),
    };
    let path = PathBuf::from(args.next().ok_or("Missing reference directory")?);
    if args.next().is_some() {
        return Err("Unexpected argument".into());
    }
    if record {
        fs::create_dir(&path)?;
    }

    // Start at the demo camera. Move sideways, reverse direction, cut to
    // the opposite side, then hold still so any remaining trail is visible.
    for (name, slot, eye, target, fov, amplitude) in [
        ("nature", 3, [-2.25, 1.22, 4.30], [0., 0.93, 0.], 42., 1.15),
        (
            "atelier",
            10,
            [1.31, 2.46, 4.59],
            [0.018, 1.643, 0.],
            32.,
            0.82,
        ),
        ("main", 0, [1., 2.35, 6.85], [0., 0.96, 0.], 32., 1.8),
    ] {
        let pose = |i: u32| -> Record {
            let mut camera = [0.; 16];
            camera[0] = 6.;
            camera[2..5].copy_from_slice(&eye);
            camera[5..8].copy_from_slice(&target);
            camera[14] = fov;
            camera[2] += amplitude
                * if i < 24 {
                    (i.min(24 - i) as f32) / 12.
                } else {
                    -2.
                };
            camera
        };
        let mut capture = Capture::new(W, H)?;
        let mut setup = Script::with_scene(slot)?.frame(1. / 60., 0., [0.; 4])?;
        setup.extend(pose(0));
        capture.settle(&setup)?;

        let mut previous = vec![0_i16; (W * H * 3) as usize];
        let (mut sum, mut change, mut peak, mut outliers) = (0_u64, 0_u64, 0, 0);
        let (mut worst, mut worst_index) = (0, 0);
        for i in 0..FRAMES {
            let mut packet = pose(i).to_vec();
            if i == 16 {
                let mut sun = [0.; 16];
                sun[0] = 4.;
                sun[2..5].copy_from_slice(&[0.85, 0.64, -0.24]);
                sun[14] = 1.;
                packet.extend(sun);
            }
            capture.tick(&packet)?;
            let pixels = capture.read()?;
            let file = path.join(format!("{name}-{i:02}.png"));
            if record {
                image::save_buffer(file, &pixels, W, H, image::ColorType::Rgba8)?;
                continue;
            }
            let reference = image::open(file)?.into_rgb8();
            if reference.dimensions() != (W, H) {
                return Err("Mismatched reference dimensions".into());
            }
            let mut frame_sum = 0;
            for ((rgb, rgba), history) in reference
                .pixels()
                .zip(pixels.chunks_exact(4))
                .zip(previous.chunks_exact_mut(3))
            {
                let mut max = 0;
                for c in 0..3 {
                    let error = i16::from(rgba[c]) - i16::from(rgb[c]);
                    frame_sum += u64::from(error.unsigned_abs());
                    max = max.max(error.unsigned_abs());
                    // (B_now - B_prev) - (A_now - A_prev) = error_now - error_prev.
                    if i > 0 {
                        change += u64::from(error.abs_diff(history[c]));
                    }
                    history[c] = error;
                }
                peak = peak.max(max);
                outliers += usize::from(max > 3);
            }
            sum += frame_sum;
            if frame_sum > worst {
                worst = frame_sum;
                worst_index = i;
            }
        }
        if !record {
            let channels = f64::from(W * H * 3);
            println!(
                "{name} · RGB MAE {:.6} · temporal MAE {:.6} · worst frame {worst_index} ({:.6}) · peak {peak} · pixels >3 {outliers}",
                sum as f64 / channels / f64::from(FRAMES),
                change as f64 / channels / f64::from(FRAMES - 1),
                worst as f64 / channels
            );
        }
    }
    Ok(())
}
