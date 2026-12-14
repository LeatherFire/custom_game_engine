//! npm run build && cargo run --locked --release --example lake_culling
//! Görüntü kontrolünden bağımsız süre ölçümü için sona "-- --bench" ekleyin.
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

    const WIDTH: u32 = 1920;
    const HEIGHT: u32 = 1080;
    const STILL: [f32; 4] = [0.; 4];
    type Work = [u64; 6];

    fn prepare(cap: &mut Capture, scene: &[f32], cull: bool) -> Result<()> {
        cap.engine.set_gpu_profiling(false);
        cap.engine.set_sky_time(0.);
        cap.engine.set_wind(true);
        // Isolate the mirror. Receiver culling now follows the mirror
        // crop, which would also change the number of sun casters.
        cap.engine.set_plant_culling(false);
        cap.engine.set_lake_culling(cull);
        cap.settle(scene)?;
        cap.engine.device.poll(wgpu::PollType::Wait)?;
        Ok(())
    }

    fn camera(pose: [f32; 6]) -> Record {
        let mut packet = [0.; 16];
        packet[0] = 6.;
        packet[2..8].copy_from_slice(&pose);
        packet[14] = 46.;
        packet
    }

    // Metal'de aynı ayarlarla bağımsız çizimler bile değişebiliyor.
    // Bu sınırlar büyük bozulmaları yakalar, piksel eşitliği kanıtı vermez.
    const MAX_MEAN: f64 = 0.02;
    const MAX_PERCENT: f64 = 0.03;
    const MAX_BLOCK: f64 = 12.;
    const SIDE: usize = 8;

    #[derive(Default)]
    struct ErrorStats {
        pixels: u64,
        changed: u64,
        over_two: u64,
        rgb_sum: u64,
        peak: u8,
        block_sum: u32,
    }

    impl ErrorStats {
        fn add(&mut self, a: &[u8], b: &[u8]) {
            const STRIDE: usize = WIDTH as usize * 4;
            assert_eq!(a.len(), STRIDE * HEIGHT as usize);
            assert_eq!(a.len(), b.len());
            self.pixels += (a.len() / 4) as u64;
            // 1920 ve 1080 sekize tam bölünür. Blokları her karede
            // sıfırla, aynı anda yalnızca bir blok satırının toplamını tut.
            for (rows_a, rows_b) in a
                .chunks_exact(STRIDE * SIDE)
                .zip(b.chunks_exact(STRIDE * SIDE))
            {
                if rows_a == rows_b {
                    continue;
                }
                let mut blocks = [0u32; WIDTH as usize / SIDE];
                for (i, (x, y)) in rows_a
                    .chunks_exact(4)
                    .zip(rows_b.chunks_exact(4))
                    .enumerate()
                {
                    if x == y {
                        continue;
                    }
                    assert_eq!(x[3], y[3], "Alfa değişti");
                    let rgb = [
                        x[0].abs_diff(y[0]),
                        x[1].abs_diff(y[1]),
                        x[2].abs_diff(y[2]),
                    ];
                    let largest = rgb[0].max(rgb[1]).max(rgb[2]);
                    self.peak = self.peak.max(largest);
                    self.changed += 1;
                    self.over_two += u64::from(largest > 2);
                    let sum = rgb.into_iter().map(u32::from).sum::<u32>();
                    self.rgb_sum += u64::from(sum);
                    blocks[(i % WIDTH as usize) / SIDE] += sum;
                }
                self.block_sum = self.block_sum.max(*blocks.iter().max().unwrap());
            }
        }

        fn report(&self, label: &str) -> bool {
            let mean = self.rgb_sum as f64 / (self.pixels * 3) as f64;
            let percent = self.over_two as f64 * 100. / self.pixels as f64;
            let block = f64::from(self.block_sum) / (SIDE * SIDE * 3) as f64;
            println!(
                "{label} · farklı piksel {}/{} · RGB MAE {mean:.7} · >2 %{percent:.7} · tepe {} · en yüksek {SIDE}×{SIDE} MAE {block:.4}",
                self.changed, self.pixels, self.peak
            );
            mean <= MAX_MEAN && percent <= MAX_PERCENT && block <= MAX_BLOCK
        }
    }

    fn check(scene: &[f32]) -> Result<()> {
        // Üç bağımsız geçmişte aynı poz, rüzgâr, saat ve TAA adımı.
        // Görüntüleri her kareden sonra serbest bırak.
        let mut a = Capture::new(WIDTH, HEIGHT)?;
        let mut control = Capture::new(WIDTH, HEIGHT)?;
        let mut b = Capture::new(WIDTH, HEIGHT)?;
        prepare(&mut a, scene, false)?;
        prepare(&mut control, scene, false)?;
        prepare(&mut b, scene, true)?;
        let mut total = 0;
        let mut aa = ErrorStats::default();
        let mut ab = ErrorStats::default();
        let mut reduced = false;
        println!("A eleme kapalı · B açık · 32 ısınma · yansıma sayaçları A → B");
        println!(
            "A/A bir kontrol çifti, A/B iki referansla eşit ağırlıklı iki çift. Tepe ve blok için en kötü değer."
        );
        println!(
            "İki kolda toplam sınır · RGB MAE ≤ {MAX_MEAN}/255 · en az bir kanalı 2'yi aşan piksel ≤ %{MAX_PERCENT} · {SIDE}×{SIDE} MAE ≤ {MAX_BLOCK}/255"
        );
        for (label, frames, cut, input, wind) in [
            ("Sabit", 8, None, STILL, true),
            ("Su hizasına", 12, None, [0.84, -1.8, -37., 0.], true),
            ("Dönüş", 12, None, [-0.84, 1.8, 37., 0.], true),
            ("Kıyı", 8, Some([0., 2.4, 26., 0., 0., 23.]), STILL, true),
            ("Yüksek", 8, Some([6., 21., 36., 0., 0., 0.]), STILL, true),
            ("Kenar", 8, Some([0., 6., 40., 21., 3., 35.]), STILL, true),
            ("Ters", 4, Some([0., 6., 40., 0., 7., 65.]), STILL, true),
            (
                "Rüzgârsız",
                8,
                Some([0., 1.72, 29.1, 0., 0.9, 16.]),
                STILL,
                false,
            ),
        ] {
            a.engine.set_wind(wind);
            control.engine.set_wind(wind);
            b.engine.set_wind(wind);
            let pose = cut.map(camera);
            let start = (aa.changed, ab.changed);
            for i in 0..frames {
                let packet: &[f32] = match &pose {
                    Some(p) if i == 0 => p,
                    _ => &[],
                };
                a.tick_with_input(packet, input)?;
                let before = a.read()?;
                control.tick_with_input(packet, input)?;
                let repeat = control.read()?;
                b.tick_with_input(packet, input)?;
                let after = b.read()?;
                let old = a.engine.lake_work();
                let new = b.engine.lake_work();
                if old != control.engine.lake_work()
                    || a.engine.vegetation_triangles() != control.engine.vegetation_triangles()
                {
                    return Err(
                        format!("{label} · kontrol çizimleri aynı geometriyi göndermedi").into(),
                    );
                }
                if label == "Ters" && (old != [0; 6] || new != [0; 6]) {
                    return Err("Kadraj dışındaki göl hâlâ çiziliyor".into());
                }
                if new[0] > old[0]
                    || new[3] > old[3]
                    || a.engine.vegetation_triangles() != b.engine.vegetation_triangles()
                {
                    return Err(format!(
                        "{label} · yansıma yükü arttı veya ana kamera/gölge geometrisi değişti"
                    )
                    .into());
                }
                reduced |= new[0] < old[0] && new[2] < old[2];
                total += 1;
                aa.add(&before, &repeat);
                ab.add(&before, &after);
                ab.add(&repeat, &after);
            }
            let old = a.engine.lake_work();
            let new = b.engine.lake_work();
            println!(
                "{label} · {frames} kare · farklı piksel A/A {}, A/B ort. {:.1} · son karede üçgen {} → {}, ağaç {} → {}, ışık pikseli {} → {}",
                aa.changed - start.0,
                (ab.changed - start.1) as f64 / 2.,
                old[0],
                new[0],
                old[2],
                new[2],
                old[3],
                new[3]
            );
        }
        println!(
            "{total} eşlenmiş kare · mutlak RGB kanal farkları 0–255 · birebir eşitlik testi değildir"
        );
        let control_ok = aa.report("A/A");
        let culling_ok = ab.report("A/B");
        if !control_ok {
            return Err("A/A kontrolü sınırı aştı, ölçüm kararsız".into());
        }
        if !culling_ok {
            return Err("A/B görüntü farkı sınırı aştı".into());
        }
        if !reduced {
            return Err("Yansımada ağaç ve üçgen sayısı düşmedi".into());
        }
        Ok(())
    }

    #[derive(Default)]
    struct Samples {
        ms: Vec<f64>,
        work: Work,
    }

    fn bench(scene: &[f32], quick: bool) -> Result<()> {
        let mut cap = Capture::new(WIDTH, HEIGHT)?;
        let order: &[bool] = if quick {
            &[false, true]
        } else {
            &[false, true, true, false]
        };
        let (fixed, orbit) = if quick { (16, 48) } else { (48, 180) };
        let turn = [0., 0., 0., std::f32::consts::TAU / orbit as f32];
        println!(
            "A eleme kapalı · B açık · her blokta 32 ısınma · GPU bitişi dahil, piksel okuması yok"
        );
        for (name, frames, input) in [("Sabit", fixed, STILL), ("Tur", orbit, turn)] {
            let mut pair = [Samples::default(), Samples::default()];
            for &enabled in order {
                prepare(&mut cap, scene, enabled)?;
                let group = &mut pair[usize::from(enabled)];
                let first = group.ms.len();
                for _ in 0..frames {
                    let start = Instant::now();
                    cap.tick_with_input(&[], input)?;
                    cap.engine.device.poll(wgpu::PollType::Wait)?;
                    group.ms.push(start.elapsed().as_secs_f64() * 1000.);
                    for (sum, value) in group.work.iter_mut().zip(cap.engine.lake_work()) {
                        *sum += value;
                    }
                }
                let mean = group.ms[first..].iter().sum::<f64>() / frames as f64;
                println!(
                    "{name} {} · {frames} kare · {mean:.3} ms",
                    if enabled { "B" } else { "A" }
                );
            }
            let [a, b] = pair.map(|mut group| {
                let n = group.ms.len();
                let mean = group.ms.iter().sum::<f64>() / n as f64;
                group.ms.sort_unstable_by(f64::total_cmp);
                let p95 = group.ms[(n * 95).div_ceil(100) - 1];
                let avg = group.work.map(|x| x as f64 / n as f64);
                (mean, p95, avg)
            });
            println!(
                "{name} A → B · {:.3} → {:.3} ms ({:+.2}%) · p95 {:.3} → {:.3} ms · {:.1} → {:.1} FPS",
                a.0,
                b.0,
                (b.0 / a.0 - 1.) * 100.,
                a.1,
                b.1,
                1000. / a.0,
                1000. / b.0
            );
            for (i, label) in [
                "Üçgen",
                "Bitki üçgeni",
                "Ağaç",
                "Işık pikseli",
                "Çizim çağrısı",
                "Örnek",
            ]
            .iter()
            .enumerate()
            {
                println!("  {label}/kare · {:.1} → {:.1}", a.2[i], b.2[i]);
            }
        }
        Ok(())
    }

    println!("Metal · Orman Gölü · {WIDTH}×{HEIGHT} · 1/60 s adım · panel ve profil kapalı");
    let scene = luma_engine::script::Script::with_scene(13)?.frame(1. / 60., 0., STILL)?;
    match std::env::args().nth(1).as_deref() {
        None => check(&scene),
        Some("--bench") => bench(&scene, false),
        Some("--quick") => bench(&scene, true),
        _ => Err("Kullanım: lake_culling [--bench|--quick]".into()),
    }
}
