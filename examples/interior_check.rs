//! I01 · Fixed-camera full quality. Frame 32 is paired with Chrome.
//! Readback and simulation pacing are kept out of GPU completion times.
#[cfg(target_os = "macos")]
pub mod support;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Recording the reference requires macOS and Metal.");
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::{env, fs, io::Write, path::PathBuf, time::Instant};
    use support::Capture;

    let out = PathBuf::from(env::args_os().nth(1).ok_or("expected capture dir")?);
    let plan = fs::read_to_string(out.join("route.tsv"))?;
    let mut timings = fs::File::create_new(out.join("metal.tsv"))?;
    writeln!(timings, "scene\tframe\tms")?;
    for row in plan.lines().skip(1) {
        let mut fields = row.split('\t');
        let scene = fields.next().ok_or("scene")?;
        let mut script = Script::with_scene(fields.next().ok_or("slot")?.parse()?)?;
        let count: usize = fields.next().ok_or("count")?.parse()?;
        let mut off = Vec::new();
        let mut unshadow = Vec::new();
        for id in fields {
            // Test route only. Leave light IDs, poses, powers, colours and
            // the wide position bit intact. Compare the same frame 32.
            if let Some(offset) = id.strip_prefix("plain@") {
                unshadow.push(offset.parse::<usize>()?);
                continue;
            }
            let mut packet = [0.; 16];
            packet[0] = 35.;
            packet[1] = id.parse()?;
            off.extend(packet);
        }
        let mut target = Capture::new(1920, 1080)?;
        let save = |t: &Capture, name: &str| -> support::Result<()> {
            image::save_buffer(
                out.join(format!("metal-{scene}{name}.png")),
                &t.read()?,
                1920,
                1080,
                image::ColorType::Rgba8,
            )?;
            Ok(())
        };
        let dt = 1. / 60.;
        for i in 0..32 {
            let mut packet = script.frame(dt, i as f32 * dt, [0.; 4])?;
            if i == 0 {
                for &offset in &unshadow {
                    let op = packet.get_mut(offset).ok_or("missing light command")?;
                    assert!(matches!((*op as u32) & !16, 41 | 42));
                    *op -= 8.;
                }
            }
            target.tick(&packet)?;
        }
        save(&target, "")?;
        for i in 32..(32 + count) {
            let start = Instant::now();
            target.tick(&script.frame(dt, i as f32 * dt, [0.; 4])?)?;
            target.engine.device.poll(wgpu::PollType::Wait)?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            writeln!(timings, "{scene}\t{}\t{ms:.4}", i + 1)?;
        }
        if !off.is_empty() {
            for i in 0..32 {
                let mut packet = script.frame(dt, (32 + count + i) as f32 * dt, [0.; 4])?;
                if i == 0 {
                    packet.extend_from_slice(&off);
                }
                target.tick(&packet)?;
            }
            save(&target, "-off")?;
        }
        println!("Metal · {scene} · {count}");
    }
    Ok(())
}
