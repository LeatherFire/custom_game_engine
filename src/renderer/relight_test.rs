//! Opt-in Metal regression. Needs the TypeScript bundle and forest assets.
use crate::{Engine, script::Script};
use wgpu::*;

#[test]
#[ignore = "requires Metal and npm run build"]
fn retained_forest_tracks_moving_light() -> Result<(), Box<dyn std::error::Error>> {
    const DT: f32 = 1. / 60.;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 320, 180))?;
    let size = Extent3d {
        width: 320,
        height: 180,
        depth_or_array_layers: 1,
    };
    let output = engine.device.create_texture(&TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: engine.format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = output.create_view(&Default::default());
    let scene = Script::with_scene(3)?.frame(DT, 0., [0.; 4])?;
    let mut run = |reuse: bool| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let frame_bytes = u64::from(size.width * size.height * 4);
        let staging = engine.device.create_buffer(&BufferDescriptor {
            label: None,
            size: frame_bytes * 8,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut elapsed = 0.;
        engine.set_sky_time(0.);
        engine.render(&view, &scene, [0.; 4], DT)?;
        assert!(!engine.renderer.probes.can_relight());
        for i in 1..=12 {
            // Each change is large enough to force a GI surface update.
            let t = -0.66 + i as f32 * 0.034;
            let mut sun = [0.; 16];
            sun[0] = 4.;
            sun[2..5].copy_from_slice(&[t.sin(), 0.72, t.cos()]);
            sun[14] = 1.;
            if !reuse {
                engine.renderer.probes.begin_frame(&engine.device, true);
            }
            let start = std::time::Instant::now();
            engine.render(&view, &sun, [0.; 4], DT)?;
            engine.device.poll(PollType::Wait)?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            if i == 4 && reuse {
                eprintln!("Frame with initial GI recording {ms:.3} ms");
            }
            if i >= 5 {
                assert_eq!(engine.renderer.probes.can_relight(), reuse);
                elapsed += ms;
                // Read back all eight frames outside the timed render interval.
                let mut encoder = engine.device.create_command_encoder(&Default::default());
                encoder.copy_texture_to_buffer(
                    output.as_image_copy(),
                    TexelCopyBufferInfo {
                        buffer: &staging,
                        layout: TexelCopyBufferLayout {
                            offset: (i - 5) as u64 * frame_bytes,
                            bytes_per_row: Some(size.width * 4),
                            ..Default::default()
                        },
                    },
                    size,
                );
                engine.queue.submit([encoder.finish()]);
                engine.device.poll(PollType::Wait)?;
            }
        }
        eprintln!(
            "Reuse {reuse} · mean CPU + GPU time over 8 frames {:.3} ms",
            elapsed / 8.
        );
        let slice = staging.slice(..);
        slice.map_async(MapMode::Read, |res| res.unwrap());
        engine.device.poll(PollType::Wait)?;
        let image = slice.get_mapped_range().to_vec();
        staging.unmap();
        Ok(image)
    };
    let full = run(false)?;
    let cached = run(true)?;
    let bytes = (size.width * size.height * 4) as usize;
    let mut maximum = 0f64;
    for (reference, result) in full.chunks_exact(bytes).zip(cached.chunks_exact(bytes)) {
        let diff = reference
            .chunks_exact(4)
            .zip(result.chunks_exact(4))
            .map(|(a, b)| (0..3).map(|i| u64::from(a[i].abs_diff(b[i]))).sum::<u64>())
            .sum::<u64>() as f64
            / f64::from(size.width * size.height * 3);
        maximum = maximum.max(diff);
    }
    eprintln!("Worst frame mean RGB difference {maximum:.6}/255");
    assert!(maximum < 0.02);
    // A new object must invalidate the previous list immediately.
    let mut cube = [0.; 16];
    cube[0] = 1.;
    cube[1] = 9999.;
    cube[5..8].fill(1.);
    engine.render(&view, &cube, [0.; 4], DT)?;
    assert!(!engine.renderer.probes.can_relight());
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn retained_walk_tracks_live_pose_static_edit_and_reload() -> Result<(), Box<dyn std::error::Error>>
{
    const DT: f32 = 1. / 60.;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 320, 180))?;
    let view = engine
        .device
        .create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d {
                width: 320,
                height: 180,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: engine.format,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default());
    let packet = Script::with_scene(21)?.frame(DT, 0., [0.; 4])?;
    let step = |engine: &mut Engine, data: &[f32]| -> Result<_, Box<dyn std::error::Error>> {
        engine.render(&view, data, [0.; 4], DT)?;
        engine.device.poll(PollType::Wait)?;
        Ok(engine.gi_work())
    };
    assert_eq!(step(&mut engine, &packet)?[0], 1);
    assert_eq!(step(&mut engine, &[])?[4], 1);
    let first = step(&mut engine, &[])?;
    assert!(first[2] > 0 && first[3] > 0 && first[5] == 1 && first[6] > 0);
    assert!(first[6] * 40 + 8 <= first[7] && first[7] <= 64 * 1024 * 1024);

    // The same GPU material bindings now receive different instance tints.
    for (_, object) in engine.game.world.query_mut::<&mut super::Object>() {
        if matches!(&object.shape, super::Shape::Model(path) if path.ends_with("/stone.glb")) {
            object.color = glam::Vec3::X;
        }
    }
    engine.game.dirty = true;
    let edit = step(&mut engine, &[])?;
    assert_eq!((edit[0], edit[1], edit[5]), (0, 1, 0));
    assert_eq!(step(&mut engine, &[])?[4], 1);
    let after = step(&mut engine, &[])?;
    assert_eq!((after[5], after[6]), (1, first[6])); // reset the reused allocation's count
    let reload = step(&mut engine, &packet)?;
    assert_eq!((reload[0], reload[5], reload[7]), (1, 0, 0));
    Ok(())
}

// Same pose, camera, lighting clock and grid at each sampled step. Rotate the
// three modes between runs. Keep all frames fully lit and wait only in this
// offscreen experiment. Timings are not live presentation measurements.
#[test]
#[ignore = "requires Metal and npm run build"]
fn isolate_probe_recording() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::Instant;
    const DT: f32 = 1. / 60.;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 1920, 1080))?;
    let view = engine
        .device
        .create_texture(&TextureDescriptor {
            label: Some("H09 offscreen"),
            size: Extent3d {
                width: 1920,
                height: 1080,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: engine.format,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default());
    let packet = Script::with_scene(21)?.frame(DT, 0., [0.; 4])?;
    let mut results = Vec::new();
    for run in 0..3 {
        engine.set_sky_time(0.);
        engine.render(&view, &packet, [0.; 4], DT)?;
        engine.device.poll(PollType::Wait)?;
        let mut origin = None;
        for frame in 1..=78 {
            let measure = frame >= 9 && frame % 3 == 0;
            let mode = (frame / 3 + run) % 3;
            if measure {
                assert!(engine.renderer.probes.can_relight());
                match mode {
                    // Invalidate the comparison key only. The camera, actual
                    // probe field, ray schedule and GPU allocation stay put.
                    1 => engine.renderer.gi_cache.forget_surfaces(),
                    // Reset only the receipt before begin_frame. The unchanged
                    // inputs satisfy the normal one-frame recording delay.
                    2 => engine.renderer.probes.begin_frame(&engine.device, true),
                    _ => (),
                }
            }
            let start = Instant::now();
            engine.render(&view, &[], [0.; 4], DT)?;
            engine.device.poll(PollType::Wait)?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            if measure {
                let [moved, _, fixed, live, record, reuse, ..] = engine.gi_work();
                assert_eq!(moved, 0);
                assert!(fixed > 0 && live > 0);
                assert_eq!((record, reuse), [(0, 1), (0, 0), (1, 0)][mode]);
                assert_eq!(engine.reflection_work()[3], 0);
                let camera = engine.game.camera;
                let grid = crate::probes::origin(camera.focus, true);
                assert_eq!(grid, *origin.get_or_insert(grid));
                results.push((run, frame, mode, ms, fixed, live));
            }
        }
    }
    for (run, frame, mode, ms, fixed, live) in results {
        let label = ["reuse", "full", "record"][mode];
        eprintln!("H09\t{run}\t{frame}\t{label}\t{ms:.6}\t{fixed}\t{live}");
    }
    Ok(())
}
