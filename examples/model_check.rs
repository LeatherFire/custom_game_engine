//! cargo run --release --example model_check -- assets/ev.glb
//! GPU gerektirmeyen ortak çözümleme ya da Q03’te tek bir gerçek Metal karesi.
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("assets/ altında bir .glb veya .gltf yolu gerekli")?;
    if path == "--compare" {
        let a = image::open(args.next().ok_or("İlk kare gerekli")?)?.into_rgb8();
        let b = image::open(args.next().ok_or("İkinci kare gerekli")?)?.into_rgb8();
        if a.dimensions() != (768, 512) || b.dimensions() != a.dimensions() {
            return Err("768 × 512 çift gerekli".into());
        }
        let (mut total, mut peak, mut changed) = (0_u64, 0_u8, 0_u32);
        for (p, q) in a.pixels().zip(b.pixels()) {
            changed += u32::from(p != q);
            for (u, v) in p.0.into_iter().zip(q.0) {
                let d = u.abs_diff(v);
                total += u64::from(d);
                peak = peak.max(d);
            }
        }
        let mut diff = gltf::json::Value::Null;
        diff["mae"] = (total as f64 / a.as_raw().len() as f64).into();
        diff["peak"] = peak.into();
        diff["pixels"] = changed.into();
        println!("{diff}");
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    if let Some(file) = args.next() {
        use std::{fs, time::Instant};
        let out = args.next().ok_or("PNG yolu eksik")?;
        let input = fs::read(file)?;
        if input.len() % 4 != 0 {
            return Err("Geçersiz paket".into());
        }
        let packet = input
            .chunks_exact(4)
            .map(|x| f32::from_le_bytes(x.try_into().unwrap()))
            .collect::<Vec<_>>();
        let mut view = support::Capture::new(768, 512)?;
        let wait = |c: &support::Capture| -> support::Result<()> {
            c.engine.queue.submit([]);
            c.engine.device.poll(wgpu::PollType::Wait)?;
            Ok(())
        };
        wait(&view)?;
        let start = Instant::now();
        let result = view.tick(&packet);
        wait(&view)?;
        let ms = start.elapsed().as_secs_f64() * 1000.;
        let report = view
            .engine
            .model_report(&path)
            .ok_or("Model raporu kaydedilmedi")?;
        let mut record = gltf::json::Value::Null;
        record["ms"] = ms.into();
        record["report"] = gltf::json::deserialize::from_str(&report)?;
        if record["report"]["status"] != "error" {
            result?;
            image::save_buffer(&out, &view.read()?, 768, 512, image::ColorType::Rgba8)?;
            if let Some(second) = args.next() {
                for _ in 1..32 {
                    view.tick(&[])?;
                }
                image::save_buffer(second, &view.read()?, 768, 512, image::ColorType::Rgba8)?;
            }
        } else if result.is_ok() {
            return Err("Başarısız model kabul edildi".into());
        }
        println!("{record}");
        return Ok(());
    }
    let report = luma_engine::check_model(&path);
    println!("{report:#}");
    if report["status"] == "error" {
        std::process::exit(2);
    }
    Ok(())
}
