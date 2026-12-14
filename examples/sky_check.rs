//! Run cargo run --release --locked --example sky_check after capturing
//! the fixed terrace at t=0, t=20 s and sunset with the default camera.
use image::RgbImage;
use std::{error::Error, ops::Range, path::PathBuf};

// Red minus blue chromaticity rejects a uniform gain. The spatial standard
// deviation of its change also rejects a uniform shift in the color balance.
fn patch(images: &[RgbImage; 3], xs: Range<u32>, ys: Range<u32>) -> (f64, f64) {
    let count = (xs.len() * ys.len()) as f64;
    let (mut sum, mut squares, mut warmth) = (0., 0., 0.);
    for y in ys {
        for x in xs.clone() {
            let [day, later, dusk] = images.each_ref().map(|image| {
                let [r, g, b] = image.get_pixel(x, y).0.map(f64::from);
                (r - b) / (r + g + b).max(1.)
            });
            let delta = later - day;
            sum += delta;
            squares += delta * delta;
            warmth += dusk - day;
        }
    }
    let variance = squares / count - (sum / count).powi(2);
    (variance.max(0.).sqrt(), warmth / count)
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "output".into()),
    );
    let read = |name| image::open(dir.join(name)).map(|image| image.into_rgb8());
    let images = [
        read("sky.png")?,
        read("sky-later.png")?,
        read("sunset.png")?,
    ];
    if images
        .iter()
        .any(|image| image.dimensions() != (1920, 1080))
    {
        return Err("Expected 1920×1080 terrace captures".into());
    }
    // Stay clear of the roof, the globe's silhouette and the horizon.
    let (sky, warmth) = patch(&images, 0..1920, 0..480);
    let (globe, reflected_warmth) = patch(&images, 450..720, 610..715);
    println!(
        "Chromaticity change · wind σ {sky:.5} · reflection σ {globe:.5} · dusk {warmth:+.5} · reflected dusk {reflected_warmth:+.5}"
    );
    if sky < 0.01 || globe < 0.01 {
        return Err("Cloud motion missing in the sky or its reflection".into());
    }
    if warmth < 0.02 || reflected_warmth < 0.02 {
        return Err("Dusk did not warm the sky and its reflection".into());
    }
    Ok(())
}
