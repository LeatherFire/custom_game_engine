//! I02 · Replay the unmodified game bundle in the Metal player. For a film,
//! stdout carries raw RGBA. Audio advances 800 stereo samples per game step.
//! The profiler and the readback path are separate from the timing run.
#[cfg(target_os = "macos")]
pub mod support;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Metal capture requires macOS.");
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::{
        env, fs,
        io::{self, BufWriter, Write},
        path::PathBuf,
        time::Instant,
    };
    use support::Capture;
    let mut args = env::args().skip(1);
    let out = PathBuf::from(args.next().ok_or("expected output folder")?);
    let mode = args
        .next()
        .ok_or("expected film, sample, bench, profile or input")?;
    let slot: u8 = args.next().ok_or("expected starting scene")?.parse()?;
    let steps: u32 = args.next().ok_or("expected frame count")?.parse()?;
    let w: u32 = args.next().unwrap_or_else(|| "1920".to_owned()).parse()?;
    let h = w * 9 / 16;
    let fps: u32 = args.next().unwrap_or_else(|| "30".to_owned()).parse()?;
    if !matches!(fps, 30 | 60) || args.next().is_some() {
        return Err("Expected a capture rate of 30 or 60".into());
    }
    let dt = 1. / 60.;
    let profile = mode == "profile";
    let film = mode == "film";
    let record = film || mode == "sample";
    let interact = mode == "input";
    if !(record || profile || interact || mode == "bench") || steps == 0 || !w.is_multiple_of(64) {
        return Err("Invalid recording mode, count or width".into());
    }
    let start = Instant::now();
    let mut script = Script::with_scene(slot)?;
    let mut target = Capture::new(w, h)?;
    target.engine.device.poll(wgpu::PollType::Wait)?;
    let initialized = Instant::now();
    let mut movie = BufWriter::new(io::stdout().lock());
    let mut pcm = if record {
        Some(BufWriter::new(fs::File::create_new(out.join("mix.f32le"))?))
    } else {
        None
    };
    let save = |t: &Capture, name: &str| -> support::Result<()> {
        image::save_buffer(
            out.join(format!("{name}.png")),
            &t.read()?,
            w,
            h,
            image::ColorType::Rgba8,
        )?;
        Ok(())
    };
    let mut log = BufWriter::new(fs::File::create_new(out.join("metal.tsv"))?);
    writeln!(log, "frame\tcommands_f32\tms")?;
    let mut clock = 0.;
    for i in 0..32 {
        let warmup = if record { 0. } else { dt };
        let packet = script.frame(warmup, clock, [0.; 4])?;
        target
            .engine
            .render(&target.view, &packet, [0.; 4], warmup)?;
        if i == 0 {
            target.engine.device.poll(wgpu::PollType::Wait)?;
            let first = Instant::now();
            let mut startup = fs::File::create_new(out.join("first.tsv"))?;
            writeln!(startup, "init_ms\tfirst_render_ms")?;
            writeln!(
                startup,
                "{:.3}\t{:.3}",
                (initialized - start).as_secs_f64() * 1e3,
                (first - initialized).as_secs_f64() * 1e3
            )?;
        }
        clock += warmup;
    }
    target.engine.device.poll(wgpu::PollType::Wait)?;
    eprintln!(
        "slot {slot} · pick {:?} skin {:?}",
        target.engine.pick_stats(),
        target.engine.skin_stats()
    );
    if interact {
        let mut models = BufWriter::new(fs::File::create_new(out.join("models.jsonl"))?);
        for path in fs::read_dir("assets/night")? {
            let path = path?.path();
            let Some(name) = path.to_str().filter(|s| s.ends_with(".glb")) else {
                continue;
            };
            if let Some(report) = target.engine.model_report(name) {
                writeln!(models, "{report}")?;
            }
        }
        models.flush()?;
        save(&target, "start")?;
        let mut idx = 32;
        let mut hits = fs::File::create_new(out.join("hits.tsv"))?;
        for row in fs::read_to_string(out.join("inputs.tsv"))?.lines().skip(1) {
            let mut fields = row.split('\t');
            let name = fields.next().ok_or("missing label")?;
            if !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') {
                return Err("Bad label".into());
            }
            let count: u32 = fields.next().ok_or("missing steps")?.parse()?;
            let data: Vec<f32> = fields.map(str::parse).collect::<Result<_, _>>()?;
            let [x, y, wheel, axis, keys, u, v]: [f32; 7] =
                data.try_into().map_err(|_| "expected seven input fields")?;
            let hit = if u >= 0. {
                target.engine.pick(u, v)
            } else {
                None
            };
            writeln!(hits, "{name}\t{}", hit.as_deref().unwrap_or("-"))?;
            for i in 0..count {
                let action = if i == 0 && u >= 0. { 1. } else { 0. };
                let input = if i == 0 { [x, y, wheel, axis] } else { [0.; 4] };
                let packet = script.frame_with_hit(
                    dt,
                    clock,
                    input,
                    [keys, u, v, action],
                    hit.as_deref(),
                )?;
                target.engine.render(&target.view, &packet, input, dt)?;
                clock += dt;
                idx += 1;
            }
            save(&target, name)?;
        }
        eprintln!("Input replay · {idx} frames");
        return Ok(());
    }
    if profile {
        target.engine.set_gpu_profiling(true);
        if !target.engine.gpu_profiling() {
            return Err("GPU timestamps unavailable".into());
        }
    }
    if record {
        target.engine.enable_offline_audio();
    }
    for i in 0..steps {
        let start = Instant::now();
        let packet = script.frame(dt, clock, [0.; 4])?;
        target.tick(&packet)?;
        clock += dt;
        if !record {
            target.engine.device.poll(wgpu::PollType::Wait)?;
            let ms = start.elapsed().as_secs_f64() * 1e3;
            writeln!(log, "{}\t{}\t{ms:.4}", i + 33, packet.len())?;
        }
        if let Some(audio) = &mut pcm {
            let mut samples = [0f32; 1600];
            target.engine.mix_offline_audio(&mut samples)?;
            audio.write_all(bytemuck::cast_slice(&samples))?;
            if film && i.is_multiple_of(60 / fps) {
                movie.write_all(&target.read()?)?;
            }
            if i % 60 == 29 || i == steps - 1 {
                save(&target, &format!("frame-{:04}", i + 1))?;
                if i % 300 == 29 {
                    eprintln!("Metal · {}/{}", i + 1, steps)
                }
            }
        }
    }
    movie.flush()?;
    if let Some(audio) = &mut pcm {
        audio.flush()?;
    }
    if !record {
        save(&target, "last")?;
    }
    if profile {
        target.engine.finish_gpu_profile()?;
        let report = target.engine.gpu_profile().ok_or("missing GPU report")?;
        let mut tsv = fs::File::create_new(out.join("gpu.tsv"))?;
        writeln!(tsv, "stage\tactive\tmean\tp95\tactive_ms")?;
        writeln!(
            tsv,
            "span\t{}\t{:.4}\t{:.4}\t-",
            report.frames, report.span_ms, report.p95_ms
        )?;
        for row in report.rows {
            writeln!(
                tsv,
                "{}\t{}\t{:.4}\t{:.4}\t{:.4}",
                row.label, row.active, row.mean_ms, row.p95_ms, row.active_ms
            )?;
        }
    }
    log.flush()?;
    eprintln!("Metal · {steps} frames");
    Ok(())
}
