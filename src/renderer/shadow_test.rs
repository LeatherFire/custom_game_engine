//! Compare native depth values directly, before lighting and temporal filtering.
use super::MAP_SIZE;
use crate::{Engine, script::Script};
use wgpu::*;

fn read_middle(engine: &Engine) -> Result<Vec<u8>, PollError> {
    let size = Extent3d {
        width: MAP_SIZE,
        height: MAP_SIZE,
        depth_or_array_layers: 1,
    };
    let staging = engine.device.create_buffer(&BufferDescriptor {
        label: Some("Middle shadow readback"),
        size: u64::from(MAP_SIZE * MAP_SIZE * 4),
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = engine.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        TexelCopyTextureInfo {
            origin: Origin3d { x: 0, y: 0, z: 1 },
            aspect: TextureAspect::DepthOnly,
            ..engine.renderer.shadows[1].texture().as_image_copy()
        },
        TexelCopyBufferInfo {
            buffer: &staging,
            layout: TexelCopyBufferLayout {
                bytes_per_row: Some(MAP_SIZE * 4),
                ..Default::default()
            },
        },
        size,
    );
    engine.queue.submit([encoder.finish()]);
    staging
        .slice(..)
        .map_async(MapMode::Read, |res| res.unwrap());
    engine.device.poll(PollType::Wait)?;
    let pixels = staging.slice(..).get_mapped_range().to_vec();
    staging.unmap();
    Ok(pixels)
}

fn sun(angle: f32) -> [f32; 16] {
    let mut cmd = [0.; 16];
    cmd[0] = 4.;
    cmd[2..5].copy_from_slice(&[angle.sin(), 0.72, angle.cos()]);
    cmd[14] = 1.;
    cmd
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn deferred_middle_depth_matches_full_forest() -> Result<(), Box<dyn std::error::Error>> {
    const DT: f32 = 1. / 60.;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 160, 90))?;
    let view = engine
        .device
        .create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d {
                width: 160,
                height: 90,
                depth_or_array_layers: 1,
            },
            dimension: TextureDimension::D2,
            format: engine.format,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default());
    let mut scene = Script::with_scene(3)?.frame(DT, 0., [0.; 4])?;
    scene.extend(sun(-0.66));
    engine.render(&view, &scene, [0.; 4], DT)?;
    assert!(!engine.renderer.middle_incomplete);
    // A small turn leaves reflections asleep. Stopping forces the pending capture.
    engine.render(&view, &sun(-0.6555), [0.; 4], DT)?;
    assert!(engine.renderer.middle_incomplete);
    let outside = read_middle(&engine)?;
    engine.render(&view, &[], [0.; 4], DT)?;
    assert!(!engine.renderer.middle_incomplete);
    let completed = read_middle(&engine)?;
    assert!(
        outside != completed,
        "expected previously omitted shadow casters"
    );
    drop(outside);
    // Force a fresh depth pass with the same projection and casters.
    engine.game.dirty = true;
    engine.render(&view, &[], [0.; 4], DT)?;
    assert!(!engine.renderer.middle_incomplete);
    let reference = read_middle(&engine)?;
    let differences = completed
        .chunks_exact(4)
        .zip(reference.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(
        differences, 0,
        "middle depth differed from a fresh shadow map"
    );
    Ok(())
}
