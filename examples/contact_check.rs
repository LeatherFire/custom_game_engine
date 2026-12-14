//! Small posts should keep their contact shadows when planted slightly into
//! the floor. The lifted and buried controls must leave clear floor visible.
//! cargo run --release --locked --example contact_check [-- capture-directory]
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
    const WIDTH: u32 = 768;
    const HEIGHT: u32 = 384;
    const POSTS: [f32; 3] = [-0.28, 0., 0.28];
    const FOCAL: f32 = 1024.;
    const FRONT: f32 = 0.032;

    fn scene(bottom: f32, top: f32) -> Vec<Record> {
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[0., 0.6, 1.2, 0., 0.075, 0.]);
        camera[14] = (2. * (HEIGHT as f32 / (2. * FOCAL)).atan()).to_degrees();
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[-0.55, 0.85, 1.]);
        sun[14] = 1.;
        let mut plane = [0.; 16];
        plane[0] = 3.;
        plane[1] = 1.;
        plane[5..8].fill(24.);
        plane[9..12].fill(0.78);
        plane[13] = 0.85;
        let mut setup = vec![[0.; 16], camera, sun, plane];
        for (i, x) in POSTS.into_iter().enumerate() {
            let mut leg = [0.; 16];
            leg[0] = 1.;
            leg[1] = (i + 2) as f32;
            leg[2..8].copy_from_slice(&[
                x,
                (bottom + top) * 0.5,
                0.,
                FRONT * 2.,
                top - bottom,
                FRONT * 2.,
            ]);
            leg[9..12].copy_from_slice(&[0.36, 0.25, 0.16]);
            leg[13] = 0.65;
            setup.push(leg);
        }
        setup
    }

    fn contrast(pixels: &[u8]) -> f64 {
        // Compare the floor just in front of the contact point with a strip
        // farther towards the camera. Both are clear of the sun shadow.
        let tilt = (0.525_f32 / 1.2).atan();
        let depth = 0.6 * tilt.sin() + (1.2 - FRONT) * tilt.cos();
        let edge = (HEIGHT as f32 * 0.5
            + FOCAL * (0.6 * tilt.cos() - (1.2 - FRONT) * tilt.sin()) / depth)
            .round() as i32;
        let band = |off: i32| {
            let mut sum = 0.;
            for x in POSTS {
                let center = (WIDTH as f32 * 0.5 + FOCAL * x / depth).round() as i32;
                for y in edge + off..edge + off + 3 {
                    for i in center - 14..center + 14 {
                        let p = ((y * WIDTH as i32 + i) * 4) as usize;
                        let [r, g, b] = std::array::from_fn(|k| f64::from(pixels[p + k]));
                        sum += (r + 2. * g + b) * 0.25;
                    }
                }
            }
            sum / (POSTS.len() * 28 * 3) as f64
        };
        band(30) - band(4)
    }

    pub fn run() -> Result<()> {
        let mut capture = Capture::new(WIDTH, HEIGHT)?;
        capture.engine.set_dynamic_sky(false);
        let dir = std::env::args_os().nth(1).map(std::path::PathBuf::from);
        if let Some(d) = &dir {
            std::fs::create_dir_all(d)?;
        }
        let mut measure = |label: &str, bottom, top| -> Result<f64> {
            let packet = scene(bottom, top);
            capture.settle(packet.as_flattened())?;
            let pixels = capture.read()?;
            if let Some(d) = &dir {
                image::save_buffer(
                    d.join(format!("{label}.png")),
                    &pixels,
                    WIDTH,
                    HEIGHT,
                    image::ColorType::Rgba8,
                )?;
            }
            Ok(contrast(&pixels))
        };
        let flush = measure("flush", 0., 0.38)?;
        let planted = measure("planted", -0.012, 0.38)?;
        let lifted = measure("lifted", 0.12, 0.38)?;
        let buried = measure("buried", -0.018, -0.006)?;
        let empty = measure("empty", -1.1, -1.)?;
        println!(
            "Floor contrast /255 · flush {flush:.3} · planted {planted:.3} · lifted {lifted:.3} · buried {buried:.3} · control {empty:.3}"
        );
        // The procedural floor has its own contrast. Compare against the
        // same strip with the posts raised, not against a flat grey image.
        let signal = flush - lifted;
        if signal < 3. || (planted - flush).abs() > signal * 0.15 {
            return Err("Small contacts disappeared or changed when planted 12 mm deep".into());
        }
        if (buried - empty).abs() > 0.5 || (lifted - empty).abs() > 2. {
            return Err("A buried or suspended post left a false floor contact".into());
        }
        Ok(())
    }
}
