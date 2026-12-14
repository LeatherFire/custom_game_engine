//! Compare the last mesh LOD with tree impostors from the same moving camera.
//! cargo run --release --locked --example impostor_check
//! Add -- --frames <directory> for paired stills, -- --clip for raw RGBA 1280×720 at 30 Hz, or -- --bench for 1080p.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    grove::run()
}

#[cfg(target_os = "macos")]
mod grove {
    use super::support::{Capture, Record, Result};
    use std::{io::Write, time::Instant};

    // Scale the route with resolution to visit similar projected tree sizes.
    // The lateral drift tests changing view directions as well as distance.
    fn camera(scale: u32, tick: usize, duration: usize) -> Record {
        let (s, c) = (std::f32::consts::TAU * tick as f32 / duration as f32).sin_cos();
        let mut pose = [0.; 16];
        pose[0] = 6.;
        pose[2] = 3.8 * s * scale as f32;
        pose[3] = 2.3;
        pose[4] = (35. + 21. * c) * scale as f32;
        pose[6] = 2.3;
        pose[14] = 42.;
        pose
    }

    fn start(scale: u32, enabled: bool) -> Result<Capture> {
        let mut ground = [0.; 16];
        ground[0] = 3.;
        ground[1] = 1.;
        ground[5..8].fill(800.);
        ground[9..12].copy_from_slice(&[0.32, 0.34, 0.22]);
        ground[13] = 0.88;
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[-1., 0.55, 0.42]);
        sun[14] = 1.;
        let mut scene = [[0.; 16], ground, sun, camera(scale, 0, 1)]
            .as_flattened()
            .to_vec();
        let mut seed = 514u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as f32 / u32::MAX as f32
        };
        let path = "assets/nature/pine.glb";
        let mut tree = [0.; 16];
        tree[0] = 5.;
        tree[1] = 1.;
        tree[9..14].fill(1.);
        tree[15] = path.len() as f32;
        // Extend the line of trees sideways for the wider shots. Every tree
        // remains an ordinary single-model instance, with its own wind phase.
        let half = 12 * scale as i32;
        for row in -1..=1 {
            for column in -half..=half {
                tree[1] += 1.;
                tree[2] = 2.4 * column as f32 + 0.8 * row as f32 + random() - 0.5;
                tree[4] = 2.3 * row as f32 + random() - 0.5;
                tree[5..8].fill(0.235 + 0.085 * random());
                tree[8] = std::f32::consts::TAU * random();
                scene.extend(tree);
                scene.extend(path.bytes().map(f32::from));
            }
        }
        let mut capture = Capture::new(640 * scale, 360 * scale)?;
        capture.engine.set_tree_impostors(enabled);
        capture.engine.set_wind(true);
        capture.engine.set_sky_time(0.);
        capture.settle(&scene)?;
        Ok(capture)
    }

    fn clip() -> Result<()> {
        let mut raw = std::io::stdout().lock();
        // Five seconds along the ridge, then the isolated crossing test.
        // Two normal simulation ticks per video frame in both shots.
        {
            let mut capture = Capture::new(1280, 720)?;
            let scene =
                luma_engine::script::Script::with_scene(12)?.frame(1. / 60., 0., [0.; 4])?;
            capture.settle(&scene)?;
            for tick in 1..=300 {
                let t = tick as f32 / 300.;
                let u = t * t * (3. - 2. * t);
                let mut pose: Record = [0.; 16];
                pose[0] = 6.;
                pose[2..8].copy_from_slice(&[
                    1. - 2.2 * u,
                    3.4 + 2.8 * u,
                    10. - 11. * u,
                    0.,
                    4.15,
                    -16.,
                ]);
                pose[14] = 45. - 9. * u;
                capture.tick(&pose)?;
                if tick % 2 == 0 {
                    raw.write_all(&capture.read()?)?;
                }
            }
        }
        let mut capture = start(2, true)?;
        for tick in 1..=360 {
            capture.tick(&camera(2, tick, 360))?;
            if tick % 2 == 0 {
                raw.write_all(&capture.read()?)?;
            }
        }
        Ok(())
    }

    fn benchmark() -> Result<()> {
        const FRAMES: usize = 60;
        for enabled in [false, true, true, false] {
            let mut capture = start(3, enabled)?;
            capture.engine.device.poll(wgpu::PollType::Wait)?;
            let mut ms = [0.; FRAMES];
            for sample in &mut ms {
                let begin = Instant::now();
                capture.tick(&[])?;
                capture.engine.device.poll(wgpu::PollType::Wait)?;
                *sample = begin.elapsed().as_secs_f64() * 1000.;
            }
            ms.sort_unstable_by(f64::total_cmp);
            let mean = ms.iter().sum::<f64>() / FRAMES as f64;
            let p95 = ms[FRAMES * 95 / 100 - 1];
            let (drawn, full) = capture.engine.vegetation_triangles()[0];
            let [far, fading] = capture.engine.impostor_counts();
            println!(
                "Grove 1920×1080 · impostors {enabled} · {FRAMES} serialized frames · mean {mean:.3} ms · p95 {p95:.3} ms · trees {far} replaced, {fading} transitioning · camera triangles {drawn}/{full}"
            );
            if enabled && far == 0 {
                return Err("Benchmark did not reach the impostor distance".into());
            }
        }
        Ok(())
    }

    // Measure a central band through the crowns instead of averaging over
    // large areas of empty sky and ground. Keep just this band in memory.
    const WIDTH: usize = 320;
    const HEIGHT: usize = 120;
    const FRAMES: usize = 120;

    fn band(
        capture: &mut Capture,
        tick: usize,
        folder: Option<&std::path::Path>,
    ) -> Result<Vec<u8>> {
        capture.tick(&camera(1, tick, FRAMES))?;
        let image = capture.read()?;
        if let Some(folder) = folder
            && [1, 22, 30, 36, 42, 60, 90, 120].contains(&tick)
        {
            let mode = if capture.engine.tree_impostors() {
                "impostor"
            } else {
                "mesh"
            };
            image::save_buffer(
                folder.join(format!("{mode}-{tick:03}.png")),
                &image,
                640,
                360,
                image::ColorType::Rgba8,
            )?;
        }
        let mut rgb = Vec::with_capacity(WIDTH * HEIGHT * 3);
        for row in image
            .chunks_exact(640 * 4)
            .skip((360 - HEIGHT) / 2)
            .take(HEIGHT)
        {
            for p in row.chunks_exact(4).skip((640 - WIDTH) / 2).take(WIDTH) {
                rgb.extend_from_slice(&p[..3]);
            }
        }
        Ok(rgb)
    }

    fn contrast(rgb: &[u8]) -> f64 {
        // Two-pixel horizontal RMS luma contrast. Compare to the mesh
        // reference at the same pose so a washed-out silhouette cannot pass.
        let y = |p: &[u8]| (f64::from(p[0]) + 2. * f64::from(p[1]) + f64::from(p[2])) * 0.25;
        let mut energy = 0.;
        for row in rgb.chunks_exact(WIDTH * 3) {
            for (a, b) in row.chunks_exact(3).zip(row[6..].chunks_exact(3)) {
                energy += (y(a) - y(b)).powi(2);
            }
        }
        (energy / ((WIDTH - 2) * HEIGHT) as f64).sqrt()
    }

    fn check(folder: Option<&std::path::Path>) -> Result<()> {
        let mut reference = Vec::with_capacity(FRAMES);
        {
            let mut capture = start(1, false)?;
            for tick in 1..=FRAMES {
                reference.push(band(&mut capture, tick, folder)?);
            }
        }
        let mut capture = start(1, true)?;
        let mut last = vec![0i16; WIDTH * HEIGHT * 3];
        let mut errors = 0.;
        let mut worst = 0.0_f64;
        let mut jump = 0.0_f64;
        let mut mesh_contrast = 0.;
        let mut tree_contrast = 0.;
        let mut transition_frames = 0;
        let mut near_frames = 0;
        let mut far_frames = 0;
        for (i, mesh) in reference.into_iter().enumerate() {
            let trees = band(&mut capture, i + 1, folder)?;
            let [far, fading] = capture.engine.impostor_counts();
            if i == 0 {
                let (drawn, full) = capture.engine.vegetation_triangles()[0];
                if far != 75 || fading != 0 || drawn * 100 >= full {
                    return Err(
                        "Expected all 75 distant trees and over 99% camera triangle savings".into(),
                    );
                }
            }
            if fading > 0 {
                transition_frames += 1;
            } else if far > 0 {
                far_frames += 1;
                mesh_contrast += contrast(&mesh);
                tree_contrast += contrast(&trees);
            } else {
                near_frames += 1;
            }
            if [1, FRAMES / 4, FRAMES / 2, 3 * FRAMES / 4, FRAMES].contains(&(i + 1)) {
                let (drawn, full) = capture.engine.vegetation_triangles()[0];
                println!(
                    "Frame {} · {far} replaced · {fading} transitioning · camera triangles {drawn}/{full}",
                    i + 1
                );
            }
            let (mut error, mut delta) = (0u64, 0u64);
            for ((a, b), previous) in trees.iter().zip(mesh).zip(&mut last) {
                let diff = i16::from(*a) - i16::from(b);
                error += u64::from(diff.unsigned_abs());
                // Subtract the reference's own change between frames.
                delta += u64::from(diff.abs_diff(*previous));
                *previous = diff;
            }
            let mean = error as f64 / trees.len() as f64;
            errors += mean;
            worst = worst.max(mean);
            if i > 0 {
                jump = jump.max(delta as f64 / trees.len() as f64);
            }
        }
        let mean = errors / FRAMES as f64;
        println!(
            "Grove 640×360 · {WIDTH}×{HEIGHT} crop · {FRAMES} frames · near {near_frames} · transitioning {transition_frames} · far {far_frames}"
        );
        println!(
            "RGB MAE {mean:.3} /255 · worst frame {worst:.3} · worst frame delta MAE {jump:.3}"
        );
        if near_frames == 0 || transition_frames == 0 || far_frames == 0 {
            return Err("Expected the route to visit mesh, transition and impostor ranges".into());
        }
        let ratio = tree_contrast / mesh_contrast;
        println!(
            "Distant RMS contrast · mesh {:.3} · impostors {:.3} · ratio {ratio:.3}",
            mesh_contrast / far_frames as f64,
            tree_contrast / far_frames as f64
        );
        if !(0.85..=1.15).contains(&ratio) || mean > 2.5 || worst > 5. || jump > 7. {
            return Err("Distant tree appearance or temporal stability regressed".into());
        }
        Ok(())
    }

    pub fn run() -> Result<()> {
        let mut args = std::env::args_os().skip(1);
        match (args.next(), args.next()) {
            (None, None) => check(None),
            (Some(opt), Some(dir)) if opt == "--frames" && args.next().is_none() => {
                std::fs::create_dir_all(&dir)?;
                check(Some(std::path::Path::new(&dir)))
            }
            (Some(arg), None) if arg == "--clip" => clip(),
            (Some(arg), None) if arg == "--bench" => benchmark(),
            _ => Err("Expected no arguments, --frames <directory>, --clip or --bench".into()),
        }
    }
}
