//! Compare captures after the display transform, ignoring alpha.
//! This measures platform parity, not aesthetic quality or GPU throughput.
use std::{error::Error, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    for (native, browser) in [
        ("metal.png", "playwright/web.png"),
        ("lantern.png", "playwright/web-model.png"),
        ("chrome.png", "playwright/chrome.png"),
        ("sky.png", "playwright/sky.png"),
        ("sunset.png", "playwright/sunset.png"),
        ("car.png", "playwright/car.png"),
        ("architecture.png", "playwright/architecture.png"),
        ("studio.png", "playwright/studio.png"),
        ("studio-blue.png", "playwright/studio-blue.png"),
        ("nature.png", "playwright/nature.png"),
        ("hall.png", "playwright/hall.png"),
        ("atelier.png", "playwright/atelier.png"),
        ("atelier-detail.png", "playwright/atelier-detail.png"),
    ] {
        let read = |path| image::open(Path::new("output").join(path)).map(|i| i.into_rgb8());
        let a = read(native)?;
        let b = read(browser)?;
        if a.dimensions() != b.dimensions() {
            return Err(format!("Different resolutions for {native} and {browser}").into());
        }
        let mut sum = 0u64;
        let mut below = 0u64;
        for (x, y) in a.pixels().zip(b.pixels()) {
            let diff = std::array::from_fn::<_, 3, _>(|i| x[i].abs_diff(y[i]));
            sum += diff.iter().map(|v| *v as u64).sum::<u64>();
            below += u64::from(diff.iter().all(|v| *v <= 3));
        }
        let count = f64::from(a.width()) * f64::from(a.height());
        println!(
            "{native} / {browser} · {}×{} · mean absolute RGB difference {:.3}/255 · {:.2}% pixels within 3 per channel",
            a.width(),
            a.height(),
            sum as f64 / (3. * count),
            100. * below as f64 / count
        );
    }
    Ok(())
}
