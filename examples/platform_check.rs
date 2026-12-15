//! npm run test:platform · paired Metal / WebGPU capture at 1080p.
//! npm run test:platform -- --scene lake · low pass and shoreline cut.
//! npm run test:platform -- --scene river · pool, rapids and bank close-up.
//! npm run test:platform -- --scene sea · cove, surf from above and wet sand.
//! npm run test:platform -- --scene ocean · swells, whitecaps and distant horizon.
//! npm run test:platform -- --scene valley · camera path shared by both terrain layouts.
//! npm run test:platform -- --scene valley --bank · roots, stones and shallows.
//! node scripts/check-static.mjs · static LOD and full detail on both platforms.
//! Add --dry to a water route to record the same cameras without water.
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
    let route = match args.next().as_deref() {
        None => check::Route::Standard,
        Some(s) if s == "--car" => check::Route::Car,
        Some(s) if s == "--lake" => check::Route::Lake,
        Some(s) if s == "--river" => check::Route::River,
        Some(s) if s == "--sea" => check::Route::Sea,
        Some(s) if s == "--ocean" => check::Route::Ocean,
        Some(s) if s == "--valley" => check::Route::Valley,
        _ => return Err("Expected DIR [--car|--lake|--river|--sea|--ocean|--valley]".into()),
    };
    let mut args = args.peekable();
    let route = if route == check::Route::Valley && args.next_if(|s| s == "--bank").is_some() {
        check::Route::ValleyBank
    } else {
        route
    };
    let dry = route.supports_dry() && args.next_if(|s| s == "--dry").is_some();
    let full = route.checks_lod() && args.next_if(|s| s == "--no-static-lod").is_some();
    if args.next().is_some() {
        return Err("Invalid camera route or capture options".into());
    }
    match mode.as_deref().and_then(|s| s.to_str()) {
        Some("--record") => check::record(&dir, route, dry, !full),
        Some("--compare") if !dry && !full => check::compare(&dir, route),
        _ => Err(
            "Expected --record DIR [ROUTE [--dry|--no-static-lod]] or --compare DIR [ROUTE]".into(),
        ),
    }
}

#[cfg(target_os = "macos")]
mod check {
    use super::support::{Capture, Record, Result};
    use image::RgbImage;
    use luma_engine::script::Script;
    use std::{fs, io::Write, path::Path};

    const SIZE: (u32, u32) = (1920, 1080);
    const LAST: usize = 36;

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Route {
        Standard,
        Car,
        Lake,
        River,
        Sea,
        Ocean,
        Valley,
        ValleyBank,
    }

    impl Route {
        pub fn supports_dry(self) -> bool {
            matches!(self, Self::Lake | Self::River | Self::Sea | Self::Ocean)
        }
        pub fn checks_lod(self) -> bool {
            matches!(self, Self::Car | Self::ValleyBank)
        }
    }

    fn scenes(route: Route) -> &'static [(&'static str, u8)] {
        match route {
            Route::Standard => &[("main", 0), ("lantern", 0), ("nature", 3), ("atelier", 10)],
            Route::Car => &[("car", 1)],
            Route::Lake => &[("lake", 13)],
            Route::River => &[("river", 14)],
            Route::Sea => &[("sea", 15)],
            Route::Ocean => &[("ocean", 16)],
            Route::Valley | Route::ValleyBank => &[("valley", 17)],
        }
    }

    // Frame 0 is the ordinary 32nd capture. Drag and zoom, reverse the
    // whole path, pause, then orbit far enough to discard camera history.
    fn step(i: usize, route: Route) -> (&'static str, [f32; 4]) {
        match i {
            0 => ("still", [0.; 4]),
            // Never orbit on top of an explicit pose.
            1..=12 if !matches!(route, Route::Standard | Route::Lake) => ("forward", [0.; 4]),
            13..=24 if !matches!(route, Route::Standard | Route::Lake) => ("return", [0.; 4]),
            // Orbit down towards the waterline, then retrace the same arc.
            1..=12 if route == Route::Lake => ("forward", [0.84, -1.8, -37., 0.]),
            13..=24 if route == Route::Lake => ("return", [-0.84, 1.8, 37., 0.]),
            1..=12 => ("forward", [2., 0.5, -4., 0.]),
            13..=24 => ("return", [-2., -0.5, 4., 0.]),
            25..=28 => ("pause", [0.; 4]),
            29 if route != Route::Standard => ("cut", [0.; 4]),
            29 => ("cut", [-84., 4., 0., 0.]),
            _ => ("settle", [0.; 4]),
        }
    }

    // Reach the middle pose on frame 6 and the last on 12. Retrace
    // precisely, so the water moves even when the camera returns home.
    fn excursion(i: usize, poses: [[f32; 6]; 3]) -> [f32; 6] {
        let j = i.min(24 - i);
        let segment = usize::from(j > 6);
        let t = (j - 6 * segment) as f32 / 6.;
        std::array::from_fn(|n| (1. - t) * poses[segment][n] + t * poses[segment + 1][n])
    }

    // Each record is written to route.tsv so the browser replays the same
    // f32 pose instead of interpolating a second path in JavaScript.
    fn camera(i: usize, route: Route) -> Option<Record> {
        let (pose, fov) = match (route, i) {
            (Route::Car, 1..=24) => {
                // Pull back along the open side of the courtyard. Constant
                // fractional distance steps avoid discarding temporal history.
                let t = i.min(24 - i) as f32 / 12.;
                let scale = 12_f32.powf(t);
                let (s, c) = (0.62 * t).sin_cos();
                let x = (4.7 * c + 4.74 * s) * scale;
                let z = (4.74 * c - 4.7 * s) * scale;
                ([x, 1.65 + 3. * t, z + 0.16, 0., 0.76, 0.16], 29.)
            }
            (Route::Car, 29) => ([8., 4., 38., 0., 0.76, 0.16], 29.),
            (Route::Lake, 29) => ([0., 2.4, 26., 0., 0., 23.], 46.),
            (Route::River, 1..=24) => {
                // The camera passes the mirror-to-slope transition at z=0
                // and looks upstream at the boulders on the first bend.
                let pool = [2.7, 1.85, 4.8, -1.5, 0.41, -6.4];
                let low = [0.75, 0.39, 0., -1.55, 0.17, -4.];
                let rapids = [-1.2, 1.25, -4.6, -1.85, 0.55, -9.16];
                (excursion(i, [pool, low, rapids]), 48.)
            }
            (Route::River, 29) => ([-2.65, 1.76, 0.1, -1.9, 0.07, -1.9], 48.),
            (Route::Sea, 1..=24) => {
                let cove = [2.25, 1.6, 4.65, -1.9, 0.08, -6.6];
                let breakers = [1.2, 6.8, 2.9, -0.95, 0.2, -4.5];
                let surf = [0., 9., 0.52, 0., 0.01, -0.35];
                (excursion(i, [cove, breakers, surf]), 51.)
            }
            (Route::Sea, 29) => ([0.56, 0.74, 2., -1.3, 0.025, -0.72], 51.),
            (Route::Ocean, 1..=24) => {
                let stacks = [0., 3.8, 12., 0., 0.35, -12.];
                let low = [4., 1.85, 6., 10.8, 0.2, -14.];
                let high = [-9., 26., -21., -17., 8.5, -60.];
                (excursion(i, [stacks, low, high]), 54.)
            }
            // Align with the sun off the coast. The old 500 m far plane
            // would cut across the reflection below the horizon.
            (Route::Ocean, 29) => ([1520., 65., -1143., 1539.72, 50., -1201.], 54.),
            (Route::Valley, 1..=24) => {
                // Cross the x=0 tile boundary as the eye descends towards
                // the lake, then inspect the same edge in reverse.
                let vista = [0., 9.5, 30., 0., 8.65, 8.];
                let slope = [3., 5., 19., -2., 4., -14.];
                let shore = [-3., 1.75, 10., 3., 3.5, -14.];
                (excursion(i, [vista, slope, shore]), 52.)
            }
            (Route::Valley, 29) => ([28., 44., 61., -4., 9., -37.], 52.),
            (Route::ValleyBank, 1..=24) => {
                let vista = [0., 9.5, 30., 0., 8.65, 8.];
                let bank = [0.15, 2., 20.4, 4., 1.1, 14.];
                let shallows = [4.5, 0.67, 17.6, 10.7, 1.35, 8.5];
                (excursion(i, [vista, bank, shallows]), 52.)
            }
            (Route::ValleyBank, 29) => ([8.8, 0.7, 12.3, 12., 0.52, 9.1], 52.),
            _ => return None,
        };
        let mut cmd = [0.; 16];
        cmd[0] = 6.;
        cmd[2..8].copy_from_slice(&pose);
        cmd[9..12].fill(1.);
        cmd[13] = 1.;
        cmd[14] = fov;
        Some(cmd)
    }

    pub fn record(dir: &Path, route: Route, dry: bool, static_lod: bool) -> Result<()> {
        let metal = dir.join("metal");
        fs::create_dir(&metal)?;
        let mut path = fs::File::create_new(dir.join("route.tsv"))?;
        for i in 0..=LAST {
            let (phase, [x, y, z, key]) = step(i, route);
            write!(path, "{i}\t{phase}\t{x}\t{y}\t{z}\t{key}")?;
            for value in camera(i, route).into_iter().flatten() {
                write!(path, "\t{value}")?;
            }
            writeln!(path)?;
        }
        for &(name, slot) in scenes(route) {
            let mut script = Script::with_scene(slot)?;
            let mut target = Capture::new(SIZE.0, SIZE.1)?;
            target.engine.set_model(name == "lantern");
            target.engine.set_water(!dry);
            target.engine.set_static_lod(static_lod);
            let mut work = if route.checks_lod() {
                let mut out = fs::File::create_new(dir.join("work.tsv"))?;
                writeln!(
                    out,
                    "frame\tview\ttriangles\tfull\tdraws\tinstances\treduced"
                )?;
                Some(out)
            } else {
                None
            };
            let dt = 1. / 60.;
            for i in 0..32 {
                let packet = script.frame(dt, i as f32 * dt, [0.; 4])?;
                target.tick(&packet)?;
            }
            for i in 0..=LAST {
                if i > 0 {
                    let input = step(i, route).1;
                    let mut packet = script.frame(dt, (31 + i) as f32 * dt, input)?;
                    if let Some(cmd) = camera(i, route) {
                        packet.extend(cmd);
                    }
                    target.tick_with_input(&packet, input)?;
                }
                if let Some(out) = &mut work {
                    let counts = target.engine.static_lod_work();
                    for (view, row) in ["camera", "sun", "mirror"]
                        .iter()
                        .zip(counts.chunks_exact(5))
                    {
                        write!(out, "{i}\t{view}")?;
                        for v in row {
                            write!(out, "\t{v}")?;
                        }
                        writeln!(out)?;
                    }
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

    pub fn compare(dir: &Path, route: Route) -> Result<()> {
        let review = dir.join("review");
        fs::create_dir_all(&review)?;
        let mut details = fs::File::create(dir.join("details.jsonl"))?;
        let mut table =
            String::from("scene\tframe\tphase\tmae\ttemporal\tlag\tpeak\tx\ty\tgt3\tgt10\tgt32\n");
        let channels = f64::from(SIZE.0 * SIZE.1 * 3);
        for &(name, _) in scenes(route) {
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
                let phase = step(i, route).0;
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
        fn named_routes_keep_the_same_phases_and_do_not_compound_camera_motion() {
            let tours = [
                Route::Car,
                Route::River,
                Route::Sea,
                Route::Ocean,
                Route::Valley,
                Route::ValleyBank,
            ];
            assert_eq!(scenes(Route::Valley), &[("valley", 17)]);
            assert_eq!(scenes(Route::Car), &[("car", 1)]);
            assert_eq!(scenes(Route::ValleyBank), scenes(Route::Valley));
            assert!(!Route::Valley.supports_dry());
            assert!(!Route::ValleyBank.supports_dry());
            for i in 0..=LAST {
                assert_eq!(step(i, Route::Lake).0, step(i, Route::Standard).0);
                assert!(camera(i, Route::Standard).is_none());
                assert_eq!(camera(i, Route::Lake).is_some(), i == 29);
                for route in tours {
                    assert_eq!(step(i, route), (step(i, Route::Standard).0, [0.; 4]));
                    assert_eq!(camera(i, route).is_some(), matches!(i, 1..=24 | 29));
                }
            }
            for i in 1..=12 {
                for route in tours {
                    let pose = camera(i, route).unwrap();
                    assert_eq!(pose, camera(24 - i, route).unwrap());
                    assert_eq!(pose[0], 6.);
                    assert!(pose.iter().all(|n| n.is_finite()));
                }
                let pose = camera(i, Route::River).unwrap();
                let t = (-pose[4] / 36.).clamp(0., 1.);
                assert!(pose[3] > 3.6 * t * t * (3. - 2. * t));
                let car = |frame| {
                    let pose = camera(frame, Route::Car).unwrap();
                    glam::Vec3::from_slice(&pose[2..]) - glam::Vec3::from_slice(&pose[5..])
                };
                let previous = car(if i == 1 { 24 } else { i - 1 });
                let eye = car(i);
                assert!(eye.x > 0. && eye.z > 0. && eye.length() > previous.length());
                assert!(eye.distance(previous) < 0.35 * previous.length());
                assert!(eye.normalize().dot(previous.normalize()) > 0.94);
            }
            assert_eq!(camera(6, Route::River).unwrap()[4], 0.);
            assert!(camera(12, Route::River).unwrap()[4] < 0.);
            assert!(camera(24, Route::River).unwrap()[4] > 0.);
            assert!(camera(12, Route::Sea).unwrap()[3] > 8.);
            assert!(camera(29, Route::Sea).unwrap()[3] < 1.);
            assert!(camera(6, Route::Ocean).unwrap()[3] < 2.);
            assert!(camera(12, Route::Ocean).unwrap()[3] > 20.);
            let far = camera(29, Route::Ocean).unwrap();
            assert!(far[2].hypot(far[4]) > 1000. && far[3] > 60.);
            let slope = camera(6, Route::Valley).unwrap();
            let shore = camera(12, Route::Valley).unwrap();
            assert!(slope[2] > 0. && shore[2] < 0. && shore[3] < slope[3]);
            assert!(camera(29, Route::Valley).unwrap()[3] > slope[3]);
            assert_eq!(camera(24, Route::ValleyBank), camera(24, Route::Valley));
            for i in [6, 12, 29] {
                let pose = camera(i, Route::ValleyBank).unwrap();
                assert!(pose[3] > 0. && pose[3] < 3.);
                assert_ne!(camera(i, Route::Valley), Some(pose));
            }
        }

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
