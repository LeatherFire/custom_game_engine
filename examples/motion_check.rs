//! cargo run --release --locked --example motion_check [-- [--near|--far] [frame.png [directory]]]
//! A synthetic, asset-independent fixture using the same frame packets as TS.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use luma_engine::Engine;
    use std::sync::mpsc;
    use wgpu::*;

    type Record = [f32; 16];
    const W: u32 = 512;
    const H: u32 = 320;
    const FOCAL: f32 = 504.;
    const FRAMES: usize = 80;
    const LAG: usize = 5;
    const DT: f32 = 1. / 60.;

    fn panel(id: u32, pos: [f32; 3], size: [f32; 3], color: [f32; 3]) -> Record {
        let mut p = [0.; 16];
        p[0] = 1.;
        p[1] = id as f32;
        p[2..5].copy_from_slice(&pos);
        p[5..8].copy_from_slice(&size);
        p[9..12].copy_from_slice(&color);
        p[13] = 0.95;
        p
    }

    // Moving both eye and target avoids changing perspective during the pan.
    fn movement_records(frame: usize, eye_z: f32, slat_ppm: f32, distance: f32) -> [Record; 2] {
        let x = 0.4 * frame as f32 / slat_ppm;
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[x, 0., eye_z, x, 0., 0.]);
        camera[14] = (2. * (0.5 * H as f32 / FOCAL).atan()).to_degrees();
        // A thin, independently moving red card in front of unstriped plaster.
        // Its left edge moves three pixels per frame *relative to the screen*.
        let pixel = distance / FOCAL;
        let left = 104. + 3. * frame as f32;
        let mut card = panel(
            2,
            [
                x + pixel * (left + 22. - 256.),
                -80. * pixel,
                eye_z - distance - 0.001,
            ],
            [44. * pixel, 72. * pixel, 0.002],
            [0.96, 0.03, 0.05],
        );
        if frame != 0 {
            card[0] = 7.;
        }
        [camera, card]
    }

    // --near puts the card just 6 cm from the wall, inside the TAA depth
    // tolerance. --far separates all three layers while keeping their framing.
    let mut args = std::env::args_os().skip(1).peekable();
    let far = args.next_if(|s| s == "--far").is_some();
    let (eye_z, slat_depth, distance) = if far {
        // The 10 m gap puts the slat shadows below the card measurement strip.
        (20., 10., 8.)
    } else if args.next_if(|s| s == "--near").is_some() {
        (4., 3.9375, 3.94)
    } else {
        (4., 3.9375, 1.5)
    };
    // Keep the same 1.25 px slats and 0.4 px/frame motion at both depths.
    let slat_ppm = FOCAL / slat_depth;
    let movement = |frame| movement_records(frame, eye_z, slat_ppm, distance);
    let still = args.next();
    let sequence = args.next().map(std::path::PathBuf::from);
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, W, H))?;
    // Remove wind variation and probe refreshes while measuring reconstruction.
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    let size = Extent3d {
        width: W,
        height: H,
        depth_or_array_layers: 1,
    };
    let output = engine.device.create_texture(&TextureDescriptor {
        label: Some("Motion check"),
        size,
        format: engine.format,
        dimension: TextureDimension::D2,
        mip_level_count: 1,
        sample_count: 1,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = output.create_view(&Default::default());
    let staging = engine.device.create_buffer(&BufferDescriptor {
        label: Some("Motion check readback"),
        size: u64::from(W * H * 4),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut sun = [0.; 16];
    sun[0] = 4.;
    sun[2..5].copy_from_slice(&[0., 0.9, 1.]);
    sun[14] = 1.;
    let mut setup = vec![
        [0.; 16],
        sun,
        panel(
            1,
            [0., 0., -0.02],
            [1.5 * eye_z, 0.75 * eye_z, 0.04],
            [0.8; 3],
        ),
    ];
    for i in 0..100 {
        let x = (i as f32 - 48.) * 5.25 / slat_ppm;
        setup.push(panel(
            i + 3,
            [x, 80. / slat_ppm, eye_z - slat_depth - 0.002],
            [1.25 / slat_ppm, 128. / slat_ppm, 0.004],
            [0.08; 3],
        ));
    }
    setup.extend(movement(0));
    engine.render(&view, setup.as_flattened(), [0.; 4], DT)?;
    for _ in 1..32 {
        engine.render(&view, &[], [0.; 4], DT)?;
    }

    let mut profiles = [[0_f64; W as usize]; LAG];
    if let Some(dir) = &sequence {
        std::fs::create_dir_all(dir)?;
    }
    let (mut difference, mut variance, mut trail, mut signal) = (0., 0., 0., 0.);
    let (mut edge_red, mut edge_abs) = (0., 0.);
    for frame in 1..=FRAMES + LAG {
        engine.render(&view, movement(frame).as_flattened(), [0.; 4], DT)?;
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &staging,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(W * 4),
                    ..Default::default()
                },
            },
            size,
        );
        engine.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        let slice = staging.slice(..);
        slice.map_async(MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        engine.device.poll(PollType::Wait)?;
        rx.recv()??;
        let bytes = slice.get_mapped_range();
        if let Some(dir) = &sequence {
            image::save_buffer(
                dir.join(format!("{:03}.png", frame - 1)),
                &bytes,
                W,
                H,
                image::ColorType::Rgba8,
            )?;
        }
        let pixel = |x: usize, y: usize| {
            let offset = (y * W as usize + x) * 4;
            std::array::from_fn::<_, 3, _>(|i| f64::from(bytes[offset + i]))
        };
        let profile = std::array::from_fn::<_, { W as usize }, _>(|x| {
            (48..112)
                .map(|y| {
                    let [r, g, b] = pixel(x, y);
                    (r + 2. * g + b) / 4.
                })
                .sum::<f64>()
                / 64.
        });
        let old = &mut profiles[frame % LAG];
        if frame > LAG {
            // The same point lands exactly two pixels left after five frames.
            // No fractional readback filtering, which would conceal shimmer.
            let window = 88..424;
            let mean = profile[window.clone()].iter().sum::<f64>() / window.len() as f64;
            for x in window {
                difference += (profile[x] - old[x + 2]).powi(2);
                variance += (profile[x] - mean).powi(2);
            }
            let left = 104 + frame * 3;
            let red = |x| {
                (220..260)
                    .map(|y| {
                        let [r, g, b] = pixel(x, y);
                        r - (g + b) * 0.5
                    })
                    .sum::<f64>()
                    / 40.
            };
            // Compare the first newly revealed column with distant plaster.
            // Bound absolute error too so a cyan fringe cannot fake success.
            let wall = red(left - 16);
            let edge = red(left - 1) - wall;
            edge_red += edge.max(0.);
            edge_abs += edge.abs();
            // Retain the original measurement two and three pixels behind.
            trail += (0.5 * (red(left - 2) + red(left - 3)) - wall).max(0.);
            signal += red(left + 22) - wall;
        }
        *old = profile;
        if frame == 40
            && let Some(path) = &still
        {
            image::save_buffer(path, &bytes, W, H, image::ColorType::Rgba8)?;
        }
        drop(bytes);
        staging.unmap();
    }
    let samples = (336 * FRAMES) as f64;
    let shimmer = (difference / samples).sqrt();
    let contrast = (variance / samples).sqrt();
    let red = signal / FRAMES as f64;
    println!(
        "Slats /255 · registered RMS change {shimmer:.3} · spatial RMS contrast {contrast:.3}"
    );
    println!(
        "Card /255 · excess red behind edge {:.3} · red contrast {red:.3}",
        trail / FRAMES as f64
    );
    println!(
        "First column /255 · excess red {:.3} · absolute red difference {:.3} · card depth {distance:.2} m",
        edge_red / FRAMES as f64,
        edge_abs / FRAMES as f64
    );
    if edge_red > signal * 0.02 || edge_abs > signal * 0.15 {
        return Err("Check residual colour at the moving silhouette".into());
    }
    if contrast < 32. || red < 130. {
        return Err("Insufficient slat or card contrast".into());
    }
    if shimmer > contrast * 0.35 || trail > signal * 0.02 {
        return Err("Check slat stability and disocclusion behind the moving card".into());
    }
    Ok(())
}
