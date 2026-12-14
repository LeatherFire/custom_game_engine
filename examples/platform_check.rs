//! npm run test:platform · paired Metal / WebGPU capture at 1080p.
//! npm run test:platform -- --scene lake · low pass and shoreline cut.
//! The native side writes the shared inputs before the browser replays them.
#[cfg(target_os = "macos")]
pub mod support;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Recording the reference requires macOS and Metal.");
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use std::{env, path::PathBuf};
    let mut args = env::args_os().skip(1);
    let mode = args.next();
    let dir = PathBuf::from(
        args.next()
            .ok_or("Expected --record DIR or --compare DIR")?,
    );
    let lake = match args.next().as_deref().and_then(|s| s.to_str()) {
        None => false,
        Some("--lake") => true,
        _ => return Err("Expected --lake or no arguments after DIR".into()),
    };
    if args.next().is_some() {
        return Err("Unexpected argument".into());
    }
    match mode.as_deref().and_then(|s| s.to_str()) {
        Some("--record") => check::record(&dir, lake),
        Some("--compare") => check::compare(&dir, lake),
        _ => Err("Expected --record DIR or --compare DIR".into()),
    }
}

#[cfg(target_os = "macos")]
mod check {
    use super::support::{Capture, Result};
    use image::RgbImage;
    use luma_engine::script::Script;
    use std::{fs, io::Write, path::Path};

    const SIZE: (u32, u32) = (1920, 1080);
    const LAST: usize = 36;

    fn scenes(lake: bool) -> &'static [(&'static str, u8)] {
        if lake {
            &[("lake", 13)]
        } else {
            &[("main", 0), ("lantern", 0), ("nature", 3), ("atelier", 10)]
        }
    }

    // Frame 0 is the ordinary 32nd capture. Drag and zoom, reverse the
    // whole path, pause, then orbit far enough to discard camera history.
    fn step(i: usize, lake: bool) -> (&'static str, [f32; 4]) {
        match i {
            0 => ("still", [0.; 4]),
            // Orbit down towards the waterline, then retrace the same arc.
            1..=12 if lake => ("forward", [0.84, -1.8, -37., 0.]),
            13..=24 if lake => ("return", [-0.84, 1.8, 37., 0.]),
            1..=12 => ("forward", [2., 0.5, -4., 0.]),
            13..=24 => ("return", [-2., -0.5, 4., 0.]),
            25..=28 => ("pause", [0.; 4]),
            29 if lake => ("cut", [0.; 4]),
            29 => ("cut", [-84., 4., 0., 0.]),
            _ => ("settle", [0.; 4]),
        }
    }

    // Orbit alone cannot move the target from the middle of the lake to
    // the shoreline. Replay this exact camera record once on both hosts.
    fn camera(i: usize, lake: bool) -> &'static [f32] {
        if lake && i == 29 {
            &[
                6., 0., 0., 2.4, 26., 0., 0., 23., 0., 1., 1., 1., 0., 1., 46., 0.,
            ]
        } else {
            &[]
        }
    }

    pub fn record(dir: &Path, lake: bool) -> Result<()> {
        let metal = dir.join("metal");
        fs::create_dir(&metal)?;
        let mut route = fs::File::create_new(dir.join("route.tsv"))?;
        for i in 0..=LAST {
            let (phase, [x, y, z, key]) = step(i, lake);
            write!(route, "{i}\t{phase}\t{x}\t{y}\t{z}\t{key}")?;
            for value in camera(i, lake) {
                write!(route, "\t{value}")?;
            }
            writeln!(route)?;
        }
        for &(name, slot) in scenes(lake) {
            let mut script = Script::with_scene(slot)?;
            let mut target = Capture::new(SIZE.0, SIZE.1)?;
            target.engine.set_model(name == "lantern");
            let dt = 1. / 60.;
            for i in 0..32 {
                let packet = script.frame(dt, i as f32 * dt, [0.; 4])?;
                target.tick(&packet)?;
            }
            for i in 0..=LAST {
                if i > 0 {
                    let input = step(i, lake).1;
                    let mut packet = script.frame(dt, (31 + i) as f32 * dt, input)?;
                    packet.extend_from_slice(camera(i, lake));
                    target.tick_with_input(&packet, input)?;
                }
                image::save_buffer(
                    metal.join(format!("{name}-{i:02}.png")),
                    &target.read()?,
                    SIZE.0,
                    SIZE.1,
                    image::ColorType::Rgba8,
                )?;
            }
        }
        Ok(())
    }

    #[derive(Default)]
    struct ErrorStats {
        sum: u64,
        temporal: u64,
        lag: u64,
        peak: u8,
        peak_at: usize,
        over: [u64; 3],
        markers: Vec<u32>,
    }

    fn difference(
        metal: &RgbImage,
        web: &RgbImage,
        previous: Option<(&RgbImage, &RgbImage)>,
    ) -> ErrorStats {
        let mut stats = ErrorStats::default();
        for (i, (a, b)) in metal
            .as_raw()
            .chunks_exact(3)
            .zip(web.as_raw().chunks_exact(3))
            .enumerate()
        {
            let mut peak = 0;
            for c in 0..3 {
                let value = a[c].abs_diff(b[c]);
                stats.sum += u64::from(value);
                peak = peak.max(value);
                if let Some((old_a, old_b)) = previous {
                    let j = i * 3 + c;
                    let da = i16::from(a[c]) - i16::from(old_a.as_raw()[j]);
                    let db = i16::from(b[c]) - i16::from(old_b.as_raw()[j]);
                    stats.temporal += u64::from(da.abs_diff(db));
                    // A deliberately wrong pairing detects compositor lag.
                    stats.lag += u64::from(a[c].abs_diff(old_b.as_raw()[j]));
                }
            }
            // Bound viewer size on failed captures. Metrics always use every pixel.
            if peak > 3 && stats.markers.len() < 4096 {
                stats.markers.push(i as u32);
            }
            if peak > stats.peak {
                stats.peak = peak;
                stats.peak_at = i;
            }
            for (count, threshold) in stats.over.iter_mut().zip([3, 10, 32]) {
                *count += u64::from(peak > threshold);
            }
        }
        stats
    }

    // The offline viewer uses small JPEGs for context. Keep the two
    // 128x128 crops around the worst pixel lossless and at source resolution.
    struct Review {
        previews: [RgbImage; 2],
        crops: RgbImage,
    }
    const COLS: u32 = 6;
    const ROWS: u32 = (LAST as u32 + 1).div_ceil(COLS);
    const SIDE: u32 = 128;

    impl Review {
        fn new() -> Self {
            Self {
                previews: std::array::from_fn(|_| RgbImage::new(COLS * 640, ROWS * 360)),
                crops: RgbImage::new(2 * COLS * SIDE, ROWS * SIDE),
            }
        }

        fn add(&mut self, i: u32, x: u32, y: u32, frames: [&RgbImage; 2]) {
            let (col, row) = (i % COLS, i / COLS);
            let left = x.saturating_sub(SIDE / 2).min(SIZE.0 - SIDE);
            let top = y.saturating_sub(SIDE / 2).min(SIZE.1 - SIDE);
            for (index, frame) in frames.into_iter().enumerate() {
                use image::imageops::{crop_imm, replace, thumbnail};
                replace(
                    &mut self.previews[index],
                    &thumbnail(frame, 640, 360),
                    (col * 640).into(),
                    (row * 360).into(),
                );
                let crop = crop_imm(frame, left, top, SIDE, SIDE);
                replace(
                    &mut self.crops,
                    &*crop,
                    ((2 * col + index as u32) * SIDE).into(),
                    (row * SIDE).into(),
                );
            }
        }

        fn save(&self, dir: &Path, name: &str) -> Result<()> {
            use image::codecs::jpeg::JpegEncoder;
            use std::io::BufWriter;
            for (side, img) in ["metal", "web"].into_iter().zip(&self.previews) {
                let file = fs::File::create(dir.join(format!("{name}-{side}.jpg")))?;
                let mut writer = BufWriter::new(file);
                JpegEncoder::new_with_quality(&mut writer, 90).encode_image(img)?;
                writer.flush()?;
            }
            self.crops.save(dir.join(format!("{name}-crops.png")))?;
            Ok(())
        }
    }

    pub fn compare(dir: &Path, lake: bool) -> Result<()> {
        let review = dir.join("review");
        fs::create_dir_all(&review)?;
        let mut details = fs::File::create(dir.join("details.jsonl"))?;
        let mut table =
            String::from("scene\tframe\tphase\tmae\ttemporal\tlag\tpeak\tx\ty\tgt3\tgt10\tgt32\n");
        let channels = f64::from(SIZE.0 * SIZE.1 * 3);
        for &(name, _) in scenes(lake) {
            let mut sheet = Review::new();
            let mut previous = None;
            for i in 0..=LAST {
                let read = |platform: &str| -> Result<RgbImage> {
                    let path = dir.join(platform).join(format!("{name}-{i:02}.png"));
                    let frame = image::open(&path)?.into_rgb8();
                    if frame.dimensions() != SIZE {
                        return Err(format!("Unexpected size at {}", path.display()).into());
                    }
                    Ok(frame)
                };
                let metal = read("metal")?;
                let web = read("web")?;
                let phase = step(i, lake).0;
                let s = difference(&metal, &web, previous.as_ref().map(|(a, b)| (a, b)));
                let mae = s.sum as f64 / channels;
                let [gt3, gt10, gt32] = s.over;
                let xy = s.peak_at as u32;
                let (x, y) = (xy % SIZE.0, xy / SIZE.0);
                sheet.add(i as u32, x, y, [&metal, &web]);
                writeln!(
                    details,
                    "[{:?},{:?},{:?}]",
                    s.markers,
                    metal[(x, y)].0,
                    web[(x, y)].0
                )?;
                let changes = if i == 0 {
                    "\t".to_owned()
                } else {
                    format!(
                        "{:.8}\t{:.8}",
                        s.temporal as f64 / channels,
                        s.lag as f64 / channels
                    )
                };
                table.push_str(&format!(
                    "{name}\t{i}\t{phase}\t{mae:.8}\t{changes}\t{}\t{x}\t{y}\t{gt3}\t{gt10}\t{gt32}\n", s.peak
                ));
                previous = Some((metal, web));
            }
            sheet.save(&review, name)?;
        }
        fs::write(dir.join("metrics.tsv"), table)?;
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn differences_use_signed_motion_and_count_each_pixel_once() {
            let frame = |value| RgbImage::from_raw(1, 1, vec![value; 3]).unwrap();
            let (a, b) = (frame(10), frame(30));
            let still = difference(&a, &b, None);
            assert_eq!((still.sum, still.peak, still.over), (60, 20, [1, 1, 0]));
            assert_eq!(difference(&a, &b, Some((&b, &a))).temporal, 120);
            assert_eq!(
                difference(&a, &b, Some((&frame(0), &frame(20)))).temporal,
                0
            );
        }
    }
}
