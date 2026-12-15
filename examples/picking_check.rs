//! U03 · use the shipped JavaScriptCore scene, Metal and the same packet stream on WebGPU.
#[cfg(target_os = "macos")]
mod support;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Metal ve JavaScriptCore için macOS gerekir");
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::script::Script;
    use std::{env, fs, path::PathBuf, time::Instant};
    use support::Capture;
    let dir = PathBuf::from(env::args_os().nth(1).ok_or("Yeni çıktı dizini gerekli")?);
    fs::create_dir(&dir)?;
    let metal = dir.join("metal");
    fs::create_dir(&metal)?;
    let mut target = Capture::new(1920, 1080)?;
    let mut stream = vec![];
    let mut stats = String::from("frame\tscene\tstage\tcpu_bytes\tmodel_batches\ttriangles\n");
    let mut clicks = String::from("scene\tx\ty\tmodel_node_name\tmedian_us\tp95_us\n");
    let mut samples = Vec::new();
    let dt = 1. / 60.;
    let pick =
        |target: &Capture, x: u32, y: u32| target.engine.pick(x as f32 / 1920., y as f32 / 1080.);
    let mut frame = 0;
    let mut shared_bytes = None;
    for pair in [false, true] {
        let mut script = Script::with_scene(1)?;
        let mut packet = script.frame(dt, 0., [0.; 4])?;
        let label = if pair { "pair" } else { "single" };
        if pair {
            // Copy just the model creation command. Translate along camera
            // right and step back so both cars fit in the same courtyard.
            let mut cursor = 0;
            let mut extra = vec![];
            while cursor < packet.len() {
                let op = packet[cursor];
                let len = 16 + packet[cursor + 15] as usize;
                let c = &mut packet[cursor..cursor + len];
                if op == 5. {
                    extra = c.to_vec();
                    c[2] = -1.92;
                    c[4] = 1.90;
                    extra[1] = 5000.;
                    extra[2] = 1.92;
                    extra[4] = -1.90;
                }
                if op == 6. {
                    for axis in 2..5 {
                        c[axis] += c[axis] - c[axis + 3];
                    }
                }
                cursor += len;
            }
            assert!(!extra.is_empty());
            packet.extend(extra);
        }
        let mut saved = [0; 3];
        for stage in 0..3 {
            target.settle(&packet)?;
            let n = frame + 31;
            let data = target.read()?;
            image::save_buffer(
                metal.join(format!("{n:03}.png")),
                &data,
                1920,
                1080,
                image::ColorType::Rgba8,
            )?;
            let [bytes, draws, tris] = target.engine.pick_stats();
            assert_eq!(*shared_bytes.get_or_insert(bytes), bytes);
            let action = ["original", "paint", "restore"][stage];
            stats += &format!("{n}\t{label}\t{action}\t{bytes}\t{draws}\t{tris}\n");
            if stage == 0 {
                saved = [bytes, draws, tris];
            } else {
                assert_eq!([saved[0], saved[2]], [bytes, tris]);
                if stage == 2 {
                    assert_eq!(saved[1], draws);
                }
            }
            for i in 0..32 {
                let cmd = if i == 0 { packet.as_slice() } else { &[] };
                stream.extend((cmd.len() as u32).to_le_bytes());
                stream.extend(u32::from(i == 31).to_le_bytes());
                for v in cmd {
                    stream.extend(v.to_le_bytes());
                }
            }
            frame += 32;
            if stage == 0 {
                let points = if pair {
                    vec![
                        (342, 614, "2:44:BodyHood"),
                        (668, 592, "2:65:BodyDoorLColor1"),
                        (1160, 614, "5000:44:BodyHood"),
                    ]
                } else {
                    vec![
                        (543, 709, "2:44:BodyHood"),
                        (790, 492, "2:1:BodyWindshield"),
                        (1209, 642, "2:65:BodyDoorLColor1"),
                        (120, 100, ""),
                    ]
                };
                for (x, y, expected) in points {
                    let hit = pick(&target, x, y).unwrap_or_default();
                    println!("{label} {x} {y} {hit}");
                    let mut times = [0; 101];
                    for t in &mut times {
                        let start = Instant::now();
                        std::hint::black_box(pick(&target, x, y));
                        *t = start.elapsed().as_nanos();
                    }
                    times.sort_unstable();
                    clicks += &format!(
                        "{label}\t{x}\t{y}\t{hit}\t{:.3}\t{:.3}\n",
                        times[50] as f64 / 1e3,
                        times[95] as f64 / 1e3
                    );
                    samples.push((hit, expected));
                }
            }
            if stage == 2 {
                continue;
            }
            let (x, y) = if pair { (342, 614) } else { (543, 709) };
            let hit = pick(&target, x, y);
            packet = script.frame_with_hit(
                dt,
                frame as f32 * dt,
                [0.; 4],
                [0., x as f32 / 1920., y as f32 / 1080., 1.],
                hit.as_deref(),
            )?;
            let color: &support::Record = packet.as_slice().try_into()?;
            assert_eq!(color[..4], [13., 2., 44., f32::from(stage == 0)]);
        }
    }
    println!("{stats}{clicks}");
    for (hit, expected) in samples {
        assert_eq!(hit, expected);
    }
    fs::write(dir.join("packets.bin"), stream)?;
    fs::write(dir.join("assets.json"), r#"["assets/car/concept.glb"]"#)?;
    fs::write(dir.join("stats.tsv"), stats)?;
    fs::write(dir.join("clicks.tsv"), clicks)?;
    Ok(())
}
