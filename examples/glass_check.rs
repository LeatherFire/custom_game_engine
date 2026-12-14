//! Check the fixed atelier camera on either platform. Compare channel
//! balance inside each sphere to the same region with transmission off.
//! The opacity toggle keeps geometry, the sun and the lens unchanged.
use image::RgbImage;
use std::{error::Error, path::PathBuf};

fn measure(image: &RgbImage, x: u32, y: u32, radius: u32) -> ([f64; 3], f64) {
    let mut total = [0.; 3];
    let mut edges = 0.;
    let mut count = 0.;
    for j in y - radius..=y + radius {
        for i in x - radius..=x + radius {
            if i.abs_diff(x).pow(2) + j.abs_diff(y).pow(2) > radius * radius {
                continue;
            }
            let rgb = image[(i, j)].0;
            for c in 0..3 {
                total[c] += f64::from(rgb[c]);
                edges += f64::from(rgb[c].abs_diff(image[(i + 2, j)][c]));
                edges += f64::from(rgb[c].abs_diff(image[(i, j + 2)][c]));
            }
            count += 1.;
        }
    }
    let sum = total.iter().sum::<f64>().max(1.);
    (total.map(|v| v / sum), edges / (6. * count))
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let glass =
        image::open(args.next().unwrap_or_else(|| "output/atelier.png".into()))?.into_rgb8();
    let opaque = image::open(
        args.next()
            .unwrap_or_else(|| "output/opaque/atelier.png".into()),
    )?
    .into_rgb8();
    if glass.dimensions() != (1920, 1080) || opaque.dimensions() != glass.dimensions() {
        return Err("Expected two 1920×1080 atelier captures".into());
    }
    for (name, x, y, r, c) in [
        ("Amber", 399, 577, 130, 2),
        ("Beryl", 946, 417, 202, 0),
        ("Garnet", 1440, 681, 105, 1),
    ] {
        let (a, detail) = measure(&glass, x, y, r);
        let (b, flat) = measure(&opaque, x, y, r);
        // Absorption reduces blue in amber, red in beryl and green in garnet.
        let change = b[c] - a[c];
        println!(
            "{name} · RGB share {a:.3?} · absorbed channel share drop {change:.3} · two-pixel contrast {flat:.3} → {detail:.3}"
        );
        if change < 0.055 || detail < flat + 0.65 {
            return Err(format!("Lost tint or visible background in {name}").into());
        }
    }
    Ok(())
}
