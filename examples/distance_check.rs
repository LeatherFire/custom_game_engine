//! B03 · Aynı TS kare paketlerini Metal'de oynat ve iki çekimi karşılaştır.
#[cfg(target_os = "macos")]
pub mod support;

use image::RgbImage;
use std::{collections::BTreeMap, env, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SIZE: (u32, u32) = (1920, 1080);

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        #[cfg(target_os = "macos")]
        [action, dir] if action == "--record" => record(Path::new(dir)),
        [action, a, b] if action == "--compare" => compare(Path::new(a), Path::new(b)),
        _ => {
            Err("Beklenen · --record DİZİN (Metal) veya --compare PNG_DİZİNİ_1 PNG_DİZİNİ_2".into())
        }
    }
}

// LE u32 sayı, LE u32 çekim bayrağı, ardından belirtilen sayıda LE f32.
// Bir adımın paketi boşken de gökyüzü, rüzgâr ve zaman ilerlemeli.
#[cfg(any(target_os = "macos", test))]
fn packets(mut bytes: &[u8]) -> Result<Vec<(Vec<f32>, bool)>> {
    let mut frames = Vec::new();
    while !bytes.is_empty() {
        let (header, rest) = bytes.split_at_checked(8).ok_or("Eksik paket başlığı")?;
        let count = u32::from_le_bytes(header[..4].try_into()?) as usize;
        let shot = match u32::from_le_bytes(header[4..].try_into()?) {
            0 => false,
            1 => true,
            _ => return Err("Geçersiz çekim bayrağı".into()),
        };
        let len = count.checked_mul(4).ok_or("Paket çok büyük")?;
        let (data, next) = rest.split_at_checked(len).ok_or("Eksik kare paketi")?;
        let packet = data
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
            .collect();
        frames.push((packet, shot));
        bytes = next;
    }
    if frames.is_empty() {
        return Err("Boş rota".into());
    }
    Ok(frames)
}

#[cfg(target_os = "macos")]
fn record(dir: &Path) -> Result<()> {
    use std::{io::Write, time::Instant};
    let steps = packets(&fs::read(dir.join("packets.bin"))?)?;
    // Optional view deltas follow the same four-float input as the live hosts.
    let controls = dir.join("view.bin");
    let mut input = vec![[0.; 4]; steps.len()];
    if controls.try_exists()? {
        let bytes = fs::read(controls)?;
        if bytes.len() != 16 * steps.len() {
            return Err("Kamera ve paket kayıtları farklı uzunlukta".into());
        }
        for (v, raw) in input.iter_mut().flatten().zip(bytes.chunks_exact(4)) {
            *v = f32::from_le_bytes(raw.try_into()?);
            if !v.is_finite() {
                return Err("Geçersiz kamera girdisi".into());
            }
        }
    }
    let out = dir.join("metal");
    fs::create_dir(&out)?;
    let mut target = support::Capture::new(SIZE.0, SIZE.1)?;
    let mut measurements = Vec::with_capacity(steps.len());
    let mut reflections = Vec::with_capacity(steps.len());
    let mut gi = env::var_os("LUMA_GI_STATS").map(|_| Vec::with_capacity(steps.len()));
    let profile = env::var("LUMA_SKIN_PROFILE").is_ok_and(|value| value == "1");
    for (frame, (packet, shot)) in steps.iter().enumerate() {
        if profile && frame == 32 {
            target.engine.set_gpu_profiling(true);
        }
        let start = Instant::now();
        target.tick_with_input(packet, input[frame])?;
        target.engine.device.poll(wgpu::PollType::Wait)?;
        // Okuma, sayaçlar ve PNG sıkıştırması kare süresinin dışında.
        measurements.push((start.elapsed().as_nanos(), target.engine.stream_stats()));
        reflections.push(target.engine.reflection_work());
        if let Some(rows) = &mut gi {
            rows.push(target.engine.gi_work());
        }
        if *shot {
            image::save_buffer(
                out.join(format!("{frame:03}.png")),
                &target.read()?,
                SIZE.0,
                SIZE.1,
                image::ColorType::Rgba8,
            )?;
        }
    }
    if profile {
        // WebGPU benchmark_profile ile aynı sütunlar. Okuma için yeni kare çizme.
        let path = dir.join("metal-gpu.txt");
        if !target.engine.gpu_profiling_supported() {
            fs::write(path, "unsupported")?;
        } else if !target.engine.gpu_profiling() {
            fs::write(path, "insufficient frames")?;
        } else {
            target.engine.finish_gpu_profile()?;
            let report = target
                .engine
                .gpu_profile()
                .ok_or("Metal GPU zaman damgaları okunamadı")?;
            let mut rows = Vec::new();
            writeln!(
                rows,
                "{}\t{}\t{:.6}\t{:.6}",
                report.frames, report.skipped, report.span_ms, report.p95_ms
            )?;
            for row in report.rows {
                writeln!(
                    rows,
                    "{}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{}",
                    row.label, row.mean_ms, row.active_ms, row.p95_ms, row.window_ms, row.active
                )?;
            }
            fs::write(path, rows)?;
        }
    }
    let mut results = Vec::new();
    writeln!(
        results,
        "frame\tns\tresident\tpending\tnear\tnear_missing\trequested\tloaded\tevicted\tfailed\ttransferred_bytes\tgpu_bytes\twanted\tpeak_pending"
    )?;
    for (frame, (ns, stats)) in measurements.into_iter().enumerate() {
        write!(results, "{frame}\t{ns}")?;
        for n in stats {
            write!(results, "\t{n}")?;
        }
        writeln!(results)?;
    }
    fs::write(dir.join("metal.tsv"), results)?;
    if let Some(gi) = gi {
        let mut rows = Vec::new();
        writeln!(
            rows,
            "frame\tmoved\tchanged\tstatic\tlive\trecord\treuse\tsamples\tbytes"
        )?;
        for (frame, stats) in gi.into_iter().enumerate() {
            write!(rows, "{frame}")?;
            for n in stats {
                write!(rows, "\t{n}")?;
            }
            writeln!(rows)?;
        }
        fs::write(dir.join("gi.tsv"), rows)?;
    }
    if env::var_os("LUMA_REFLECTION_STATS").is_some() {
        let mut rows = Vec::new();
        writeln!(
            rows,
            "frame\trelit\tdrawn\tcold\tmoved\tposed\tprior\tchanged\tfallback\tinput\tclipped\tsubmitted\trequested\tkept_empty"
        )?;
        for (frame, stats) in reflections.into_iter().enumerate() {
            let [_, drawn, _, moved, ..] = stats;
            write!(rows, "{frame}")?;
            for n in stats {
                write!(rows, "\t{n}")?;
            }
            writeln!(rows, "\t{}", moved & !drawn)?;
        }
        fs::write(dir.join("reflections.tsv"), rows)?;
    }
    let skin = target.engine.skin_stats();
    if skin[0] != 0 {
        fs::write(dir.join("metal-skin.json"), format!("{skin:?}"))?;
    }
    Ok(())
}

fn shots(dir: &Path) -> Result<BTreeMap<usize, String>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let name = entry?
            .file_name()
            .into_string()
            .map_err(|_| "Geçersiz ad")?;
        if let Some(stem) = name.strip_suffix(".png")
            && files.insert(stem.parse::<usize>()?, name).is_some()
        {
            return Err("Aynı kare için birden fazla PNG var".into());
        }
    }
    Ok(files)
}

#[derive(Default)]
struct Difference {
    sum: u64,
    peak: u8,
    over: [u32; 3],
    temporal: u64,
}

fn difference(a: &RgbImage, b: &RgbImage, old: Option<&(RgbImage, RgbImage)>) -> Difference {
    let mut stats = Difference::default();
    for (i, (left, right)) in a.pixels().zip(b.pixels()).enumerate() {
        let mut peak = 0;
        for c in 0..3 {
            let error = left[c].abs_diff(right[c]);
            stats.sum += u64::from(error);
            peak = peak.max(error);
            if let Some((old_a, old_b)) = old {
                // İşareti koru. Ters yönde hareket aynı büyüklükte olabilir.
                let j = i * 3 + c;
                let da = i16::from(left[c]) - i16::from(old_a.as_raw()[j]);
                let db = i16::from(right[c]) - i16::from(old_b.as_raw()[j]);
                stats.temporal += u64::from(da.abs_diff(db));
            }
        }
        stats.peak = stats.peak.max(peak);
        for (n, threshold) in stats.over.iter_mut().zip([3, 10, 32]) {
            *n += u32::from(peak > threshold);
        }
    }
    stats
}

fn compare(a: &Path, b: &Path) -> Result<()> {
    let files = shots(a)?;
    if files.is_empty() || files != shots(b)? {
        return Err("PNG kümeleri boş veya farklı".into());
    }
    let mut previous = None;
    println!("frame\tmae\tpeak\tgt3\tgt10\tgt32\ttemporal_mae");
    for (frame, name) in files {
        let read = |dir: &Path| -> Result<RgbImage> {
            let img = image::open(dir.join(&name))?.into_rgb8();
            if img.dimensions() != SIZE {
                return Err(format!("1920 × 1080 bekleniyor · {name}").into());
            }
            Ok(img)
        };
        let pair = (read(a)?, read(b)?);
        let channels = pair.0.as_raw().len() as f64;
        let stats = difference(&pair.0, &pair.1, previous.as_ref());
        let mean = stats.sum as f64 / channels;
        let [gt3, gt10, gt32] = stats.over;
        let motion = if previous.is_some() {
            format!("{:.8}", stats.temporal as f64 / channels)
        } else {
            "NA".to_owned()
        };
        println!(
            "{frame}\t{mean:.8}\t{}\t{gt3}\t{gt10}\t{gt32}\t{motion}",
            stats.peak
        );
        previous = Some(pair);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_preserves_empty_ticks_and_rejects_truncated_records() {
        let bytes: Vec<_> = [0, 1, 1, 0, (-0.25_f32).to_bits()]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        assert_eq!(
            packets(&bytes).unwrap(),
            [(vec![], true), (vec![-0.25], false)]
        );
        assert!(packets(&bytes[..19]).is_err());
        assert!(packets(&bytes[..9]).is_err());
        assert!(packets(&[0, 0, 0, 0, 2, 0, 0, 0]).is_err());
    }

    #[test]
    fn counts_each_pixel_once_and_preserves_signed_motion() {
        let black = RgbImage::new(2, 1);
        let lit = RgbImage::from_raw(2, 1, vec![10, 7, 0, 33, 255, 255]).unwrap();
        let old = (lit.clone(), black.clone());
        let stats = difference(&black, &lit, Some(&old));
        assert_eq!(stats.sum, 560);
        assert_eq!(stats.peak, 255);
        assert_eq!(stats.over, [2, 1, 1]);
        assert_eq!(stats.temporal, 1120);
    }
}
