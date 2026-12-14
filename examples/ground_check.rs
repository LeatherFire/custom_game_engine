//! Pan sideways across procedural stone. Every fifth frame matches exact
//! screen pixels at two depths. No resampling or blending of the readback.
//! cargo run --release --locked --example ground_check [-- frame.png]
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    check::run()
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
mod check {
    use super::support::{Capture, Record, Result};
    const WIDTH: u32 = 512;
    const HEIGHT: u32 = 320;
    const FOCAL: f32 = 404.;
    const LAG: usize = 5;
    const FRAMES: usize = 64;
    const SAMPLES: usize = 400;

    fn camera(i: usize) -> Record {
        // A level camera at 1 m height yields y-160 pixels/metre horizontally.
        // Row centres 210.5 and 311.5 are 8 m and 8/3 m from the camera plane.
        let x = i as f32 * 0.4 / 50.5;
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[x, 1., 0., x, 1., -4.]);
        camera[14] = (2. * (HEIGHT as f32 / (2. * FOCAL)).atan()).to_degrees();
        camera
    }

    fn scene() -> [Record; 3] {
        let mut floor = [0.; 16];
        floor[0] = 3.;
        floor[1] = 1.;
        floor[5..8].fill(200.);
        floor[9..12].copy_from_slice(&[0.72, 0.68, 0.64]);
        floor[13] = 0.84;
        [[0.; 16], floor, camera(0)]
    }

    pub fn run() -> Result<()> {
        let mut capture = Capture::new(WIDTH, HEIGHT)?;
        capture.engine.set_dynamic_sky(false);
        capture.engine.set_probe_gi(false);
        capture.settle(scene().as_flattened())?;
        let mut history = [[[0.; WIDTH as usize]; 2]; LAG];
        let mut error = [0.; 2];
        let mut contrast = [0.; 2];
        let mut means = [0.; 2];
        for i in 1..=FRAMES + LAG {
            capture.tick(&camera(i))?;
            let pixels = capture.read()?;
            if i == 32
                && let Some(path) = std::env::args_os().nth(1)
            {
                image::save_buffer(path, &pixels, WIDTH, HEIGHT, image::ColorType::Rgba8)?;
            }
            for (k, (row, shift)) in [(210, 2), (311, 6)].into_iter().enumerate() {
                let line = std::array::from_fn::<_, { WIDTH as usize }, _>(|x| {
                    let p = (row * WIDTH as usize + x) * 4;
                    let [r, g, b] = std::array::from_fn(|k| f64::from(pixels[p + k]));
                    (r + 2. * g + b) * 0.25
                });
                let prev = &mut history[i % LAG][k];
                if i > LAG {
                    let range = 48..48 + SAMPLES;
                    let avg = line[range.clone()].iter().sum::<f64>() / SAMPLES as f64;
                    means[k] += avg;
                    for x in range {
                        error[k] += (line[x] - prev[x + shift]).powi(2);
                        contrast[k] += (line[x] - avg).powi(2);
                    }
                }
                *prev = line;
            }
        }
        let rms = |v: f64| (v / (FRAMES * SAMPLES) as f64).sqrt();
        for (k, depth) in ["8", "2.67"].iter().enumerate() {
            println!(
                "Ground {depth} m /255 · registered RMS change {:.3} · spatial contrast {:.3} · mean {:.3}",
                rms(error[k]),
                rms(contrast[k]),
                means[k] / FRAMES as f64
            );
        }
        if rms(error[0]) > 0.7
            || rms(error[1]) > 0.95
            || rms(contrast[0]) < 2.3
            || rms(contrast[1]) < 5.0
        {
            return Err("Excess stone shimmer or missing surface detail".into());
        }
        Ok(())
    }
}
