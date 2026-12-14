//! Metal Z-fighting regression. Optional arguments: fixed PNG, frame directory.
//! Red must cover cyan in the overlap on both sides. The middle pair is tied.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    check::run()
}

#[cfg(target_os = "macos")]
mod check {
    use luma_engine::Engine;
    use std::sync::mpsc;
    use wgpu::*;

    type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
    type Record = [f32; 16];
    const WIDTH: u32 = 512;
    const HEIGHT: u32 = 256;
    const FRAMES: usize = 32;
    const GAP: f32 = 0.0005;
    const RED: [f32; 3] = [1., 0.05, 0.025];
    const CYAN: [f32; 3] = [0.025, 0.83, 1.];

    // z denotes the visible face, not the box centre. Different thicknesses
    // reverse the centre-distance sort without reversing face depths.
    fn panel(id: f32, x: f32, y: f32, z: f32, thickness: f32, color: [f32; 3]) -> Record {
        let mut box_cmd = [0.; 16];
        box_cmd[0] = 1.;
        box_cmd[1] = id;
        box_cmd[2..8].copy_from_slice(&[x, y, z - thickness * 0.5, 5.8, 7., thickness]);
        box_cmd[9..12].copy_from_slice(&color);
        box_cmd[13] = 0.92;
        box_cmd
    }

    fn camera(t: f32) -> Record {
        let mut view = [0.; 16];
        view[0] = 6.;
        view[2..8].copy_from_slice(&[4. * t, 6., 56. + 1.5 * t, 0., 6., 0.]);
        view[14] = 12.;
        view
    }

    fn scene() -> [Record; 9] {
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[-0.35, 0.75, 1.]);
        sun[14] = 1.;
        [
            [0.; 16],
            sun,
            camera(-1.),
            panel(1., -7., 7., GAP, 0.1, RED),
            panel(2., -7., 5., 0., 0.5, CYAN),
            panel(3., 7., 5., 0., 0.1, CYAN),
            panel(4., 7., 7., GAP, 0.5, RED),
            panel(5., 0., 6., 0., 0.2, RED),
            panel(6., 0., 6., 0., 0.2, CYAN),
        ]
    }

    fn read(engine: &Engine, output: &Texture, staging: &Buffer) -> Result<Vec<u8>> {
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: staging,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(WIDTH * 4),
                    ..Default::default()
                },
            },
            output.size(),
        );
        engine.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        engine.device.poll(PollType::Wait)?;
        rx.recv()??;
        let pixels = slice.get_mapped_range().to_vec();
        staging.unmap();
        Ok(pixels)
    }

    // The top and bottom strips are exclusive to one panel each. Calibrate
    // per frame to account for exposure, sky colour and atmospheric haze.
    fn coverage(pixels: &[u8]) -> Result<[f64; 3]> {
        let chroma = |x: usize, y: usize| {
            let i = 4 * (y * WIDTH as usize + x);
            f64::from(pixels[i]) - f64::from(pixels[i + 2])
        };
        let threshold = |x: usize| -> Result<f64> {
            let strip = |y: usize| {
                let mut sum = 0.;
                for j in y - 5..y + 5 {
                    for i in x - 32..x + 32 {
                        sum += chroma(i, j);
                    }
                }
                sum / 640.
            };
            let (red, cyan) = (strip(52), strip(204));
            if red - cyan < 20. {
                return Err("The uncovered controls are not distinguishable".into());
            }
            Ok((red + cyan) * 0.5)
        };
        let fraction = |x: usize, cutoff: f64| {
            let mut red = 0;
            for j in 96..160 {
                for i in x - 32..x + 32 {
                    red += i32::from(chroma(i, j) > cutoff);
                }
            }
            f64::from(red) / 4096.
        };
        let (a, b) = (threshold(104)?, threshold(408)?);
        Ok([
            fraction(104, a),
            fraction(408, b),
            fraction(256, (a + b) * 0.5),
        ])
    }

    pub fn run() -> Result<()> {
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::METAL,
            ..Default::default()
        });
        let mut engine = pollster::block_on(Engine::new(&instance, None, WIDTH, HEIGHT))?;
        let output = engine.device.create_texture(&TextureDescriptor {
            label: Some("Depth check"),
            size: Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            dimension: TextureDimension::D2,
            format: engine.format,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let staging = engine.device.create_buffer(&BufferDescriptor {
            label: Some("Depth check readback"),
            size: u64::from(WIDTH * HEIGHT * 4),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let view = output.create_view(&Default::default());
        let dt = 1. / 60.;
        engine.render(&view, scene().as_flattened(), [0.; 4], dt)?;
        for _ in 1..32 {
            engine.render(&view, &[], [0.; 4], dt)?;
        }
        let mut minimum = [1.0_f64; 3];
        let sequence = std::env::args_os().nth(2).map(std::path::PathBuf::from);
        if let Some(dir) = &sequence {
            std::fs::create_dir_all(dir)?;
        }
        let mut tied_red = false;
        let mut failed = 0;
        for i in 0..FRAMES {
            let t = 2. * i as f32 / (FRAMES - 1) as f32 - 1.;
            engine.render(&view, &camera(t), [0.; 4], dt)?;
            let pixels = read(&engine, &output, &staging)?;
            if let Some(dir) = &sequence {
                image::save_buffer(
                    dir.join(format!("{i:03}.png")),
                    &pixels,
                    WIDTH,
                    HEIGHT,
                    image::ColorType::Rgba8,
                )?;
            }
            let [left, right, tie] = coverage(&pixels)?;
            // Either colour may win a true tie. Only require a stable winner.
            if i == 0 {
                tied_red = tie >= 0.5;
            }
            let stable = if tied_red { tie } else { 1. - tie };
            for (value, v) in minimum.iter_mut().zip([left, right, stable]) {
                *value = value.min(v);
            }
            if left.min(right).min(stable) < 0.99 {
                failed += 1;
            }
            if i == FRAMES / 2
                && let Some(path) = std::env::args_os().nth(1)
            {
                image::save_buffer(path, &pixels, WIDTH, HEIGHT, image::ColorType::Rgba8)?;
            }
        }
        let [left, right, tie] = minimum.map(|v| 100. * v);
        println!("Metal {WIDTH}×{HEIGHT} · 0.5 mm gap · camera z 54.5–57.5 m · {FRAMES} frames");
        println!(
            "Minimum front coverage · left {left:.2}% · right {right:.2}% · exact tie stability {tie:.2}% · failed frames {failed}/{FRAMES}"
        );
        if failed > 0 {
            return Err("Front layer or exact tie changed in the interior of a panel".into());
        }
        Ok(())
    }
}
