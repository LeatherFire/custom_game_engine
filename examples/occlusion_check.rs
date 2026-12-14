//! Compare visible pixels with and without occlusion, including the exact
//! frames where two walls move away and return.
//! cargo run --release --locked --example occlusion_check
//! Add -- --bench for 1080p timings or -- --clip for raw RGBA 1280×720 at 30 Hz.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    match std::env::args().nth(1).as_deref() {
        None => courtyard::check(),
        Some("--bench") => courtyard::benchmark(),
        Some("--clip") => courtyard::clip(),
        _ => Err("Expected no arguments, --bench or --clip".into()),
    }
}

#[cfg(target_os = "macos")]
mod courtyard {
    use super::support::{Capture, Record, Result};
    use std::{io::Write, time::Instant};

    // Keep the focus fixed during the sideways move, so the shadow maps
    // cover the same part of the grove as the camera rounds the corner.
    fn camera(tick: usize, duration: usize) -> Record {
        let t = std::f32::consts::TAU * tick as f32 / duration as f32;
        let mut pose = [0.; 16];
        pose[0] = 6.;
        pose[2..8].copy_from_slice(&[5.5 * (1. - t.cos()), 4., 8., 0., 4., -52.]);
        pose[14] = 43.;
        pose
    }

    fn walls(create: bool, open: bool) -> [Record; 2] {
        [(-1., 2.), (1., 3.)].map(|(side, id)| {
            let mut wall = [0.; 16];
            wall[0] = if create { 1. } else { 7. };
            wall[1] = id;
            let x = side * if open { 40. } else { 4.1 };
            wall[2..8].copy_from_slice(&[x, 3.5, -3., 5.8, 7., 0.8]);
            wall[9..12].copy_from_slice(&[0.67, 0.58, 0.46]);
            wall[13] = 0.84;
            wall
        })
    }

    fn start(scale: u32, enabled: bool) -> Result<Capture> {
        let mut ground = [0.; 16];
        ground[0] = 3.;
        ground[1] = 1.;
        ground[5..8].fill(240.);
        ground[9..12].copy_from_slice(&[0.33, 0.37, 0.21]);
        ground[13] = 0.9;
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[-0.86, 0.46, 0.53]);
        sun[14] = 1.;
        let mut scene = [[0.; 16], camera(0, 1), ground, sun]
            .as_flattened()
            .to_vec();
        scene.extend(walls(true, false).as_flattened());

        let path = "assets/nature/pine.glb";
        let mut tree = [0.; 16];
        tree[0] = 5.;
        tree[1] = 3.;
        tree[9..14].fill(1.);
        tree[15] = path.len() as f32;
        let mut seed = 373u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as f32 / u32::MAX as f32
        };
        // At 360p the nearest row uses geometric LOD, the next includes
        // transitions and the smaller trees farther back use impostors.
        let (rows, columns) = if scale == 3 { (6, 30) } else { (4, 24) };
        for row in 0..rows {
            let t = row as f32 / (rows - 1) as f32;
            for column in 0..columns {
                tree[1] += 1.;
                tree[2] = 54. * (column as f32 / (columns - 1) as f32 - 0.5) + random() - 0.5;
                tree[4] = -44. - 27. * t - random();
                tree[5..8].fill(0.50 - 0.31 * t + 0.1 * random());
                tree[8] = std::f32::consts::TAU * random();
                scene.extend(tree);
                scene.extend(path.bytes().map(f32::from));
            }
        }
        let mut capture = Capture::new(640 * scale, 360 * scale)?;
        capture.engine.set_occlusion(enabled);
        capture.engine.set_wind(true);
        capture.engine.set_sky_time(0.);
        capture.settle(&scene)?;
        Ok(capture)
    }

    // Six seconds on the actual hillside, then six beside the two
    // walls. Pair each output frame with its own counters on stderr.
    pub fn clip() -> Result<()> {
        let mut raw = std::io::stdout().lock();
        let mut record = |capture: &Capture| -> Result<()> {
            let [tested, hidden] = capture.engine.occlusion_counts();
            eprintln!("objects {tested} {hidden}");
            raw.write_all(&capture.read()?)?;
            Ok(())
        };
        {
            let mut capture = Capture::new(1280, 720)?;
            let packet =
                luma_engine::script::Script::with_scene(12)?.frame(1. / 60., 0., [0.; 4])?;
            capture.settle(&packet)?;
            for tick in 1..=360 {
                let t = tick as f32 / 360.;
                let u = t * t * (3. - 2. * t);
                let mut pose = [0.; 16];
                pose[0] = 6.;
                pose[2..8].copy_from_slice(&[
                    1. + 7. * u,
                    3.4 + 10. * u,
                    10. - 16. * u,
                    0.,
                    4.15 + 4. * u,
                    -16. - 25. * u,
                ]);
                pose[14] = 45.;
                capture.tick(&pose)?;
                if tick % 2 == 0 {
                    record(&capture)?;
                }
            }
        }
        let mut capture = start(2, true)?;
        for tick in 1..=360 {
            capture.tick(&camera(tick, 360))?;
            if tick % 2 == 0 {
                record(&capture)?;
            }
        }
        Ok(())
    }

    pub fn benchmark() -> Result<()> {
        const FRAMES: usize = 60;
        for enabled in [false, true, true, false] {
            let mut capture = start(3, enabled)?;
            capture.engine.device.poll(wgpu::PollType::Wait)?;
            let mut ms = [0.; FRAMES];
            let mut hidden = 0;
            let mut triangles = 0;
            for sample in &mut ms {
                let begin = Instant::now();
                capture.tick(&[])?;
                capture.engine.device.poll(wgpu::PollType::Wait)?;
                *sample = begin.elapsed().as_secs_f64() * 1000.;
                hidden += capture.engine.occlusion_counts()[1];
                triangles += capture.engine.vegetation_triangles()[0].0;
            }
            ms.sort_unstable_by(f64::total_cmp);
            let mean = ms.iter().sum::<f64>() / FRAMES as f64;
            let p95 = ms[FRAMES * 95 / 100 - 1];
            println!(
                "Courtyard 1920×1080 · occlusion {enabled} · {FRAMES} serialized frames · mean {mean:.3} ms · p95 {p95:.3} ms · total hidden {hidden} · total camera plant triangles {triangles}"
            );
            if enabled && hidden == 0 {
                return Err("Benchmark did not hide any trees".into());
            }
        }
        Ok(())
    }

    const SWEEP: usize = 40;
    const OPEN: usize = SWEEP + 1;
    const CLOSE: usize = OPEN + 4;
    const FRAMES: usize = CLOSE + 3;

    fn step(capture: &mut Capture, tick: usize) -> Result<Vec<u8>> {
        match tick {
            1..=SWEEP => capture.tick(&camera(tick, SWEEP))?,
            OPEN | CLOSE => capture.tick(walls(false, tick == OPEN).as_flattened())?,
            _ => capture.tick(&[])?,
        }
        capture.read()
    }

    pub fn check() -> Result<()> {
        let mut reference = Vec::with_capacity(FRAMES);
        {
            let mut capture = start(1, false)?;
            let [far, fading] = capture.engine.impostor_counts();
            if far == 0 || fading == 0 {
                return Err(
                    "Expected both distant and transitioning trees in the reference".into(),
                );
            }
            for tick in 1..=FRAMES {
                let image = step(&mut capture, tick)?;
                reference.push((image, capture.engine.vegetation_triangles()));
            }
        }
        let mut capture = start(1, true)?;
        let mut max_delta = 0;
        let mut changed = 0;
        let mut covered = 0;
        let mut corner = 0;
        let mut reduced = 0;
        for (i, (expected, baseline)) in reference.into_iter().enumerate() {
            let tick = i + 1;
            let actual = step(&mut capture, tick)?;
            let [tested, hidden] = capture.engine.occlusion_counts();
            let [eye, sun] = capture.engine.vegetation_triangles();
            // Compare all final colour channels, allowing sparse one-code
            // differences. The Metal depth test checks exact f32 bits.
            let mut frame_changes = 0;
            for (a, b) in actual.iter().zip(&expected) {
                let delta = a.abs_diff(*b);
                max_delta = max_delta.max(delta);
                frame_changes += usize::from(delta != 0);
            }
            changed += frame_changes;
            if max_delta > 1 || frame_changes > 640 * 360 / 1000 {
                return Err(format!(
                    "Frame {tick} changed {frame_changes} channels, max {max_delta}"
                )
                .into());
            }
            if sun != baseline[1] || eye.0 > baseline[0].0 || hidden > tested {
                return Err(format!("Inconsistent draw counts on frame {tick}").into());
            }
            if [1, SWEEP / 2, SWEEP, OPEN, CLOSE].contains(&tick) {
                println!(
                    "Frame {tick} · hidden {hidden}/{tested} · camera plant triangles {} → {} · sun {}",
                    baseline[0].0, eye.0, sun.0
                );
            }
            if tick == SWEEP / 2 {
                corner = hidden;
            }
            if tick == SWEEP {
                covered = hidden;
                reduced = eye.0;
                if covered < 20 || reduced >= baseline[0].0 || corner >= covered {
                    return Err("Expected the corner to expose previously hidden trees".into());
                }
            }
            if (OPEN..CLOSE).contains(&tick)
                && (hidden != 0 || eye != baseline[0] || eye.0 <= reduced)
            {
                return Err(format!("Stale occlusion after opening on frame {tick}").into());
            }
            if tick >= CLOSE && hidden < covered / 2 {
                return Err(format!("Expected culling when walls returned on frame {tick}").into());
            }
        }
        println!(
            "Courtyard 640×360 · {FRAMES} frames · {changed} changed channels · max {max_delta}/255 · identical sun counts"
        );
        Ok(())
    }
}
