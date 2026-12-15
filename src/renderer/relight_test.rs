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
    assert!(first[6] * 44 + 16 <= first[7] && first[7] <= 64 * 1024 * 1024);

    // Edit the tint without replacing the material. Compare the actual
    // 4 million voxel winners against a replay forced to rasterize everything.
    let edit = |engine: &mut Engine| {
        for (_, object) in engine.game.world.query_mut::<&mut super::Object>() {
            if matches!(&object.shape,super::Shape::Model(path) if path.ends_with("/stone.glb")) {
                object.color = glam::Vec3::X;
            }
        }
        engine.game.dirty = true;
    };
    let before = read_cells(&engine)?;
    edit(&mut engine);
    let work = step(&mut engine, &[])?;
    assert_eq!((work[0], work[1], work[4], work[5]), (0, 1, 1, 1));
    let edited = read_cells(&engine)?;
    assert!(before != edited, "edit did not affect any voxel");
    let release = engine.renderer.probes.delay_patch();
    let waiting = step(&mut engine, &[])?;
    assert_eq!((waiting[4], waiting[5]), (0, 1));
    assert!(engine.renderer.probes.patch().is_some());
    let pending = read_cells(&engine)?;
    release();
    let after = step(&mut engine, &[])?;
    assert!(engine.renderer.probes.patch().is_none());
    assert_eq!((after[4], after[5], after[6]), (0, 1, first[6]));
    let retained = read_cells(&engine)?;

    engine.set_sky_time(0.);
    let reload = step(&mut engine, &packet)?;
    assert_eq!((reload[0], reload[5], reload[7]), (1, 0, 0));
    for _ in 0..2 {
        step(&mut engine, &[])?;
    }
    edit(&mut engine);
    for (i, actual) in [edited, pending, retained].iter().enumerate() {
        engine.renderer.probes.begin_frame(&engine.device, true);
        let work = step(&mut engine, &[])?;
        assert_eq!(work[5], 0);
        let expected = read_cells(&engine)?;
        let mut coverage = 0;
        let mut color = 0;
        for (a, b) in actual.iter().zip(expected.iter()) {
            coverage += usize::from((*a == 0) != (*b == 0));
            color += usize::from(a != b);
        }
        eprintln!(
            "H08 edit +{i}: occupancy mismatches {coverage}, packed differences {color} / {}",
            expected.len()
        );
        assert_eq!(coverage, 0);
        // Fragment and compute lighting can round a few packed RGB values differently.
        assert!(color < expected.len() / 1000);
    }
    Ok(())
}

fn read_cells(engine: &Engine) -> Result<Vec<u32>, Box<dyn std::error::Error>> {
    let source = engine.renderer.probes.test_cells();
    let staging = engine.device.create_buffer(&BufferDescriptor {
        label: Some("GI cell test"),
        size: source.size(),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = engine.device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(source, 0, &staging, 0, source.size());
    engine.queue.submit([encoder.finish()]);
    let slice = staging.slice(..);
    slice.map_async(MapMode::Read, |result| result.unwrap());
    engine.device.poll(PollType::Wait)?;
    let result = bytemuck::cast_slice(&slice.get_mapped_range()).to_vec();
    staging.unmap();
    Ok(result)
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

// Exercise real raster coverage at a diagonal boundary, including a return
// before the delayed receipt. Use a static camera host, without character AI.
#[test]
#[ignore = "requires Metal and npm run build"]
fn camera_crossing_and_late_receipt() -> Result<(), Box<dyn std::error::Error>> {
    const DT: f32 = 1. / 60.;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 1920, 1080))?;
    let output = engine.device.create_texture(&TextureDescriptor {
        label: Some("H08 crossing"),
        size: Extent3d {
            width: 1920,
            height: 1080,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: engine.format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = output.create_view(&Default::default());
    let staging = engine.device.create_buffer(&BufferDescriptor {
        label: Some("H08 comparison"),
        size: u64::from(output.width() * output.height() * 4),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let packet = Script::with_scene(3)?.frame(DT, 0., [0.; 4])?;
    let tick = |engine: &mut Engine, packet: &[f32]| -> Result<_, Box<dyn std::error::Error>> {
        engine.render(&view, packet, [0.; 4], DT)?;
        engine.device.poll(PollType::Wait)?;
        Ok(engine.gi_work())
    };
    let mut replay = |cache: bool| -> Result<_, Box<dyn std::error::Error>> {
        engine.set_sky_time(0.);
        tick(&mut engine, &packet)?;
        for _ in 0..6 {
            engine.game.dirty = true;
            tick(&mut engine, &[])?;
        }
        assert!(engine.renderer.probes.can_relight());
        let start = engine.game.camera;
        // Neither the mesh list nor the sun is changed by the test.
        let delta = glam::Vec3::new(0.8, 0., -0.8);
        engine.game.camera.focus += delta;
        engine.game.camera.eye += delta;
        if !cache {
            engine.renderer.probes.begin_frame(&engine.device, true);
        }
        let step = tick(&mut engine, &[])?;
        assert_eq!((step[0], step[5]), (1, u64::from(cache)));
        let data = read_cells(&engine)?;
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &staging,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(output.width() * 4),
                    ..Default::default()
                },
            },
            output.size(),
        );
        engine.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        slice.map_async(MapMode::Read, |result| result.unwrap());
        engine.device.poll(PollType::Wait)?;
        let image = slice.get_mapped_range().to_vec();
        staging.unmap();
        if cache {
            let release = engine.renderer.probes.delay_patch();
            engine.game.camera = start;
            let returned = tick(&mut engine, &[])?;
            assert_eq!((returned[0], returned[4], returned[5]), (1, 0, 0));
            release();
            engine.game.dirty = true;
            assert_eq!(tick(&mut engine, &[])?[5], 0, "old receipt was accepted");
            // A large teleport cannot slide or reuse the previous projection.
            engine.game.camera.focus.x += 20.;
            engine.game.camera.eye.x += 20.;
            let jumped = tick(&mut engine, &[])?;
            assert_eq!((jumped[0], jumped[4], jumped[5]), (1, 0, 0));
        }
        Ok((data, image))
    };
    let (full, reference) = replay(false)?;
    let (actual, result) = replay(true)?;
    let mut peak = 0;
    let mut total = 0u64;
    for (a, b) in reference.chunks_exact(4).zip(result.chunks_exact(4)) {
        for i in 0..3 {
            let diff = a[i].abs_diff(b[i]);
            peak = peak.max(diff);
            total += u64::from(diff);
        }
    }
    let mean = total as f64 / f64::from(3 * output.width() * output.height());
    eprintln!("H08 diagonal 1080p: mean RGB {mean:.8}/255, peak {peak}/255");
    assert!(mean < 0.02);
    let changed = full.iter().zip(&actual).filter(|(a, b)| a != b).count();
    let occupied = full.iter().filter(|n| **n != 0).count();
    let coverage = full
        .iter()
        .zip(&actual)
        .filter(|(a, b)| (**a == 0) != (**b == 0))
        .count();
    eprintln!(
        "H08 diagonal: {coverage} occupancy mismatches / {occupied} occupied, {changed} packed differences / {}",
        actual.len()
    );
    // Independent rasterizations can round shared edges to adjacent pixels.
    assert!(occupied > 1000 && coverage * 1000 < occupied && changed * 100 < occupied);
    Ok(())
}
