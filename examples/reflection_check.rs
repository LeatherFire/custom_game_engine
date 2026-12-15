//! Run with cargo run --release --locked --example reflection_check.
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
    const SIZE: u32 = 256;
    const PATCH: u32 = 32;
    const STRIDE: u32 = COPY_BYTES_PER_ROW_ALIGNMENT;

    fn wall(x: f32) -> Record {
        let mut panel = [0.; 16];
        panel[0] = 7.; // Move object 2 without resetting the scene.
        panel[1] = 2.;
        panel[2..8].copy_from_slice(&[x, 1.4, 3.15, 3.6, 3.6, 0.2]);
        panel
    }

    // The camera faces -Z. The entire colored panel is behind the eye,
    // outside the depth buffer. Full metal removes diffuse color transfer.
    fn scene(color: [f32; 3]) -> [Record; 5] {
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[0.2, 1.4, -1.]);
        sun[14] = 1.;
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[0., 1.4, 2.15, 0., 1.4, 0.]);
        camera[14] = 40.;
        let mut sphere = [0.; 16];
        sphere[0] = 2.;
        sphere[1] = 1.;
        sphere[2..8].copy_from_slice(&[0., 1.4, 0., 1.3, 1.3, 1.3]);
        sphere[9..13].fill(1.);
        sphere[13] = 0.06;
        let mut panel = wall(0.);
        panel[0] = 1.;
        panel[9..12].copy_from_slice(&color);
        panel[13] = 0.9;
        [[0.; 16], sun, camera, sphere, panel]
    }

    // Measure the red vs blue balance in the central 32 × 32 pixels.
    // Normalizing after summation reduces sensitivity to exposure changes.
    fn balance(engine: &mut Engine, output: &Texture, packet: &[f32]) -> Result<f64> {
        // Compare both panels at the same wind phase.
        engine.set_sky_time(0.);
        let view = output.create_view(&Default::default());
        for frame in 0..32 {
            let commands = if frame == 0 { packet } else { &[] };
            engine.render(&view, commands, [0.; 4], 1. / 60.)?;
            if frame == 0 && packet.len() == 16 && packet[0] == 7. {
                // The panel crosses from +Z to +X or back. Both its new
                // and vacated faces must update, the other four must survive.
                let [relit, drawn, ..] = engine.reflection_work();
                if relit != 0b111111 || drawn != 0b010001 {
                    return Err(
                        format!("Expected +X/+Z, got {drawn:06b} (relit {relit:06b})").into(),
                    );
                }
            }
        }
        let buffer = engine.device.create_buffer(&BufferDescriptor {
            label: Some("Reflection patch"),
            size: u64::from(STRIDE * PATCH),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        let offset = (SIZE - PATCH) / 2;
        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo {
                origin: Origin3d {
                    x: offset,
                    y: offset,
                    z: 0,
                },
                ..output.as_image_copy()
            },
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(STRIDE),
                    ..Default::default()
                },
            },
            Extent3d {
                width: PATCH,
                height: PATCH,
                depth_or_array_layers: 1,
            },
        );
        engine.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        let slice = buffer.slice(..);
        slice.map_async(MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        engine.device.poll(PollType::Wait)?;
        rx.recv()??;
        let mut rgb = [0.; 3];
        for row in slice.get_mapped_range().chunks_exact(STRIDE as usize) {
            for pixel in row.chunks_exact(4).take(PATCH as usize) {
                for i in 0..3 {
                    rgb[i] += f64::from(pixel[i]);
                }
            }
        }
        buffer.unmap();
        let [r, g, b] = rgb;
        if r + g + b < f64::from(PATCH * PATCH) {
            return Err("Reflection patch was black".into());
        }
        Ok((r - b) / (r + g + b))
    }

    pub fn run() -> Result<()> {
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::METAL,
            ..Default::default()
        });
        let mut engine = pollster::block_on(Engine::new(&instance, None, SIZE, SIZE))?;
        let output = engine.device.create_texture(&TextureDescriptor {
            label: Some("Reflection check"),
            size: Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: 1,
            },
            dimension: TextureDimension::D2,
            format: engine.format,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });

        let red = scene([0.95, 0.055, 0.055]);
        let blue = scene([0.055, 0.055, 0.95]);
        engine.set_local_reflections(false);
        let control = balance(&mut engine, &output, red.as_flattened())?
            - balance(&mut engine, &output, blue.as_flattened())?;

        engine.set_local_reflections(true);
        let mut cycle = |source: &[Record]| -> Result<[f64; 3]> {
            Ok([
                balance(&mut engine, &output, source.as_flattened())?,
                balance(&mut engine, &output, &wall(5.2))?,
                balance(&mut engine, &output, &wall(0.))?,
            ])
        };
        let warm = cycle(&red)?;
        let cool = cycle(&blue)?;
        let [center, aside, restored] = std::array::from_fn(|i| warm[i] - cool[i]);
        println!(
            "Reflected red minus blue · screen control {control:.5} · local {center:.5} · aside {aside:.5} · restored {restored:.5}"
        );
        if control.abs() > 0.005 || center < 0.1 || warm[0] <= 0. || cool[0] >= 0. {
            return Err("Metal sphere did not reflect the off-camera panel colors".into());
        }
        if aside.abs() > 0.25 * center || (restored - center).abs() > 0.1 * center {
            return Err("Reflection did not track the moving panel".into());
        }
        Ok(())
    }
}
