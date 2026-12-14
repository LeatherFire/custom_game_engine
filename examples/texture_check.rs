//! cargo run --release --locked --example texture_check [-- --forest]
//! Measure alpha-test area across a virtual 64× zoom. CPU sampler, no GPU
//! timing or exposure changes. The optional forest check reads bundled GLBs.
#![cfg(not(test))]

#[path = "../src/mips.rs"]
mod mips;
use image::{Rgba, RgbaImage};

fn sample(image: &RgbaImage, u: f32, v: f32) -> f32 {
    let (w, h) = image.dimensions();
    let x = u * w as f32 - 0.5;
    let y = v * h as f32 - 0.5;
    let row = |j: i32| {
        let get = |i: i32| {
            f32::from(image[(i.rem_euclid(w as i32) as u32, j.rem_euclid(h as i32) as u32)][3])
        };
        let i = x.floor() as i32;
        get(i) + (x - x.floor()) * (get(i + 1) - get(i))
    };
    let j = y.floor() as i32;
    row(j) + (y - y.floor()) * (row(j + 1) - row(j))
}

fn check(name: &str, mut img: RgbaImage, cutoff: f32) -> Result<(), String> {
    let mask = mips::MaskCoverage::new(&img, cutoff).ok_or("Expected a mixed mask")?;
    let mut filtered = img.clone();
    // A prime-sized UV grid avoids locking to the texel or half-texel centres.
    const N: u32 = 541;
    let mut area = [[0u32; 25]; 2];
    for level in 0..6 {
        let next = mips::downsample(&img, true);
        let mut corrected = next.clone();
        mask.adjust(&mut corrected);
        for y in 0..N {
            let v = (y as f32 + 0.5) / N as f32;
            for x in 0..N {
                let u = (x as f32 + 0.5) / N as f32;
                for ((a, b), series) in [(&img, &next), (&filtered, &corrected)]
                    .into_iter()
                    .zip(&mut area)
                {
                    let lo = sample(a, u, v);
                    let hi = sample(b, u, v);
                    for step in 0..if level == 5 { 5 } else { 4 } {
                        let alpha = lo + (hi - lo) * (step as f32 * 0.25);
                        series[level * 4 + step] += u32::from(alpha >= cutoff * 255.);
                    }
                }
            }
        }
        img = next;
        filtered = corrected;
    }
    let mut drift = [0f32; 2];
    for (i, series) in area.into_iter().enumerate() {
        let values = series.map(|s| 100. * s as f32 / (N * N) as f32);
        drift[i] = values
            .iter()
            .map(|v| (v - values[0]).abs())
            .fold(0., f32::max);
        let change = values
            .windows(2)
            .map(|p| (p[1] - p[0]).abs())
            .fold(0., f32::max);
        let mode = ["ordinary", "adjusted"][i];
        println!(
            "{name} · {mode} · cutoff {cutoff:.2} · {:.2}% → {:.2}% · max drift {:.2} pp · max step {change:.2} pp",
            values[0], values[24], drift[i]
        );
    }
    // The repeated strips become smaller than one texel across at LOD 6.
    // Track the worst intermediate step too, even where the pattern aliases.
    if drift[1] * 3. >= drift[0] || (name != "strips" && drift[1] > 1.) {
        return Err(format!("Visible area changed too much in {name}"));
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Bilinear repeat + trilinear CPU sampling · 541² UVs · 25 steps, LOD 0–6");
    let pattern = RgbaImage::from_fn(1024, 1024, |x, y| {
        let centre = (x as f32 / 24.).sin() * 7. + y as f32 * 0.75 - x as f32;
        let leaf = (centre.rem_euclid(49.) - 24.).abs() < 4. + (y % 91) as f32 / 13.;
        Rgba([10, 90, 20, if leaf { 255 } else { 0 }])
    });
    for cutoff in [0.28, 0.41, 0.5] {
        check("strips", pattern.clone(), cutoff)?;
    }
    if std::env::args().any(|arg| arg == "--forest") {
        for name in ["pine", "fern", "flower", "grass"] {
            let doc = gltf::Gltf::open(format!("assets/nature/{name}.glb"))?;
            let blob = doc.blob.as_ref().ok_or("Missing binary data")?;
            let m = doc
                .materials()
                .find(|m| m.alpha_mode() == gltf::material::AlphaMode::Mask)
                .ok_or("Missing masked material")?;
            let pbr = m.pbr_metallic_roughness();
            // Check the same linear maps and all minification levels used in the renderer.
            for map in [
                m.normal_texture().map(|t| t.texture()),
                pbr.metallic_roughness_texture().map(|t| t.texture()),
            ]
            .into_iter()
            .flatten()
            {
                let gltf::image::Source::View { view, .. } = map.source().source() else {
                    return Err("Expected embedded data map".into());
                };
                let mut src =
                    image::load_from_memory(&blob[view.offset()..view.offset() + view.length()])?
                        .into_rgba8();
                while src.dimensions() != (1, 1) {
                    let expected = image::imageops::resize(
                        &src,
                        (src.width() / 2).max(1),
                        (src.height() / 2).max(1),
                        image::imageops::FilterType::Triangle,
                    );
                    let mip = mips::linear_mip(&src);
                    if mip != expected {
                        return Err(format!(
                            "{name} texture {} differs at {:?}",
                            map.index(),
                            mip.dimensions()
                        )
                        .into());
                    }
                    src = mip;
                }
            }
            let map = pbr
                .base_color_texture()
                .ok_or("Missing base map")?
                .texture()
                .source();
            let gltf::image::Source::View { view, .. } = map.source() else {
                return Err("Expected embedded mask".into());
            };
            let img = image::load_from_memory(&blob[view.offset()..view.offset() + view.length()])?;
            check(
                name,
                img.to_rgba8(),
                m.alpha_cutoff().unwrap_or(0.5) / pbr.base_color_factor()[3],
            )?;
        }
    }
    Ok(())
}
