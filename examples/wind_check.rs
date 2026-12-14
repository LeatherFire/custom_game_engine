//! Fixed camera and sun. Only the wind changes between the two runs.
//! cargo run --release --locked --example wind_check [-- capture-directory]
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use support::{Capture, Record};

    const W: u32 = 512;
    const H: u32 = 288;
    fn scene(name: &str, scale: f32, elevation: f32) -> Vec<f32> {
        let mut camera: Record = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[0., 1.2, 2.4, 0., 0.1, 0.]);
        camera[14] = 24.;
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[-1., elevation, 0.]);
        sun[14] = 1.;
        // A matte box avoids procedural stone and the floor contact filter.
        let mut floor = [0.; 16];
        floor[0] = 1.;
        floor[1] = 1.;
        floor[3] = -0.02;
        floor[5..8].copy_from_slice(&[12., 0.04, 12.]);
        floor[9..12].fill(0.72);
        floor[13] = 1.;
        let path = format!("assets/nature/{name}.glb");
        let mut model = [0.; 16];
        model[0] = 5.;
        model[1] = 2.;
        model[2] = -0.32;
        model[5..8].fill(scale);
        model[9..14].fill(1.);
        model[15] = path.len() as f32;
        let mut packet = [[0.; 16], camera, sun, floor, model]
            .as_flattened()
            .to_vec();
        packet.extend(path.bytes().map(f32::from));
        packet
    }

    // Plant tips above the shadow, cast shadow beyond the rightmost
    // leaf, then unoccupied ground. Remove uniform changes in exposure.
    fn motion(a: &[u8], b: &[u8]) -> [f64; 3] {
        [
            [90, 254, 14, 116],
            [320, 446, 116, 210],
            [320, 446, 226, 272],
        ]
        .map(|[left, right, top, bottom]| {
            let mut sum = 0.;
            let mut squared = 0.;
            for y in top..bottom {
                for x in left..right {
                    let i = 4 * (y * W as usize + x);
                    let luma = |p: &[u8]| {
                        (f64::from(p[i]) + 2. * f64::from(p[i + 1]) + f64::from(p[i + 2])) * 0.25
                    };
                    let delta = luma(b) - luma(a);
                    sum += delta;
                    squared += delta * delta;
                }
            }
            let n = ((right - left) * (bottom - top)) as f64;
            (squared / n - (sum / n).powi(2)).max(0.).sqrt()
        })
    }

    let folder = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    if let Some(dir) = &folder {
        std::fs::create_dir_all(dir)?;
    }
    let mut capture = Capture::new(W, H)?;
    capture.engine.set_dynamic_sky(false);
    capture.engine.set_probe_gi(false);
    capture.engine.set_local_reflections(false);
    for (name, scale, elevation) in [
        ("fern", 1., 0.42),
        ("grass", 1.6, 0.42),
        ("pine", 0.034, 0.6),
    ] {
        let packet = scene(name, scale, elevation);
        let mut measure = |wind: bool| -> support::Result<[f64; 3]> {
            capture.engine.set_sky_time(0.);
            capture.engine.set_wind(wind);
            capture.settle(&packet)?;
            let first = capture.read()?;
            let mut total = [0.; 3];
            for phase in 1..=2 {
                // Match jitter and shadow phases, leaving all scene caches live.
                for _ in 0..32 {
                    capture.tick(&[])?;
                }
                let next = capture.read()?;
                for (sum, value) in total.iter_mut().zip(motion(&first, &next)) {
                    *sum += 0.5 * value;
                }
                if wind
                    && phase == 1
                    && let Some(dir) = &folder
                {
                    for (index, pixels) in [(32, &first), (64, &next)] {
                        let path = dir.join(format!("{name}-{index}.png"));
                        image::save_buffer(path, pixels, W, H, image::ColorType::Rgba8)?;
                    }
                }
            }
            Ok(total)
        };
        let still = measure(false)?;
        let active = measure(true)?;
        println!("{name} · tips, shadow, clear floor /255 · still {still:.3?} · wind {active:.3?}");
        if active[0] < 1.5 * still[0] + 1. || active[1] < 1.5 * still[1] + 0.5 {
            return Err(format!("{name} or its cast shadow failed to move").into());
        }
        if active[2] > still[2] + 1. {
            return Err(format!("{name} disturbed the clear floor control").into());
        }
    }
    Ok(())
}
