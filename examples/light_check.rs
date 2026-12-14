//! Inspect fixed 1080p sRGB gallery captures, without initializing a GPU.
//! cargo run --release --locked --example light_check [-- output/playwright]
use image::RgbImage;
use std::{error::Error, ops::Range, path::Path};

fn mean(img: &RgbImage, xs: Range<u32>, ys: Range<u32>) -> f64 {
    let count = xs.len() * ys.len();
    let mut total = 0.;
    for y in ys {
        for x in xs.clone() {
            let [r, g, b] = img[(x, y)].0.map(f64::from);
            total += (r + 2. * g + b) * 0.25;
        }
    }
    total / count as f64
}

fn read(path: &Path) -> Result<RgbImage, Box<dyn Error>> {
    let img = image::open(path)?.into_rgb8();
    if img.dimensions() != (1920, 1080) {
        return Err(format!("Expected 1920×1080 at {}", path.display()).into());
    }
    Ok(img)
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| "output".into());
    let mut reference_detail = 0.;
    for (label, dir) in [
        ("Before", Path::new("output/light-before")),
        ("Current", Path::new(&root)),
    ] {
        let native = dir.join("metal.png");
        let main = read(&if native.exists() {
            native
        } else {
            dir.join("web.png")
        })?;
        let chrome = read(&dir.join("chrome.png"))?;
        let studio = read(&dir.join("studio.png"))?;

        // Follow the cube's lower left edge. Both bands are on the lit
        // floor, clear of the bevel and of the cast shadow on the right.
        let band = |offset| {
            let mut sum = 0.;
            for x in 350..555 {
                let y = 773 + (x - 312) * 39 / 100 + offset;
                sum += mean(&main, x..x + 1, y..y + 4);
            }
            sum / 205.
        };
        let cube = band(40) - band(4);
        // Compare three patches of the same floor, from just beneath the
        // sphere through the interior of its cast shadow to clear daylight.
        let foot = mean(&main, 1270..1310, 817..825);
        let shade = mean(&main, 1590..1640, 725..763);
        let light = mean(&main, 1500..1650, 870..928);
        // Sweep right inside the cast shadow, away from the contact point.
        // An abrupt drop after a local peak reveals a bright patch, even
        // when the overall exposure of the scene changes.
        let mut peak = 0.0_f64;
        let mut drop = 0.0_f64;
        for x in (1330..1490).step_by(10) {
            let band = mean(&main, x..x + 10, 820..824);
            peak = peak.max(band);
            drop = drop.max(peak - band);
        }
        // Two adjacent patches of shaded plaster beside the brass foot.
        let halo = mean(&studio, 700..724, 695..705) - mean(&studio, 748..784, 695..705);
        println!("{label} /255 · sphere shadow peak drop {drop:.2} · plinth halo excess {halo:.2}");
        println!(
            "{label} /255 · cube contact contrast {cube:.2} · sphere contact {foot:.2} · shadow {shade:.2} · lit floor {light:.2}"
        );

        // Average vertically before measuring horizontal transitions between
        // reflected clay fins and sky, reducing sensitivity to pixel noise.
        let column = |x| mean(&chrome, x..x + 1, 534..585);
        let detail = (815..1101)
            .map(|x| (column(x) - column(x + 2)).abs())
            .sum::<f64>()
            / 286.;
        let sun = mean(&chrome, 790..831, 403..441);
        let sky = mean(&chrome, 905..1015, 304..383);
        println!("{label} /255 · reflected fin contrast {detail:.2} · sun {sun:.2} · sky {sky:.2}");

        if !(3.0..=80.0).contains(&cube) {
            return Err("Check the cube's lit contact edge for washout or a dark fringe".into());
        }
        if foot < 2. || foot + 12. > shade || shade + 12. > light || light < 75. {
            return Err(
                "Expected distinct sphere contact, shadow and daylight on the floor".into(),
            );
        }
        if sky < 45. || sun < sky + 45. {
            return Err("Check the reflected sky and solar highlight on the chrome sphere".into());
        }
        if detail < 6. || detail < reference_detail * 0.55 {
            return Err("Lost separation of the reflected terracotta fins".into());
        }
        if label == "Current" && (drop > 10. || halo > 10.) {
            return Err("Unexpected bright patch in a shaded contact region".into());
        }
        reference_detail = detail;
    }
    Ok(())
}
