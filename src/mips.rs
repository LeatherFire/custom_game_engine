//! CPU mipmaps for glTF base color and emissive textures.
use image::{Rgba, RgbaImage};
use std::sync::LazyLock;

// Keep the inner loop free of pow() and avoid a full-size linear float image.
// Linear values span 0..65535, with enough precision for the darkest sRGB codes.
static TRANSFER: LazyLock<([f32; 256], Vec<u8>)> = LazyLock::new(|| {
    let linear = |code: f32| {
        let s = code / 255.;
        65535.
            * if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
    };
    let decode = std::array::from_fn(|i| linear(i as f32));
    let mut encode = Vec::with_capacity(65536);
    for code in 0..255 {
        // Each interval ends at the midpoint between two encoded values.
        encode.resize(linear(code as f32 + 0.5).ceil() as usize, code as u8);
    }
    encode.resize(65536, 255);
    (decode, encode)
});

// For 2n+1 -> n, footprint i starts at 2i + i/n and ends at
// 2i + 2 + (i+1)/n. Scale the three overlaps by n to keep integer weights.
fn taps(size: u32, i: u32) -> ([f32; 3], usize) {
    if size == 1 {
        ([1., 0., 0.], 1)
    } else if size.is_multiple_of(2) {
        ([1., 1., 0.], 2)
    } else {
        let n = size / 2;
        ([(n - i) as f32, n as f32, (i + 1) as f32], 3)
    }
}

/// Filter in linear light. MASK and BLEND use coverage-weighted RGB and
/// return straight alpha so subsequent mips and the shader see the same format.
pub fn downsample(img: &RgbaImage, coverage: bool) -> RgbaImage {
    let (width, height) = img.dimensions();
    let (decode, encode) = &*TRANSFER;
    RgbaImage::from_fn((width / 2).max(1), (height / 2).max(1), |x, y| {
        let (wx, nx) = taps(width, x);
        let (wy, ny) = taps(height, y);
        let mut rgb = [0.; 3];
        let mut alpha = 0.;
        let mut area = 0.;
        for (j, &dy) in wy[..ny].iter().enumerate() {
            for (i, &dx) in wx[..nx].iter().enumerate() {
                let p = img.get_pixel(2 * x + i as u32, 2 * y + j as u32);
                let weight = dx * dy;
                let covered = weight * f32::from(p[3]);
                area += weight;
                alpha += covered;
                let w = if coverage { covered } else { weight };
                for c in 0..3 {
                    rgb[c] += w * decode[p[c] as usize];
                }
            }
        }
        let scale = 1. / if coverage { alpha.max(1.) } else { area };
        let [r, g, b] = rgb.map(|c| encode[((c * scale + 0.5) as usize).min(65535)]);
        Rgba([r, g, b, (alpha / area + 0.5) as u8])
    })
}

// Keep four fractional bits so a threshold between two alpha codes
// survives binning. Small maps need extra samples to estimate coverage.
const MAX_BIN: usize = 255 * 16;
fn alpha_histogram(img: &RgbaImage) -> [u32; MAX_BIN + 1] {
    if img.width().max(img.height()) <= 128 {
        histogram::<8>(img)
    } else {
        histogram::<2>(img)
    }
}

/// Approximate alpha-test coverage in the repeat sampler, including the
/// transitions between neighbouring texels. A texel-centre count alone
/// misses the shape change introduced by bilinear filtering at distance.
fn histogram<const N: usize>(img: &RgbaImage) -> [u32; MAX_BIN + 1] {
    let (width, height) = img.dimensions();
    let mut bins = [0; MAX_BIN + 1];
    let d = 2 * N;
    for y in 0..height {
        let next = (y + 1) % height;
        let column = |x| [usize::from(img[(x, y)][3]), usize::from(img[(x, next)][3])];
        let mut left = column(width - 1);
        for x in 0..width {
            let right = column(x);
            for v in (1..d).step_by(2) {
                let a = left[0] * (d - v) + left[1] * v;
                let b = right[0] * (d - v) + right[1] * v;
                for u in (1..d).step_by(2) {
                    let alpha = a * (d - u) + b * u;
                    bins[(16 * alpha + d * d / 2) / (d * d)] += 1;
                }
            }
            left = right;
        }
    }
    bins
}

pub struct MaskCoverage {
    threshold: f64,
    covered: f64,
}

impl MaskCoverage {
    pub fn new(img: &RgbaImage, cutoff: f32) -> Option<Self> {
        if !(cutoff > 0. && cutoff <= 1.) || img.len() <= 4 {
            return None;
        }
        let threshold = f64::from(cutoff * MAX_BIN as f32);
        let bins = alpha_histogram(img);
        let hits = bins[threshold.ceil() as usize..].iter().sum::<u32>();
        let covered = hits as f64 / f64::from(bins.iter().sum::<u32>());
        (covered > 0. && covered < 1.).then_some(Self { threshold, covered })
    }

    // Match the original visible area without changing RGB. Only the upload
    // uses these adjusted alpha values, never the input to later mip levels.
    pub fn adjust(&self, img: &mut RgbaImage) {
        let bins = alpha_histogram(img);
        let target = self.covered * f64::from(bins.iter().sum::<u32>());
        let mut best =
            (bins[self.threshold.ceil() as usize..].iter().sum::<u32>() as f64 - target).abs();
        let mut hits = 0;
        let mut scale = 1.;
        // Invert the alpha quantile. Limit amplification of sparse details
        // and keep alpha zero transparent even at the coarsest levels.
        for i in (1..bins.len()).rev() {
            hits += bins[i];
            let error = (hits as f64 - target).abs();
            if error < best {
                best = error;
                scale = (self.threshold / (i as f64 - 0.5)).clamp(0.5, 2.) as f32;
            }
        }
        if scale != 1. {
            for p in img.pixels_mut() {
                p[3] = (f32::from(p[3]) * scale + 0.5) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_linear_light_and_preserves_constant_colors() {
        let stripes = RgbaImage::from_fn(2, 2, |x, _| Rgba([255 * x as u8, 0, 0, 255]));
        assert_eq!(downsample(&stripes, false)[(0, 0)].0, [188, 0, 0, 255]);
        let ramp = RgbaImage::from_fn(512, 1, |x, _| Rgba([(x / 2) as u8; 4]));
        let mip = downsample(&ramp, false);
        for (x, _, p) in mip.enumerate_pixels() {
            assert_eq!(p.0, [x as u8; 4]);
        }
    }

    #[test]
    fn hidden_color_only_contributes_to_opaque_maps() {
        let mut tex = RgbaImage::from_pixel(1, 2, Rgba([0, 0, 255, 0]));
        assert_eq!(downsample(&tex, true)[(0, 0)].0, [0; 4]);
        tex[(0, 0)] = Rgba([255, 0, 0, 255]);
        assert_eq!(downsample(&tex, true)[(0, 0)].0, [255, 0, 0, 128]);
        assert_eq!(downsample(&tex, false)[(0, 0)].0, [188, 0, 188, 128]);
        tex[(0, 1)][3] = 85;
        assert_eq!(downsample(&tex, true)[(0, 0)].0, [225, 0, 137, 170]);
    }

    #[test]
    fn odd_footprints_share_the_middle_and_keep_the_edges() {
        let mut tex = RgbaImage::from_pixel(5, 3, Rgba([0; 4]));
        tex[(2, 1)] = Rgba([255, 0, 0, 255]);
        tex[(4, 2)] = Rgba([255, 0, 0, 255]);
        let mip = downsample(&tex, true);
        assert_eq!(mip.dimensions(), (2, 1));
        assert_eq!(mip[(0, 0)].0, [255, 0, 0, 17]);
        assert_eq!(mip[(1, 0)].0, [255, 0, 0, 51]);
        let last = downsample(&mip, true);
        assert_eq!(last.dimensions(), (1, 1));
        assert_eq!(last[(0, 0)].0, [255, 0, 0, 34]);
        assert_eq!(downsample(&last, true), last);
    }

    #[test]
    fn mask_adjustment_respects_constant_maps_and_unreachable_cutoffs() {
        let clear = RgbaImage::from_pixel(13, 7, Rgba([127, 80, 0, 0]));
        let solid = RgbaImage::from_pixel(1, 6, Rgba([80, 0, 33, 255]));
        assert!(MaskCoverage::new(&clear, 0.5).is_none());
        assert!(MaskCoverage::new(&solid, 0.5).is_none());
        let stripes = RgbaImage::from_fn(9, 1, |x, _| Rgba([5, 1, 3, (x % 2) as u8 * 255]));
        for cutoff in [-2., -1., 0., 1.1] {
            assert!(MaskCoverage::new(&stripes, cutoff).is_none());
        }
        assert!(MaskCoverage::new(&stripes, 0.5).is_some());
    }

    #[test]
    fn minified_mask_keeps_cutout_area_and_color() {
        let image = RgbaImage::from_fn(137, 91, |x, y| {
            let alpha = if (x + 3 * y) % 35 < 11 { 255 } else { 0 };
            Rgba([42, 124, 17, alpha])
        });
        let mask = MaskCoverage::new(&image, 0.3).unwrap();
        let mip = downsample(&downsample(&image, true), true);
        let mut adjusted = mip.clone();
        mask.adjust(&mut adjusted);
        let drift = |img| (MaskCoverage::new(img, 0.3).unwrap().covered - mask.covered).abs();
        assert!(drift(&adjusted) < 0.025);
        assert!(drift(&adjusted) < drift(&mip));
        for (a, b) in mip.pixels().zip(adjusted.pixels()) {
            assert_eq!(a.0[..3], b.0[..3]);
            if a[3] == 0 {
                assert_eq!(b[3], 0);
            }
        }
    }
}
