//! KHR_materials_diffuse_transmission. RGB is sRGB and A is an independent,
//! linear fraction of non-specular light. Neither channel represents coverage.
use gltf::json::Value;
use image::{Rgba, RgbaImage};

pub(crate) const NAME: &str = "KHR_materials_diffuse_transmission";

// gltf-rs 1.4.1 stores this extension as JSON. Both the loader and Q03
// validate the same values, without accepting strings or truncating arrays.
pub(crate) fn factors(ext: &Value) -> Result<(f32, [f32; 3]), &'static str> {
    if !ext.is_object() {
        return Err("");
    }
    let unit = |v: &Value| {
        v.as_f64()
            .filter(|n| (0.0..=1.0).contains(n))
            .map(|n| n as f32)
    };
    let strength = match ext.get("diffuseTransmissionFactor") {
        Some(value) => unit(value).ok_or("/diffuseTransmissionFactor")?,
        None => 0.,
    };
    let mut rgb = [1.; 3];
    if let Some(value) = ext.get("diffuseTransmissionColorFactor") {
        const FIELD: &str = "/diffuseTransmissionColorFactor";
        let channels = value.as_array().filter(|v| v.len() == 3).ok_or(FIELD)?;
        for (dst, v) in rgb.iter_mut().zip(channels) {
            *dst = unit(v).ok_or(FIELD)?;
        }
    }
    Ok((strength, rgb))
}

// Upsample rather than discard detail when the maps have different sizes.
// Match the material's repeating sampler at texel centres. Decode sRGB before
// interpolation and keep the output RGBA8, even for large external maps.
fn sample(img: &RgbaImage, x: u32, y: u32, w: u32, h: u32, rgb: bool) -> Rgba<u8> {
    if img.dimensions() == (w, h) {
        return img[(x, y)];
    }
    let taps = |i: u32, src: u32, dst: u32| {
        let s = (i as f32 + 0.5) * src as f32 / dst as f32 - 0.5;
        let a = (s.floor() as i32).rem_euclid(src as i32) as u32;
        (a, (a + 1) % src, s - s.floor())
    };
    let (x0, x1, fx) = taps(x, img.width(), w);
    let (y0, y1, fy) = taps(y, img.height(), h);
    let mut result = Rgba([255; 4]);
    let (decode, encode) = &*crate::mips::TRANSFER;
    for c in if rgb { 0..3 } else { 3..4 } {
        let read = |x, y| {
            let v = img[(x, y)][c];
            if rgb {
                decode[usize::from(v)]
            } else {
                f32::from(v)
            }
        };
        let row = |y| read(x0, y) * (1. - fx) + read(x1, y) * fx;
        let v = (row(y0) * (1. - fy) + row(y1) * fy).round();
        result[c] = if rgb {
            encode[(v as usize).min(65535)]
        } else {
            v as u8
        };
    }
    result
}

pub(super) fn pack(
    rgb: Option<RgbaImage>,
    amount: Option<RgbaImage>,
) -> Result<Option<RgbaImage>, String> {
    let image = match (rgb, amount) {
        (None, None) => return Ok(None),
        (Some(mut color), None) => {
            for p in color.pixels_mut() {
                p[3] = 255;
            }
            color
        }
        (None, Some(mut alpha)) => {
            for p in alpha.pixels_mut() {
                p.0[..3].fill(255);
            }
            alpha
        }
        (Some(color), Some(alpha)) => {
            let w = color.width().max(alpha.width());
            let h = color.height().max(alpha.height());
            if w.max(h) > wgpu::Limits::default().max_texture_dimension_2d {
                return Err("Unsupported diffuse transmission map dimensions".into());
            }
            RgbaImage::from_fn(w, h, |x, y| {
                let mut rgba = sample(&color, x, y, w, h, true);
                rgba[3] = sample(&alpha, x, y, w, h, false)[3];
                rgba
            })
        }
    };
    Ok(Some(image))
}

#[test]
fn mixed_size_maps_filter_color_in_linear_light_and_amount_independently() {
    let color = RgbaImage::from_fn(2, 3, |x, _| Rgba([255 * x as u8, 0, 0, 0]));
    let amount = RgbaImage::from_fn(3, 2, |_, y| Rgba([0, 0, 0, 255 * y as u8]));
    let combined = pack(Some(color), Some(amount)).unwrap().unwrap();
    assert_eq!(combined.dimensions(), (3, 3));
    assert_eq!(combined[(1, 1)].0, [188, 0, 0, 128]);
}
