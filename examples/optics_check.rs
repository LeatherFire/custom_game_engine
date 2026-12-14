//! Test the fixed 1080p hall and forest captures from the gallery.
//! Run with cargo run --release --locked --example optics_check.
use image::RgbImage;
use std::{error::Error, ops::Range, path::PathBuf};

fn brightness(img: &RgbImage, x: u32, y: u32) -> f64 {
    let [r, g, b] = img.get_pixel(x, y).0.map(f64::from);
    (r + 2. * g + b) * 0.25
}

// Follow the diagonal shaft across a flat section of the rear wall. Compare
// against the regions above and below to reject a uniform haze or gradient.
fn contrast(img: &RgbImage) -> f64 {
    let mut total = 0.;
    for x in 1420..1580 {
        let y = 477 + (x - 1420) * 11 / 20;
        for j in y - 8..y + 8 {
            total += brightness(img, x, j)
                - 0.5 * (brightness(img, x, j - 63) + brightness(img, x, j + 63));
        }
    }
    total / (160. * 16.)
}

// Ratio of accumulated first differences. Test both axes so the result
// doesn't depend on the orientation of the branches or metal slats.
fn detail(img: &RgbImage, xs: Range<u32>, ys: Range<u32>) -> f64 {
    let mut total = 0.;
    for y in ys {
        for x in xs.clone() {
            let l = brightness(img, x, y);
            total += (l - brightness(img, x + 1, y)).abs() + (l - brightness(img, x, y + 1)).abs();
        }
    }
    total
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "output".into()),
    );
    let read = |name: &str| -> Result<RgbImage, Box<dyn Error>> {
        let img = image::open(root.join(name))?.into_rgb8();
        if img.dimensions() != (1920, 1080) {
            return Err("Expected fixed 1920x1080 captures".into());
        }
        Ok(img)
    };
    let hall = read("hall.png")?;
    let before = contrast(&read("simple/hall.png")?);
    let after = contrast(&hall);
    let hero = detail(&read("dof/hall.png")?, 990..1250, 260..635)
        / detail(&hall, 990..1250, 260..635).max(1.);
    let woods = read("nature.png")?;
    let lens = read("dof/nature.png")?;
    let ratio = |xs: Range<u32>, ys: Range<u32>| {
        detail(&lens, xs.clone(), ys.clone()) / detail(&woods, xs, ys).max(1.)
    };
    let near = ratio(60..780, 890..1050);
    let far = ratio(615..1100, 40..328);
    println!("Hall shaft contrast /255 · simple {before:.3} · volume {after:.3}");
    println!(
        "Edge detail with lens / original · front ferns {near:.3} · sculpture {hero:.3} · rear pines {far:.3}"
    );
    if after < before + 3. || after < 5. {
        return Err("Missing shaft against the rear wall".into());
    }
    if !(0.86..=1.1).contains(&hero) || near > 0.75 || far > 0.75 || near < 0.02 || far < 0.02 {
        return Err("Focus must preserve the sculpture and soften both forest layers".into());
    }
    Ok(())
}
