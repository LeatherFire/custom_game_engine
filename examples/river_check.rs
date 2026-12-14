//! npm run build && cargo run --locked --release --example river_check -- .tools/river/shots
//! The optional directory receives the same 64th frames used in the comparisons.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Bu kontrol macOS ve Metal gerektirir.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use std::{path::PathBuf, time::Instant};
    use support::{Capture, Record, Result};

    const SAMPLES: usize = 32;
    const PROFILE: usize = 8;

    #[derive(Clone, Copy, PartialEq)]
    enum Water {
        Hidden,
        Slope,
        Pool,
    }

    // Compare a central, lower patch in sRGB. Remove the mean change to
    // reduce sensitivity to exposure adaptation. Units are 8-bit levels.
    fn change(a: &[u8], b: &[u8]) -> f64 {
        let mut sum = 0.;
        let mut squares = 0.;
        let mut n = 0.;
        for y in 520..910 {
            for x in 590..1300 {
                let i = 4 * (y * 1920 + x);
                let luma = |p: &[u8]| {
                    (f64::from(p[i]) + 2. * f64::from(p[i + 1]) + f64::from(p[i + 2])) * 0.25
                };
                let d = luma(a) - luma(b);
                sum += d;
                squares += d * d;
                n += 1.;
            }
        }
        (squares / n - (sum / n).powi(2)).max(0.).sqrt()
    }

    // Pass timestamps are collected separately and may overlap.
    fn profile(capture: &mut Capture, expected: Water) -> Result<()> {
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
            ("Su yansıma geometrisi", expected == Water::Pool),
            ("Su yansıma ışığı", expected == Water::Pool),
            ("Su yüzeyi", expected != Water::Hidden),
        ] {
            let row = report.rows.iter().find(|row| row.label == label);
            let active = row.map_or(0, |r| r.active);
            if let Some(row) = row {
                println!(
                    "  {label} · {active}/{PROFILE} kare · tahmin {:.3} ms · ham {:.3} ms",
                    row.mean_ms, row.window_ms
                );
            }
            let wanted = if required { PROFILE } else { 0 };
            if active != wanted {
                return Err(format!("{label} · {active} kare, beklenen {wanted}").into());
            }
        }
        println!("  {PROFILE} GPU örneğinde beklenen su geçişleri doğrulandı.");
        Ok(())
    }

    let out = std::env::args_os().nth(1).map(PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir)?;
    }
    let mut capture = Capture::new(1920, 1080)?;
    let scene = luma_engine::script::Script::with_scene(14)?.frame(1. / 60., 0., [0.; 4])?;
    let camera = |pose: [f32; 6]| {
        let mut packet = scene.clone();
        let mut command: Record = [0.; 16];
        command[0] = 6.;
        command[2..8].copy_from_slice(&pose);
        command[14] = 48.;
        packet.extend(command);
        packet
    };
    // The level pool lies at z >= 0, behind all three upstream views.
    let slope = camera([-1.2, 1.25, -4.6, -1.86, 0.66, -10.6]);
    let top = camera([-1.7, 9.5, -7.7, -1.68, 0.52, -8.25]);
    let bank = camera([-0.94, 1.09, -5.3, 0.28, 0.32, -6.65]);
    let away = camera([0., 10., -10., 0., 30., -11.]);

    println!("Metal 1920×1080 · sabit kamera · 1/60 s adım · 32 ısınma + {SAMPLES} kare");
    println!(
        "Profil kapalı, kare başına GPU beklemeli çizim. Ayrı GPU geçiş süreleri örtüşebilir."
    );
    println!("Parlaklık farkı · x 590..1300 ve y 520..910 içinde standart sapma /255");
    for (name, packet, visible, weather) in [
        ("river", &scene, Water::Pool, true),
        ("slope", &slope, Water::Slope, true),
        ("top", &top, Water::Slope, true),
        ("bank", &bank, Water::Slope, true),
        ("away", &away, Water::Hidden, true),
        ("still-air", &slope, Water::Slope, false),
    ] {
        let mut run = |water: bool| -> Result<_> {
            capture.engine.set_gpu_profiling(false);
            capture.engine.set_sky_time(0.);
            capture.engine.set_water(water);
            capture.engine.set_wind(weather);
            capture.engine.set_dynamic_sky(weather);
            capture.settle(packet)?;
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
            profile(&mut capture, if water { visible } else { Water::Hidden })?;
            if let Some(dir) = &out {
                let suffix = if water { "" } else { "-dry" };
                image::save_buffer(
                    dir.join(format!("{name}{suffix}.png")),
                    &last,
                    1920,
                    1080,
                    image::ColorType::Rgba8,
                )?;
            }
            Ok((mean, change(&first, &last), last))
        };
        let (dry, dry_motion, bed) = run(false)?;
        let (wet, wet_motion, surface) = run(true)?;
        let contrast = change(&bed, &surface);
        println!(
            "{name} · su açık eksi kapalı {:+.3} ms · parlaklık farkı {contrast:.3} · 32–64. kare farkı açık {wet_motion:.3}, kapalı {dry_motion:.3}",
            wet - dry
        );
        if visible != Water::Hidden && contrast == 0. {
            return Err(format!("{name} · su görüntüyü değiştirmedi").into());
        }
        // Keep the clock running. The dry control captures residual temporal noise.
        if !weather && wet_motion <= dry_motion {
            return Err(
                "Rüzgâr ve dinamik gökyüzü kapalıyken akıntı hareketi doğrulanamadı".into(),
            );
        }
    }
    Ok(())
}
