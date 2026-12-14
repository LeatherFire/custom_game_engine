//! npm run build
//! cargo run --release --locked --example plant_culling -- --scene nature --batching
//! cargo run --release --locked --example plant_culling -- --scene nature
//! cargo run --release --locked --example plant_culling -- --scene lake --profile
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Bu ölçüm macOS ve Metal gerektirir.");
}

#[cfg(target_os = "macos")]
#[allow(dead_code)] // Ortak Capture'ın piksel okuma bölümünü ölçümde kullanmıyoruz.
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::time::Instant;
    use support::Capture;

    const USAGE: &str = "plant_culling [--scene nature|lake] [--quick] [--profile] [--batching]";
    const STILL: [f32; 4] = [0.; 4];
    const COUNTERS: [&str; 7] = [
        "Kamera bitki üçgeni",
        "Güneş bitki üçgeni",
        "Gövde arkasında elenen parça",
        "Gövde arkasında elenen üçgen",
        "Kamera bitki çizim çağrısı",
        "Güneş bitki çizim çağrısı",
        "Ayna toplam çizim çağrısı",
    ];
    #[derive(Default)]
    struct Samples {
        ms: Vec<f64>,
        totals: [u64; COUNTERS.len()],
    }

    let mut args = std::env::args().skip(1);
    let mut scene = None;
    let mut quick = false;
    let mut profile = false;
    let mut batching = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--batching" if !batching => batching = true,
            "--quick" if !quick => quick = true,
            "--profile" if !profile => profile = true,
            "--scene" if scene.is_none() => scene = Some(args.next().ok_or(USAGE)?),
            "nature" | "lake" if scene.is_none() => scene = Some(arg),
            _ => return Err(USAGE.into()),
        }
    }
    let name = scene.as_deref().unwrap_or("nature");
    let slot = match name {
        "nature" => 3,
        "lake" => 13,
        _ => return Err(USAGE.into()),
    };
    let (fixed, orbit, order): (usize, usize, &[bool]) = if quick {
        (12, 36, &[false, true])
    } else {
        (32, 120, &[false, true, true, false])
    };
    let turn = [0., 0., 0., std::f32::consts::TAU / orbit as f32];
    let packet = Script::with_scene(slot)?.frame(1. / 60., 0., STILL)?;
    let mut cap = Capture::new(1920, 1080)?;
    cap.engine.set_gpu_profiling(false);
    cap.engine.set_wind(true);
    println!("Metal · {name} · 1920×1080 · 1/60 s adım · panel kapalı");
    let prepare = |cap: &mut Capture, enabled| -> support::Result<()> {
        // Her blokta aynı kamera, saat, TAA ve aydınlatma döngüsü.
        cap.engine.set_sky_time(0.);
        cap.engine.set_plant_culling(batching || enabled);
        cap.engine.set_tree_batching(batching && enabled);
        cap.settle(&packet)?;
        cap.engine.device.poll(wgpu::PollType::Wait)?;
        Ok(())
    };
    let change = if batching {
        "ağaç gruplama"
    } else {
        "yeni eleme"
    };
    if profile {
        // GPU intervals can overlap. Never mix them into the normal timings.
        println!("GPU turu · 32 ısınma · A önceki çizim · B {change} · geçişler örtüşebilir");
        for &enabled in order {
            prepare(&mut cap, enabled)?;
            cap.engine.set_gpu_profiling(true);
            for _ in 0..orbit {
                cap.tick_with_input(&[], turn)?;
                cap.engine.finish_gpu_profile()?;
            }
            let report = cap
                .engine
                .gpu_profile()
                .ok_or("GPU zaman damgaları okunamadı")?;
            cap.engine.set_gpu_profiling(false);
            if report.frames != orbit || report.skipped != 0 {
                return Err("Eksik GPU örneği".into());
            }
            let mode = if enabled { "B" } else { "A" };
            println!(
                "{mode} · {orbit} kare · toplam GPU aralığı {:.4} ms",
                report.span_ms
            );
            for row in report.rows {
                if row.label.ends_with("gölge") || row.label == "Geometri (G-buffer)" {
                    println!(
                        "  {} · {} kare · {:.4} ms",
                        row.label, row.active, row.window_ms
                    );
                }
            }
        }
        return Ok(());
    }
    println!("GPU profili kapalı");
    println!(
        "A önceki çizim · B {change} · blok başına 32 ısınma · GPU bitişi dahil, piksel okuması yok"
    );

    for (label, frames, input) in [("Sabit", fixed, STILL), ("Tur", orbit, turn)] {
        let mut pair = [Samples::default(), Samples::default()];
        for &enabled in order {
            prepare(&mut cap, enabled)?;
            let group = &mut pair[usize::from(enabled)];
            let first = group.ms.len();
            for _ in 0..frames {
                let start = Instant::now();
                cap.tick_with_input(&[], input)?;
                cap.engine.device.poll(wgpu::PollType::Wait)?;
                group.ms.push(start.elapsed().as_secs_f64() * 1000.);
                let [(eye, _), (sun, _)] = cap.engine.vegetation_triangles();
                let work = [eye, sun]
                    .into_iter()
                    .chain(cap.engine.plant_work())
                    .chain([cap.engine.lake_work()[4]]);
                for (total, count) in group.totals.iter_mut().zip(work) {
                    *total += count;
                }
            }
            let mean = group.ms[first..].iter().sum::<f64>() / frames as f64;
            let mode = if enabled { "B" } else { "A" };
            println!("{label} {mode} · {frames} kare · {mean:.3} ms");
        }
        let [a, b] = pair.map(|mut group| {
            let n = group.ms.len();
            let mean = group.ms.iter().sum::<f64>() / n as f64;
            group.ms.sort_unstable_by(f64::total_cmp);
            let p95 = group.ms[(n * 95).div_ceil(100) - 1];
            (mean, p95, group.totals.map(|x| x as f64 / n as f64))
        });
        println!(
            "{label} A → B · {:.3} → {:.3} ms ({:+.2}%) · p95 {:.3} → {:.3} ms · {:.1} → {:.1} FPS",
            a.0,
            b.0,
            (b.0 / a.0 - 1.) * 100.,
            a.1,
            b.1,
            1000. / a.0,
            1000. / b.0
        );
        for (i, title) in COUNTERS.iter().enumerate() {
            if a.2[i] == 0. && b.2[i] == 0. {
                continue;
            }
            println!("  {title}/kare · {:.2} → {:.2}", a.2[i], b.2[i]);
        }
        if a.2[0] == 0. || a.2[1] == 0. {
            return Err("Referansta kamera veya güneş için bitki çizimi yok".into());
        }
    }
    Ok(())
}
