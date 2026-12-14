//! Residual colour from an offscreen reflector behind a 2 cm opaque divider.
//! Run with cargo run --release --locked --example wall_check [-- screenshot-directory]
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
    const SIZE: u32 = 256;
    const PATCH: u32 = 64;
    const POSITIONS: [f32; 5] = [0.18, 0.23, 0.31, 0.47, 0.70];

    fn panel(id: f32, pos: [f32; 3], size: [f32; 3], color: [f32; 3]) -> Record {
        let mut record = [0.; 16];
        record[0] = 1.;
        record[1] = id;
        record[2..5].copy_from_slice(&pos);
        record[5..8].copy_from_slice(&size);
        record[9..12].copy_from_slice(&color);
        record[13] = 0.95;
        record
    }

    // The camera sees only the shaded face of a neutral receiver at x=0.
    // The camera sits inside the narrow gap. The divider stays behind it,
    // out of view, and low enough for sunlight to reach the reflector at x=-3.
    // The first probe in front of the receiver is 40 cm away.
    fn scene(color: [f32; 3]) -> [Record; 6] {
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[1., 2.4, 0.3]);
        sun[14] = 1.;
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[-0.14, 1.1, 0., 0., 1.1, 0.]);
        camera[14] = 86.;
        [
            [0.; 16],
            sun,
            camera,
            panel(1., [0.2, 1.5, 0.], [0.4, 3., 5.], [0.77; 3]),
            panel(2., [-3.2, 1.5, 0.], [0.4, 3., 4.], color),
            panel(3., [-1., 1.65, 12.], [0.02, 3.30, 5.50], [0.48; 3]),
        ]
    }

    // Measure both the central patch and the entire receiver after settling. Normalizing the color
    // reduces sensitivity to automatic exposure.
    fn redness(
        capture: &mut Capture,
        packet: &[f32],
        save: Option<std::path::PathBuf>,
    ) -> Result<[f64; 2]> {
        // Compare both reflectors at the same wind phase.
        capture.engine.set_sky_time(0.);
        capture.settle(packet)?;
        let bytes = capture.read()?;
        if let Some(path) = save {
            image::save_buffer(path, &bytes, SIZE, SIZE, image::ColorType::Rgba8)?;
        }
        let region = |side| -> Result<f64> {
            let mut rgb = [0.; 3];
            let pad = (SIZE - side) / 2;
            for y in pad..pad + side {
                for x in pad..pad + side {
                    let i = ((y * SIZE + x) * 4) as usize;
                    for c in 0..3 {
                        rgb[c] += f64::from(bytes[i + c]);
                    }
                }
            }
            let [r, g, b] = rgb;
            if r + g + b < f64::from(side * side) {
                return Err("Receiver was black".into());
            }
            Ok((r - (g + b) * 0.5) / (r + g + b))
        };
        let signals = [region(PATCH)?, region(SIZE)?];
        Ok(signals)
    }

    pub fn run() -> Result<()> {
        let mut capture = Capture::new(SIZE, SIZE)?;
        let dir = std::env::args_os().nth(1).map(std::path::PathBuf::from);
        if let Some(path) = &dir {
            std::fs::create_dir_all(path)?;
        }
        let mut measure = |distance: Option<f32>| -> Result<[f64; 2]> {
            let mut render = |color, name: &str| -> Result<[f64; 2]> {
                let mut packet = scene(color);
                if let Some(x) = distance {
                    packet[5][2] = -x;
                    packet[5][4] = 0.;
                }
                let cm = distance.map_or(0., |d| d * 100.);
                let path = dir.as_ref().map(|p| p.join(format!("{name}-{cm:.0}.png")));
                redness(&mut capture, packet.as_flattened(), path)
            };
            let red = render([0.95, 0.055, 0.055], "red")?;
            let gray = render([0.476; 3], "gray")?;
            Ok([red[0] - gray[0], red[1] - gray[1]])
        };
        let open = measure(None)?;
        println!(
            "Metal · 2 cm opaque divider · 32 frames · open red minus neutral {:.5} centre / {:.5} whole",
            open[0], open[1]
        );
        if open[0].min(open[1]) < 0.08 {
            return Err("Weak offscreen colour transfer with divider removed".into());
        }
        let mut worst = 0.0_f64;
        for x in POSITIONS {
            let delta = measure(Some(x))?;
            let center = delta[0].abs() / open[0];
            let whole = delta[1].abs() / open[1];
            println!(
                "Receiver to divider centre {:.0} cm · residual centre {:.2}% · whole {:.2}%",
                100. * x,
                100. * center,
                100. * whole
            );
            worst = worst.max(center).max(whole);
        }
        if worst > 0.10 {
            return Err("Too much indirect colour through the divider".into());
        }
        Ok(())
    }
}
