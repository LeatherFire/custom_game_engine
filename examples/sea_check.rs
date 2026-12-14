//! npm run build && cargo run --locked --release --example sea_check -- .tools/sea/shots
//! The optional output directory receives wet/dry pairs and a time–distance
//! strip across the sand. All measurements use the same full-size Metal target.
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
        cmd[14] = 51.;
        cmd
    }

    // Standard deviation of the signed change reduces sensitivity to shifts
    // in overall exposure. Units are 8-bit luma levels in the final image.
    fn luma(img: &[u8], x: usize, y: usize) -> f64 {
        let i = 4 * (y * WIDTH + x);
        (f64::from(img[i]) + 2. * f64::from(img[i + 1]) + f64::from(img[i + 2])) / 4.
    }
    fn change(a: &[u8], b: &[u8]) -> f64 {
        let mut sum = 0.;
        let mut squares = 0.;
        let mut n = 0.;
        for y in 350..840 {
            for x in 640..1280 {
                let d = luma(a, x, y) - luma(b, x, y);
                sum += d;
                squares += d * d;
                n += 1.;
            }
        }
        (squares / n - (sum / n).powi(2)).max(0.).sqrt()
    }

    // Timestamp queries start only after the serialized frame timings. A
    // sloping wave must never trigger the planar lake reflection passes.
    fn profile(capture: &mut Capture, surface: bool, simulation: bool) -> Result<()> {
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
        for row in report
            .rows
            .iter()
            .filter(|r| r.label.starts_with("Su ") || r.label.starts_with("Deniz "))
        {
            println!(
                "  {} · {}/{PROFILE} kare · tahmin {:.3} ms · ham {:.3} ms",
                row.label, row.active, row.mean_ms, row.window_ms
            );
        }
        for (label, expected) in [
            ("Deniz kıyı akışı", if simulation { PROFILE } else { 0 }),
            ("Su yansıma geometrisi", 0),
            ("Su yansıma ışığı", 0),
            ("Su yüzeyi", if surface { PROFILE } else { 0 }),
        ] {
            let active = report
                .rows
                .iter()
                .find(|r| r.label == label)
                .map_or(0, |r| r.active);
            if active != expected {
                return Err(format!("{label} · {active} kare, beklenen {expected}").into());
            }
        }
        Ok(())
    }

    let out = std::env::args_os().nth(1).map(PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir)?;
    }
    let save = |name: &str, rgba: &[u8]| -> Result<()> {
        if let Some(dir) = &out {
            image::save_buffer(
                dir.join(format!("{name}.png")),
                rgba,
                WIDTH as u32,
                HEIGHT as u32,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(())
    };
    let mut capture = Capture::new(WIDTH as u32, HEIGHT as u32)?;
    let scene = luma_engine::script::Script::with_scene(15)?.frame(1. / 60., 0., [0.; 4])?;
    let shore = camera([0.56, 0.74, 2., -1.3, 0.025, -0.72]);
    let open = camera([0., 2.8, -7., 0., 0., -18.]);
    let top = camera([0., 9., 0.52, 0., 0.01, -0.35]);

    println!(
        "Metal 1920×1080 · 1/60 s adım · 32 ısınma + {SAMPLES} kare · her karede GPU beklenir"
    );
    println!(
        "Ayrı {PROFILE} GPU örneği · geçiş süreleri örtüşebilir · tüm kameralarda ayna kapalı"
    );
    println!("Parlaklık farkı · x 640..1280 ve y 350..840 içinde standart sapma /255");
    for (name, pose, weather) in [
        ("sea", None, true),
        ("shore", Some(shore), true),
        ("open", Some(open), true),
        ("top", Some(top), false),
    ] {
        let mut packet = scene.clone();
        if let Some(cmd) = pose {
            packet.extend(cmd);
        }
        let mut run = |water: bool| -> Result<_> {
            capture.engine.set_sky_time(0.);
            capture.engine.set_wind(weather);
            capture.engine.set_dynamic_sky(weather);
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
            profile(&mut capture, water, water)?;
            let suffix = if water { "" } else { "-dry" };
            save(&format!("{name}{suffix}"), &last)?;
            Ok((mean, change(&first, &last), last))
        };
        let (dry, dry_motion, bed) = run(false)?;
        let (wet, wet_motion, surface) = run(true)?;
        let contrast = change(&bed, &surface);
        println!(
            "{name} · su açık eksi kapalı {:+.3} ms · parlaklık farkı {contrast:.3} · 32–56. kare farkı açık {wet_motion:.3}, kapalı {dry_motion:.3}",
            wet - dry
        );
        if contrast == 0. {
            return Err(format!("{name} · su görüntüyü değiştirmedi").into());
        }
        if !weather && wet_motion <= dry_motion {
            return Err("Rüzgâr ve dinamik gök kapalıyken dalga hareketi doğrulanamadı".into());
        }
    }

    // Leave the overhead camera, wind and sky fixed. A slice through the
    // centre of the beach is copied every 0.1 s over three nominal 3.8 s
    // swell periods. This records visible changes, not physical water depth.
    const INTERVALS: usize = 114;
    const STRIP: usize = 12;
    const W: usize = (INTERVALS + 1) * STRIP;
    let mut slit = vec![0; 4 * W * HEIGHT];
    let mut trace = String::from("seconds\tluma_y420\tluma_y690\tluma_y940\n");
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for step in 0..=INTERVALS {
        if step > 0 {
            for _ in 0..6 {
                capture.tick(&[])?;
            }
        }
        let rgba = capture.read()?;
        let left = (WIDTH - STRIP) / 2;
        for y in 0..HEIGHT {
            let src = 4 * (y * WIDTH + left);
            let dst = 4 * (y * W + step * STRIP);
            slit[dst..dst + 4 * STRIP].copy_from_slice(&rgba[src..src + 4 * STRIP]);
        }
        let sample =
            |y| (left..left + STRIP).map(|x| luma(&rgba, x, y)).sum::<f64>() / STRIP as f64;
        let sand = sample(690);
        low = low.min(sand);
        high = high.max(sand);
        writeln!(
            trace,
            "{:.1}\t{:.3}\t{sand:.3}\t{:.3}",
            step as f64 * 0.1,
            sample(420),
            sample(940)
        )?;
        if step.is_multiple_of(19) {
            save(&format!("swash-{:03}", step * 6), &rgba)?;
        }
    }
    println!(
        "Üstten · rüzgâr ve dinamik gök kapalı · 11,4 s · merkezde 12 piksel · y 690 parlaklık aralığı {low:.2}–{high:.2} /255"
    );
    if let Some(dir) = &out {
        image::save_buffer(
            dir.join("swash.png"),
            &slit,
            W as u32,
            HEIGHT as u32,
            image::ColorType::Rgba8,
        )?;
        std::fs::write(dir.join("swash.tsv"), trace)?;
    }

    // Send only camera commands so the wave state is not reinitialized.
    capture.tick(&camera([0., 9., 0.52, 0., 30., -1.]))?;
    profile(&mut capture, false, true)?;
    capture.tick(&top)?;
    for _ in 0..12 {
        capture.tick(&[])?;
    }
    profile(&mut capture, true, true)?;
    save("return", &capture.read()?)?;
    println!("Kamera gökyüzüne döndüğünde yüzey atlandı, kıyıya dönünce yeniden çizildi.");
    Ok(())
}
