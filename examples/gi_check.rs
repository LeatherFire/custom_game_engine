//! Headless regression for indirect transport from a surface behind the camera.
//! Run with cargo run --release --locked --example gi_check.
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
    const PATCH: u32 = 64;
    const OPEN: f32 = 12.;

    fn panel(op: f32, id: f32, pos: [f32; 3], size: [f32; 3], color: [f32; 3]) -> Record {
        let mut record = [0.; 16];
        record[0] = op;
        record[1] = id;
        record[2..5].copy_from_slice(&pos);
        record[5..8].copy_from_slice(&size);
        record[9..12].copy_from_slice(&color);
        record[13] = 0.95;
        record
    }

    fn shutter(op: f32, z: f32) -> Record {
        panel(op, 3., [-1.35, 1.65, z], [0.30, 3.30, 5.50], [0.48; 3])
    }

    // The camera sees only the shaded face of a neutral receiver at x=0.
    // The source at x=-3 stays sunlit even behind the closed shutter:
    // the ray rises 2.4 * 1.5 = 3.6 m before it reaches the 3.3 m shutter.
    fn scene(color: [f32; 3]) -> [Record; 6] {
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[1., 2.4, 0.3]);
        sun[14] = 1.;
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[-0.8, 1.1, 0., 0., 1.1, 0.]);
        camera[14] = 32.;
        [
            [0.; 16],
            sun,
            camera,
            panel(1., 1., [0.2, 1.5, 0.], [0.4, 3., 5.], [0.77; 3]),
            panel(1., 2., [-3.2, 1.5, 0.], [0.4, 3., 4.], color),
            shutter(1., OPEN),
        ]
    }

    // Read the 64x64 center patch after settling. Normalizing the color
    // reduces sensitivity to automatic exposure.
    fn redness(engine: &mut Engine, output: &Texture, packet: &[f32]) -> Result<f64> {
        // Compare both reflectors at the same wind phase.
        engine.set_sky_time(0.);
        let view = output.create_view(&Default::default());
        for frame in 0..64 {
            engine.render(
                &view,
                if frame == 0 { packet } else { &[] },
                [0.; 4],
                1. / 60.,
            )?;
        }
        let staging = engine.device.create_buffer(&BufferDescriptor {
            label: Some("GI check patch"),
            size: u64::from(PATCH * PATCH * 4),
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
                buffer: &staging,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(PATCH * 4),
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
        let slice = staging.slice(..);
        slice.map_async(MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        engine.device.poll(PollType::Wait)?;
        rx.recv()??;
        let mut rgb = [0.; 3];
        for pixel in slice.get_mapped_range().chunks_exact(4) {
            for i in 0..3 {
                rgb[i] += f64::from(pixel[i]);
            }
        }
        staging.unmap();
        let [r, g, b] = rgb;
        if r + g + b < f64::from(PATCH * PATCH) {
            return Err("Receiver was black".into());
        }
        Ok((r - (g + b) * 0.5) / (r + g + b))
    }

    pub fn run() -> Result<()> {
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::METAL,
            ..Default::default()
        });
        let mut engine = pollster::block_on(Engine::new(&instance, None, SIZE, SIZE))?;
        let output = engine.device.create_texture(&TextureDescriptor {
            label: Some("GI check"),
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

        // Nearly equal linear luminance, distinct chromaticity.
        let neutral = scene([0.476; 3]);
        let red = scene([0.95, 0.055, 0.055]);
        engine.set_probe_gi(false);
        let control = redness(&mut engine, &output, red.as_flattened())?
            - redness(&mut engine, &output, neutral.as_flattened())?;
        engine.set_probe_gi(true);
        let mut cycle = |source: &[Record]| -> Result<[f64; 3]> {
            Ok([
                redness(&mut engine, &output, source.as_flattened())?,
                redness(&mut engine, &output, &shutter(7., 0.))?,
                redness(&mut engine, &output, &shutter(7., OPEN))?,
            ])
        };
        let gray = cycle(&neutral)?;
        let color = cycle(&red)?;
        let [open, closed, restored] = std::array::from_fn(|i| color[i] - gray[i]);
        println!(
            "Red minus neutral · SSGI {control:.5} · hybrid {open:.5} · blocked {closed:.5} · reopened {restored:.5}"
        );
        // Allow a little readback noise but require a positive signal well above it.
        // Closing the shutter must suppress at least 75% of that signal.
        if control.abs() > 0.001 || open < 0.005 {
            return Err("Off-screen color transfer did not exceed the screen-space control".into());
        }
        if closed.abs() > open * 0.25 || (restored - open).abs() > open * 0.20 {
            return Err(
                "Moving the opaque shutter did not block and restore indirect light".into(),
            );
        }
        Ok(())
    }
}
