//! npm run build && cargo run --locked --release --example lake_check
//! Paired timing and visibility checks on the authored forest lake.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Bu kontrol macOS ve Metal gerektirir.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use std::time::Instant;
    use support::{Capture, Record, Result};

    const SAMPLES: usize = 32;
    const PROFILE: usize = 8;

    // Central reflection patch, away from the banks and the sun disc.
    // Subtract the mean change to reduce sensitivity to exposure adaptation.
    fn motion(a: &[u8], b: &[u8]) -> f64 {
        let mut sum = 0.;
        let mut squares = 0.;
        for y in 584..728 {
            for x in 800..1280 {
                let i = 4 * (y * 1920 + x);
                let luma = |p: &[u8]| {
                    (f64::from(p[i]) + 2. * f64::from(p[i + 1]) + f64::from(p[i + 2])) * 0.25
                };
                let change = luma(a) - luma(b);
                sum += change;
                squares += change * change;
            }
        }
        let n = 480. * 144.;
        (squares / n - (sum / n).powi(2)).max(0.).sqrt()
    }

    // Profile only after the serialized samples. Pass intervals can overlap.
    fn profile(capture: &mut Capture, visible: bool) -> Result<()> {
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
        let mut count = 0;
        for row in report.rows.iter().filter(|r| r.label.starts_with("Göl ")) {
            println!(
                "  {} · {}/{} kare · tahmin {:.3} ms · ham {:.3} ms",
                row.label, row.active, PROFILE, row.mean_ms, row.window_ms
            );
            if row.active != PROFILE {
                return Err("Eksik göl geçişi".into());
            }
            count += 1;
        }
        println!("  Göl geçişi sayısı {count} · {PROFILE} GPU örneği");
        if count != if visible { 3 } else { 0 } {
            return Err("Göl geçişleri görünürlükle uyuşmuyor".into());
        }
        Ok(())
    }

    let mut capture = Capture::new(1920, 1080)?;
    let scene = luma_engine::script::Script::with_scene(13)?.frame(1. / 60., 0., [0.; 4])?;
    let mut away = scene.clone();
    let mut pose: Record = [0.; 16];
    pose[0] = 6.;
    // The terrain at (0, 40) rises above 3 m. Face away from the basin.
    pose[2..8].copy_from_slice(&[0., 6., 40., 0., 7., 65.]);
    pose[14] = 46.;
    away.extend_from_slice(&pose);

    println!("Metal 1920×1080 · sabit kamera · 1/60 s adım · 32 ısınma + {SAMPLES} kare");
    println!(
        "Profil kapalı, kare başına GPU beklemeli çizim. Ayrı GPU geçiş süreleri örtüşebilir."
    );
    let mut run = |label: &str, outside: bool, water: bool, wind: bool| -> Result<_> {
        capture.engine.set_sky_time(0.);
        capture.engine.set_water(water);
        capture.engine.set_wind(wind);
        capture.settle(if outside { &away } else { &scene })?;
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
        println!("{label} · ortalama {mean:.3} ms · p95 {p95:.3} ms");
        profile(&mut capture, water && !outside)?;
        Ok((mean, motion(&first, &last), last))
    };

    let (dry, _, bed) = run("Göl · su kapalı", false, false, true)?;
    let (wet, windy, surface) = run("Göl · su açık", false, true, true)?;
    let (_, calm, _) = run("Göl · su açık, rüzgâr kapalı", false, true, false)?;
    let (outside_on, _, _) = run("Kadraj dışı · su açık", true, true, true)?;
    let (outside_off, _, _) = run("Kadraj dışı · su kapalı", true, false, true)?;
    let contrast = motion(&bed, &surface);
    println!(
        "Su açık eksi kapalı · göl {:+.3} ms · kadraj dışı {:+.3} ms",
        wet - dry,
        outside_on - outside_off
    );
    println!(
        "Yansıma bölgesi · parlaklık farkının standart sapması /255 · su açık-kapalı {contrast:.3}"
    );
    println!("32–64. kare farkı · rüzgâr açık {windy:.3} · kapalı {calm:.3}");
    if contrast == 0. || windy <= calm {
        return Err("Su yüzeyini ve rüzgâr hareketini kontrol et".into());
    }
    Ok(())
}
