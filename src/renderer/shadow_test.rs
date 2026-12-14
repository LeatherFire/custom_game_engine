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
fn leaf_alpha_depth_matches_filtered_rgba() -> Result<(), Box<dyn std::error::Error>> {
    let (mut engine, view) = target()?;
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    engine.set_local_reflections(false);
    let scene = Script::with_scene(3)?.frame(1. / 60., 0., [0.; 4])?;
    engine.set_sky_time(1.25);
    engine.render(&view, &scene, [0.; 4], 0.)?;
    let optimized = read_middle(&engine)?;
    // Reuse the exact same meshes, UVs, camera, wind and sampler. Without
    // the extra binding the shadow draw samples the original RGBA texture.
    let mut count = 0;
    for mesh in engine.assets.meshes.values_mut().flatten() {
        if mesh.leaf_mask.take().is_some() {
            assert!(mesh.masked && mesh.thin_foliage);
            count += 1;
        }
    }
    assert!(count >= 4, "expected pine, grass, fern and flower masks");
    engine.game.dirty = true;
    engine.render(&view, &[], [0.; 4], 0.)?;
    assert!(optimized == read_middle(&engine)?, "leaf coverage changed");
    Ok(())
}

fn target() -> Result<(Engine, TextureView), Box<dyn std::error::Error>> {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let engine = pollster::block_on(Engine::new(&instance, None, 160, 90))?;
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
    Ok((engine, view))
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn deferred_middle_depth_matches_full_forest() -> Result<(), Box<dyn std::error::Error>> {
    const DT: f32 = 1. / 60.;
    let (mut engine, view) = target()?;
    // Compare identical caster positions across deferred frames.
    engine.set_wind(false);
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

#[test]
#[ignore = "requires Metal and the fern asset"]
fn wind_resumes_after_filling_a_static_center() -> Result<(), Box<dyn std::error::Error>> {
    let (mut engine, view) = target()?;
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    engine.set_local_reflections(false);
    // Only the middle map draws the fern. Only the near map needs the box.
    let mut rigid = [0.; 16];
    rigid[0..2].copy_from_slice(&[1., 1.]);
    rigid[5..8].fill(1.);
    rigid[13] = 1.;
    let path = "assets/nature/fern.glb";
    let mut fern = [0.; 16];
    fern[..3].copy_from_slice(&[5., 2., 10.]);
    fern[5..8].fill(2.);
    fern[9..14].fill(1.);
    fern[15] = path.len() as f32;
    let mut scene = [sun(0.), rigid, fern].as_flattened().to_vec();
    scene.extend(path.bytes().map(f32::from));
    engine.render(&view, &scene, [0.; 4], 0.)?;
    assert!(engine.renderer.middle_incomplete);
    assert_eq!(engine.renderer.windy_cascades, [false, true, false]);
    // Request the missing center without resetting the scene or advancing time.
    engine.renderer.fog.active = false;
    engine.render(&view, &[], [0.; 4], 0.)?;
    assert!(!engine.renderer.middle_incomplete);
    let paused = read_middle(&engine)?;
    engine.set_sky_time(1.25);
    engine.render(&view, &[], [0.; 4], 0.)?;
    let resumed = read_middle(&engine)?;
    assert!(
        paused != resumed,
        "the moving caster was lost during the fill"
    );
    engine.game.dirty = true;
    engine.render(&view, &[], [0.; 4], 0.)?;
    assert!(resumed == read_middle(&engine)?, "stale middle depth");
    engine.set_wind(false);
    engine.render(&view, &[], [0.; 4], 0.)?;
    assert_eq!(engine.renderer.windy_cascades, [false; 3]);
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn paused_wind_restores_shadows_outside_the_previous_view() -> Result<(), Box<dyn std::error::Error>>
{
    let (mut engine, view) = target()?;
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    engine.set_local_reflections(false);
    let dt = 1. / 60.;
    let scene = Script::with_scene(3)?.frame(dt, 0., [0.; 4])?;
    engine.render(&view, &scene, [0.; 4], dt)?;
    engine.render(&view, &[], [0.; 4], 0.)?;
    assert_eq!(engine.renderer.view_limited, [true; 3]);
    let partial = read_middle(&engine)?;
    // A stationary weather clock would normally leave shadow depths cached.
    engine.render(&view, &[], [0., 0., 0., std::f32::consts::PI], 0.)?;
    assert_eq!(engine.renderer.view_limited, [false; 3]);
    let restored = read_middle(&engine)?;
    assert!(partial != restored, "no offscreen shadow work was removed");
    engine.game.dirty = true;
    engine.render(&view, &[], [0.; 4], 0.)?;
    assert!(
        restored == read_middle(&engine)?,
        "stale depths after a camera turn"
    );
    Ok(())
}
