//! npm run build && cargo run --locked --release --example ocean_check -- .tools/ocean/shots
//! Dry/wet pairs, independent pass timings and a one-second glint trace.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Bu kontrol macOS ve Metal gerektirir.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use std::{fmt::Write, path::PathBuf, time::Instant};
    use support::{Capture, Record, Result};

    const WIDTH: usize = 1920;
    const HEIGHT: usize = 1080;
    const SAMPLES: usize = 24;
    const PROFILE: usize = 4;

    fn camera(pose: [f32; 6]) -> Record {
        let mut cmd = [0.; 16];
        cmd[0] = 6.;
        cmd[2..8].copy_from_slice(&pose);
        cmd[14] = 54.;
        cmd
    }

    // 8-bit display luma. Subtract the mean signed change to reduce the
    // effect of autoexposure in the lower centre of the picture.
    fn luma(img: &[u8], x: usize, y: usize) -> f64 {
        let i = 4 * (y * WIDTH + x);
        (f64::from(img[i]) + 2. * f64::from(img[i + 1]) + f64::from(img[i + 2])) / 4.
    }
    fn change(a: &[u8], b: &[u8]) -> f64 {
        let mut sum = 0.;
        let mut squares = 0.;
        for y in 580..960 {
            for x in 640..1280 {
                let d = luma(a, x, y) - luma(b, x, y);
                sum += d;
                squares += d * d;
            }
        }
        let n = 380. * 640.;
        (squares / n - (sum / n).powi(2)).max(0.).sqrt()
    }

    // Timestamp results are kept separate from the serialized frame times.
    // Neither the shallow solver nor the lake mirror belongs in open water.
    fn profile(capture: &mut Capture, water: bool) -> Result<()> {
        capture.engine.set_gpu_profiling(true);
        for _ in 0..PROFILE {
            capture.tick(&[])?;
            capture.engine.finish_gpu_profile()?;
        }
        let report = capture
            .engine
            .gpu_profile()
            .ok_or("GPU zaman damgaları okunamadı")?;
        capture.engine.set_gpu_profiling(false);
        if report.frames != PROFILE || report.skipped != 0 {
            return Err("Eksik GPU örneği".into());
        }
        for (label, required) in [
            ("Okyanus FFT", water),
            ("Su yüzeyi", water),
            ("Deniz kıyı akışı", false),
            ("Su yansıma geometrisi", false),
            ("Su yansıma ışığı", false),
        ] {
            let row = report.rows.iter().find(|r| r.label == label);
            let active = row.map_or(0, |r| r.active);
            let expected = if required { PROFILE } else { 0 };
            if active != expected {
                return Err(format!("{label} · {active} kare, beklenen {expected}").into());
            }
            if let Some(row) = row {
                println!(
                    "  {label} · {active}/{PROFILE} kare · tahmin {:.3} ms · ham {:.3} ms",
                    row.mean_ms, row.window_ms
                );
            }
        }
        Ok(())
    }

    let out = std::env::args_os().nth(1).map(PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir)?;
    }
    let mut capture = Capture::new(WIDTH as u32, HEIGHT as u32)?;
    let scene = luma_engine::script::Script::with_scene(16)?.frame(1. / 60., 0., [0.; 4])?;
    let low = camera([4., 1.85, 6., 10.8, 0.2, -14.]);
    let high = camera([-9., 26., -21., -17., 8.5, -60.]);
    let far = |dx: f32| camera([1520. + dx, 65., -1143., 1539.72 + dx, 50., -1201.]);

    println!(
        "Metal 1920×1080 · 1/60 s adım · 32 ısınma + {SAMPLES} kare · her karede GPU beklenir"
    );
    println!("Ayrı {PROFILE} GPU örneği · süreler örtüşebilir · ayna ve kıyı hesabı kapalı");
    println!("Parlaklık farkı · x 640..1280 ve y 580..960 içinde standart sapma /255");
    for (name, pose, wind, sky) in [
        ("ocean", None, true, true),
        ("high", Some(high), true, true),
        ("low", Some(low), true, false),
        ("calm", Some(low), false, false),
        ("far", Some(far(0.)), true, true),
    ] {
        let mut packet = scene.clone();
        if let Some(cmd) = pose {
            packet.extend(cmd);
        }
        println!(
            "{name} · rüzgâr {} · dinamik gök {}",
            u8::from(wind),
            u8::from(sky)
        );
        let mut run = |water: bool| -> Result<_> {
            capture.engine.set_sky_time(0.);
            capture.engine.set_wind(wind);
            capture.engine.set_dynamic_sky(sky);
            capture.engine.set_water(water);
            capture.settle(&packet)?;
            let first = capture.read()?;
            let mut ms = [0.; SAMPLES];
            for sample in &mut ms {
                let start = Instant::now();
                capture.tick(&[])?;
                capture.engine.device.poll(wgpu::PollType::Wait)?;
                *sample = start.elapsed().as_secs_f64() * 1000.;
            }
            let last = capture.read()?;
            ms.sort_unstable_by(f64::total_cmp);
            let mean = ms.iter().sum::<f64>() / SAMPLES as f64;
            let p95 = ms[(SAMPLES * 95).div_ceil(100) - 1];
            let state = if water { "açık" } else { "kapalı" };
            println!("{name} · su {state} · ortalama {mean:.3} ms · p95 {p95:.3} ms");
            profile(&mut capture, water)?;
            if let Some(dir) = &out {
                let suffix = if water { "" } else { "-dry" };
                image::save_buffer(
                    dir.join(format!("{name}{suffix}.png")),
                    &last,
                    WIDTH as u32,
                    HEIGHT as u32,
                    image::ColorType::Rgba8,
                )?;
            }
            Ok((mean, change(&first, &last), last))
        };
        let (dry, dry_motion, background) = run(false)?;
        let (wet, wet_motion, surface) = run(true)?;
        let contrast = change(&background, &surface);
        println!(
            "{name} · su açık eksi kapalı {:+.3} ms · parlaklık farkı {contrast:.3} · 32–56. kare farkı açık {wet_motion:.3}, kapalı {dry_motion:.3}",
            wet - dry
        );
        if contrast == 0. {
            return Err(format!("{name} · su görüntüyü değiştirmedi").into());
        }
        if !wind && wet_motion <= dry_motion {
            return Err("Rüzgâr ve dinamik gök kapalıyken dalga hareketi doğrulanamadı".into());
        }
    }

    // Track an elevated, sun-facing camera moving sideways by 3.75 m/s.
    // On a flat sea the horizon falls near y=280 and the sun reflects near
    // y=510. The top strip sees beyond the scene's 500 m projection.
    // Count isolated peaks or dips in triples of consecutive frames. Real
    // motion also changes luma, so this is diagnostic, not a flicker score.
    let mut trace = String::from("frame\tx0\ty0\tmean_luma\tmean_abs_delta\tspikes_gt32\n");
    let mut before = capture.read()?;
    capture.tick(&far(0.0625))?;
    let mut current = capture.read()?;
    let mut bands = [(360, 0f64, 0u32), (480, 0f64, 0u32)];
    for frame in 1..60 {
        capture.tick(&far((frame + 1) as f32 * 0.0625))?;
        let next = capture.read()?;
        for (y0, total, count) in &mut bands {
            let (mut value, mut delta, mut spikes) = (0., 0., 0);
            for y in *y0..*y0 + 60 {
                for x in 720..1200 {
                    let a = luma(&before, x, y);
                    let b = luma(&current, x, y);
                    let c = luma(&next, x, y);
                    value += b;
                    delta += (b - a).abs();
                    if b > a.max(c) + 32. || b < a.min(c) - 32. {
                        spikes += 1;
                    }
                }
            }
            value /= 480. * 60.;
            delta /= 480. * 60.;
            *total += delta;
            *count += spikes;
            writeln!(
                trace,
                "{frame}\t720\t{y0}\t{value:.5}\t{delta:.5}\t{spikes}"
            )?;
        }
        before = current;
        current = next;
    }
    for (y0, total, count) in bands {
        println!(
            "Yanal geçiş · x 720..1200 · y {y0}..{} · ortalama mutlak fark {:.3} /255 · iki komşudan da 32 üstü sapma {count}/1699200",
            y0 + 60,
            total / 59.
        );
    }
    if let Some(dir) = &out {
        std::fs::write(dir.join("glints.tsv"), trace)?;
    }
    Ok(())
}
