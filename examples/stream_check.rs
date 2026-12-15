//! B02 · node scripts/check-stream.mjs · Metal measurement and PNG checks.
#[cfg(target_os = "macos")]
pub mod support;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Bu test için Metal gerekir.");
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use std::{env, path::PathBuf};
    let mut args = env::args_os().skip(1);
    let action = args.next();
    let dir = PathBuf::from(args.next().ok_or("Çıktı dizini eksik")?);
    let no_stream = match args.next() {
        None => false,
        Some(s) if s == "--no-stream" => true,
        _ => return Err("Geçersiz parametre".into()),
    };
    if args.next().is_some() {
        return Err("Fazla parametre".into());
    }
    match action.as_deref().and_then(|s| s.to_str()) {
        Some("--compare") if !no_stream => check::compare(&dir),
        Some("--timing") => check::run(&dir, !no_stream, false),
        Some("--capture") => check::run(&dir, !no_stream, true),
        _ => Err("Beklenen · --timing|--capture|--compare DİZİN [--no-stream]".into()),
    }
}

#[cfg(target_os = "macos")]
mod check {
    use super::support::{Capture, Record, Result};
    use luma_engine::script::Script;
    use std::{fs, path::Path, time::Instant};

    const SIZE: (u32, u32) = (1920, 1080);
    const WARM: usize = 32;

    fn rss_bytes() -> Result<u64> {
        let output = std::process::Command::new("/bin/ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()?;
        Ok(std::str::from_utf8(&output.stdout)?.trim().parse::<u64>()? * 1024)
    }

    fn route(dir: &Path) -> Result<Vec<(Record, bool)>> {
        let mut steps = Vec::new();
        for row in fs::read_to_string(dir.join("route.tsv"))?.lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            if fields.len() != 9 || fields[0].parse::<usize>()? != steps.len() {
                return Err("Eksik kamera kaydı".into());
            }
            let mut camera = [0.; 16];
            camera[0] = 6.;
            for (value, field) in camera[2..8].iter_mut().zip(&fields[3..]) {
                *value = field.parse::<f32>()?;
                if !value.is_finite() {
                    return Err("Geçersiz kamera konumu".into());
                }
            }
            camera[9..12].fill(1.);
            camera[13] = 1.;
            camera[14] = 52.;
            steps.push((camera, fields[2] == "1"));
        }
        if steps.is_empty() {
            return Err("Boş rota".into());
        }
        Ok(steps)
    }

    pub fn run(dir: &Path, enabled: bool, capture: bool) -> Result<()> {
        let path = route(dir)?;
        let laps = if capture { 1 } else { 2 };
        let mut measurements = Vec::with_capacity(WARM + path.len() * laps);
        let mut rss = Vec::with_capacity(laps);
        let out = dir.join(if enabled {
            "metal-stream"
        } else {
            "metal-full"
        });
        if capture {
            fs::create_dir(&out)?;
        }
        let startup = Instant::now();
        let mut script = Script::with_scene(17)?;
        let mut target = Capture::new(SIZE.0, SIZE.1)?;
        target.engine.set_streaming(enabled);
        let dt = 1. / 60.;
        let mut first = 0;
        for i in 0..WARM {
            let start = Instant::now();
            target.tick(&script.frame(dt, i as f32 * dt, [0.; 4])?)?;
            target.engine.device.poll(wgpu::PollType::Wait)?;
            if i == 0 {
                first = startup.elapsed().as_nanos();
            }
            measurements.push((start.elapsed().as_nanos(), target.engine.stream_stats()));
        }

        // Keep both laps on one engine. Read counters only after the GPU
        // fence and perform all PNG copies in independent capture runs.
        for i in 0..path.len() * laps {
            let (camera, save) = path[i % path.len()];
            let start = Instant::now();
            let mut commands = script.frame(dt, (WARM + i) as f32 * dt, [0.; 4])?;
            commands.extend(camera);
            target.tick(&commands)?;
            target.engine.device.poll(wgpu::PollType::Wait)?;
            measurements.push((start.elapsed().as_nanos(), target.engine.stream_stats()));
            if (i + 1).is_multiple_of(path.len()) {
                rss.push(rss_bytes()?);
            }
            if capture && save {
                image::save_buffer(
                    out.join(format!("{i:03}.png")),
                    &target.read()?,
                    SIZE.0,
                    SIZE.1,
                    image::ColorType::Rgba8,
                )?;
            }
        }
        print!("{first}");
        for n in rss {
            print!("\t{n}");
        }
        println!();
        for (ns, counts) in measurements {
            print!("{ns}");
            for n in counts {
                print!("\t{n}");
            }
            println!();
        }
        Ok(())
    }

    pub fn compare(dir: &Path) -> Result<()> {
        let path = route(dir)?;
        println!("a\tb\tframe\tmae\tpeak\tgt3\tgt10\tgt32");
        for (a, b) in [
            ("metal-full", "metal-stream"),
            ("web-full", "web-stream"),
            ("web-full", "web-fault"),
            ("metal-full", "web-full"),
            ("metal-stream", "web-stream"),
        ] {
            for (frame, (_, save)) in path.iter().enumerate() {
                if !save {
                    continue;
                }
                let read = |variant: &str| -> Result<image::RgbImage> {
                    let file = dir.join(variant).join(format!("{frame:03}.png"));
                    let img = image::open(file)?.into_rgb8();
                    if img.dimensions() != SIZE {
                        return Err("Beklenmeyen görüntü boyutu".into());
                    }
                    Ok(img)
                };
                let (left, right) = (read(a)?, read(b)?);
                let mut sum = 0_u64;
                let mut peak = 0;
                let mut over = [0; 3];
                for (x, y) in left.pixels().zip(right.pixels()) {
                    let mut delta = 0;
                    for (l, r) in x.0.into_iter().zip(y.0) {
                        let d = l.abs_diff(r);
                        delta = delta.max(d);
                        sum += u64::from(d);
                    }
                    peak = peak.max(delta);
                    for (count, threshold) in over.iter_mut().zip([3, 10, 32]) {
                        *count += u32::from(delta > threshold);
                    }
                }
                let mean = sum as f64 / left.as_raw().len() as f64;
                let [small, medium, large] = over;
                println!("{a}\t{b}\t{frame}\t{mean:.8}\t{peak}\t{small}\t{medium}\t{large}");
            }
        }
        Ok(())
    }
}
