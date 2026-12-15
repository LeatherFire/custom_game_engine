//! Pipe raw Metal frames to an encoder. See reference/README.md.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This example requires macOS.");
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use glam::Vec3;
    use luma_engine::{Engine, script::Script};
    use std::{io::Write, sync::mpsc};
    use wgpu::*;

    const DT: f32 = 1. / 60.;

    let scene = match std::env::args().nth(1).as_deref() {
        None => 7,
        Some("--chrome") => 6,
        Some("--hall") => 9,
        Some("--atelier") => 10,
        Some("--atelier-detail") => 11,
        Some("--physics") => 18,
        Some("--flight") => 19,
        _ => {
            return Err(
                "Expected --chrome, --hall, --atelier, --atelier-detail, --physics, --flight or no arguments"
                    .into(),
            );
        }
    };
    let frames = if scene == 19 { 360 } else { 300 };
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 1920, 1080))?;
    let size = Extent3d {
        width: 1920,
        height: 1080,
        depth_or_array_layers: 1,
    };
    let output = engine.device.create_texture(&TextureDescriptor {
        label: Some("Cinematic capture"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: engine.format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = output.create_view(&Default::default());
    let staging = engine.device.create_buffer(&BufferDescriptor {
        label: Some("RGBA readback"),
        size: u64::from(4 * size.width * size.height),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut script = Script::with_scene(scene)?;
    let initial = script.frame(DT, 0., [0.; 4])?;
    let hall = scene == 9;
    let realtime = matches!(scene, 18 | 19);
    let fixed_sun = matches!(scene, 6 | 10 | 11 | 18 | 19);
    // Paths begin after any translation residuals. The selected timelapse
    // camera paths use compact records. Physics and flight use their authored cameras.
    fn command(mut data: &[f32], op: f32) -> Option<&[f32]> {
        while let Some((header, rest)) = data.split_at_checked(16) {
            if header[0] == op {
                return Some(header);
            }
            let extra = match header[0] as u32 {
                22 => 6,
                17 | 18 | 19 | 21 | 23 => 3,
                _ => 0,
            };
            data = rest.get(extra + header[15] as usize..)?;
        }
        None
    }
    let angles = |data: &[f32]| {
        let sun = command(data, 4.).expect("Scene sunlight");
        let dir = Vec3::from_slice(&sun[2..5]).normalize();
        (dir.x.atan2(dir.z), dir.y.asin())
    };
    let (az0, el0) = angles(&initial);
    let (az1, el1) = if fixed_sun {
        (az0, el0)
    } else if hall {
        (az0 - 0.12, el0 - 0.11)
    } else {
        angles(&Script::with_scene(8)?.frame(DT, 0., [0.; 4])?)
    };
    let camera = command(&initial, 6.)
        .or_else(|| command(&initial, 22.))
        .ok_or("Missing camera")?;
    let eye = Vec3::from_slice(&camera[2..5]);
    let target = Vec3::from_slice(&camera[5..8]);
    // Keep the whole bench in focus for the close-up material comparison.
    engine.set_depth_of_field(hall || scene == 10);
    // Let exposure settle before releasing the objects, then record each actual tick.
    let warmup_dt = if realtime { 0. } else { DT };
    engine.render(&view, &initial, [0.; 4], warmup_dt)?;
    for _ in 1..32 {
        engine.render(&view, &[], [0.; 4], warmup_dt)?;
    }

    let mut stream = std::io::stdout().lock();
    for i in 0..frames {
        let t = i as f32 / (frames - 1) as f32;
        let u = (t / 0.92).min(1.);
        let blend = u * u * (3. - 2. * u);
        let az = az0 + (az1 - az0) * blend;
        let el = el0 + (el1 - el0) * blend;
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[az.sin() * el.cos(), el.sin(), az.cos() * el.cos()]);
        sun[14] = 1.;
        if fixed_sun && !realtime {
            // Slide past the spheres without changing their material, the
            // sun or the focus point used by the local reflection capture.
            let k = t * t * (3. - 2. * t);
            let pos = if scene == 6 {
                // Orbit the chrome sphere. Keep the capture centre fixed
                // while the colonnade moves through its reflection.
                let orbit = glam::Quat::from_rotation_y(0.415 * k);
                target + orbit * (eye - target).lerp(Vec3::new(0., 0.92, 5.52), k)
            } else if scene == 11 {
                eye.lerp(Vec3::new(1.22, 1.68, 1.92), k) + Vec3::Y * (0.84 * k * (1. - k))
            } else {
                eye.lerp(Vec3::new(-0.94, 1.94, 3.54), k) + Vec3::Z * (0.95 * k * (1. - k))
            };
            let mut shot = [0.; 16];
            shot.copy_from_slice(camera);
            shot[2..5].copy_from_slice(&pos.to_array());
            engine.render(&view, &shot, [0.; 4], DT)?;
        } else if hall {
            // Dolly towards the sculpture, gradually centering the jade
            // sphere. The camera target doubles as the focus distance.
            let k = t * t * (3. - 2. * t);
            let pos = eye.lerp(Vec3::new(0.42, 2.08, 3.81), k) + Vec3::X * (1.6 * k * (1. - k));
            let aim = target.lerp(Vec3::new(0., 1.986, 0.), k);
            let mut shot = [sun, [0.; 16]];
            shot[1].copy_from_slice(camera);
            shot[1][2..5].copy_from_slice(&pos.to_array());
            shot[1][5..8].copy_from_slice(&aim.to_array());
            engine.render(&view, shot.as_flattened(), [0.; 4], DT)?;
        } else if !realtime {
            // Regenerate the full sky when fast-forwarding the wind.
            engine.set_sky_time(t * 50.);
            engine.render(&view, &sun, [0.; 4], DT)?;
        }
        let packet = if scene == 19 {
            script.frame(DT, i as f32 * DT, [0.; 4])?
        } else {
            Vec::new()
        };
        engine.render(&view, &packet, [0.; 4], DT)?;
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &staging,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(4 * size.width),
                    ..Default::default()
                },
            },
            size,
        );
        engine.queue.submit([encoder.finish()]);
        let (sender, receiver) = mpsc::channel();
        let slice = staging.slice(..);
        slice.map_async(MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        engine.device.poll(PollType::Wait)?;
        receiver.recv()??;
        stream.write_all(&slice.get_mapped_range())?;
        staging.unmap();
    }
    Ok(())
}
