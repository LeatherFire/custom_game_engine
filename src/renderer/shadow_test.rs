//! Offscreen Metal regression tests for depth rendering and GPU timing.
mod animation;
mod cube;
mod local;
use crate::{Engine, script::Script};
use wgpu::*;

fn read_middle(engine: &Engine) -> Result<Vec<u8>, PollError> {
    read_depth(engine, engine.renderer.shadows[1].texture(), 1)
}

fn read_depth(engine: &Engine, texture: &Texture, layer: u32) -> Result<Vec<u8>, PollError> {
    read_layer(engine, texture, layer, TextureAspect::DepthOnly, 4)
}

fn read_layer(
    engine: &Engine,
    texture: &Texture,
    layer: u32,
    aspect: TextureAspect,
    bytes: u32,
) -> Result<Vec<u8>, PollError> {
    let size = Extent3d {
        width: texture.width(),
        height: texture.height(),
        depth_or_array_layers: 1,
    };
    let staging = engine.device.create_buffer(&BufferDescriptor {
        label: Some("Depth readback"),
        size: u64::from(size.width * size.height * bytes),
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = engine.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        TexelCopyTextureInfo {
            origin: Origin3d {
                x: 0,
                y: 0,
                z: layer,
            },
            aspect,
            ..texture.as_image_copy()
        },
        TexelCopyBufferInfo {
            buffer: &staging,
            layout: TexelCopyBufferLayout {
                bytes_per_row: Some(size.width * bytes),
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
    sized_target(160, 90)
}

fn sized_target(
    width: u32,
    height: u32,
) -> Result<(Engine, TextureView), Box<dyn std::error::Error>> {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let engine = pollster::block_on(Engine::new(&instance, None, width, height))?;
    let view = engine
        .device
        .create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d {
                width,
                height,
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
fn gpu_profile_tracks_mode_scene_and_resize() -> Result<(), Box<dyn std::error::Error>> {
    fn collect(engine: &mut Engine) -> Result<Vec<&'static str>, Box<dyn std::error::Error>> {
        engine.finish_gpu_profile()?;
        let report = engine.gpu_profile().expect("missing completed GPU frame");
        assert_eq!(report.frames, 1, "stale frames survived a reset");
        Ok(report.rows.into_iter().map(|row| row.label).collect())
    }

    let (mut engine, view) = target()?;
    assert!(!engine.gpu_profiling());
    engine.set_gpu_profiling(true);
    assert_eq!(engine.gpu_profiling(), engine.gpu_profiling_supported());
    assert!(engine.gpu_profile().is_none());
    if !engine.gpu_profiling() {
        return Ok(());
    }

    let ridge = Script::with_scene(12)?.frame(1. / 60., 0., [0.; 4])?;
    engine.render(&view, &ridge, [0.; 4], 0.)?;
    let normal = collect(&mut engine)?;
    assert!(normal.contains(&"Geometri (G-buffer)"));

    // Leave a normal frame pending when switching to the split G-buffer.
    engine.render(&view, &[], [0.; 4], 0.)?;
    engine.set_gpu_profile_detail(true);
    assert!(engine.gpu_profile().is_none());
    engine.render(&view, &[], [0.; 4], 0.)?;
    let detail = collect(&mut engine)?;
    assert!(!detail.contains(&"Geometri (G-buffer)"));
    for label in [
        "Opak yüzeyler",
        "Yapraklar ve maskeler",
        "Uzak ağaç ve geçiş",
    ] {
        assert!(
            !normal.contains(&label) && detail.contains(&label),
            "{label}"
        );
    }

    let main = Script::new()?.frame(1. / 60., 0., [0.; 4])?;
    engine.render(&view, &main, [0.; 4], 0.)?;
    let simple = collect(&mut engine)?;
    assert!(simple.contains(&"Opak yüzeyler"));
    assert!(!simple.contains(&"Uzak ağaç ve geçiş"));

    // The compact chrome scene leaves its outer cascade empty when
    // changing the sun. A clear-only pass must not invalidate the frame.
    let chrome = Script::with_scene(6)?.frame(1. / 60., 0., [0.; 4])?;
    engine.render(&view, &chrome, [0.; 4], 0.)?;
    engine.set_gpu_profile_detail(false);
    engine.render(&view, &sun(-0.65), [0.; 4], 0.)?;
    let moving = collect(&mut engine)?;
    assert!(moving.contains(&"Atmosfer"));
    assert!(!moving.contains(&"Uzak gölge"));

    engine.resize(320, 180);
    assert!(engine.gpu_profiling());
    assert!(engine.gpu_profile().is_none());
    engine.set_gpu_profiling(false);
    assert!(!engine.gpu_profiling());
    assert!(engine.gpu_profile().is_none());
    Ok(())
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
    for slot in [3, 13] {
        let (mut engine, view) = target()?;
        engine.set_dynamic_sky(false);
        engine.set_probe_gi(false);
        engine.set_local_reflections(false);
        let dt = 1. / 60.;
        let scene = Script::with_scene(slot)?.frame(dt, 0., [0.; 4])?;
        engine.render(&view, &scene, [0.; 4], dt)?;
        engine.render(&view, &[], [0.; 4], 0.)?;
        if slot == 3 {
            assert_eq!(engine.renderer.view_limited, [true; 3]);
        } else {
            assert!(
                engine.renderer.view_limited[1],
                "expected a limited middle map with a lake"
            );
        }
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
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn tree_ranges_preserve_camera_and_sun_depth() -> Result<(), Box<dyn std::error::Error>> {
    let dt = 1. / 60.;
    let scene = Script::with_scene(3)?.frame(dt, 0., [0.; 4])?;
    let (mut full, full_view) = sized_target(640, 360)?;
    let (mut trimmed, trimmed_view) = sized_target(640, 360)?;
    for (engine, view) in [(&mut full, &full_view), (&mut trimmed, &trimmed_view)] {
        // Isolate the original camera prefix test from sun and trunk culling.
        engine.set_plant_culling(false);
        engine.set_dynamic_sky(false);
        engine.set_probe_gi(false);
        engine.set_local_reflections(false);
        engine.set_wind(true);
        engine.render(view, &scene, [0.; 4], dt)?;
    }
    // Disable only the prefix optimization after both engines load the
    // same meshes. LOD, occlusion, wind and frame history remain identical.
    let mut removed = 0;
    for mesh in full.assets.meshes.values_mut().flatten() {
        if mesh.tree_ranges.take().is_some() {
            removed += 1;
        }
    }
    assert!(removed >= 2, "expected both pine bark and foliage");

    let mut saved = 0;
    for tick in 0..16 {
        // Cover all 16 jitter samples at changing angles and wind phases.
        let input = [0., 0., 0., 0.065];
        full.render(&full_view, &[], input, dt)?;
        trimmed.render(&trimmed_view, &[], input, dt)?;
        let [camera, sun] = full.vegetation_triangles();
        let [clipped, clipped_sun] = trimmed.vegetation_triangles();
        assert_eq!(sun, clipped_sun, "shadow counts at tick {tick}");
        assert_eq!(camera.1, clipped.1, "full mesh count at tick {tick}");
        assert!(clipped.0 <= camera.0);
        saved += camera.0 - clipped.0;
        assert!(
            read_depth(&full, full.renderer.depth.texture(), 0)?
                == read_depth(&trimmed, trimmed.renderer.depth.texture(), 0)?,
            "camera depth at tick {tick}"
        );
        for layer in 0..3 {
            assert!(
                read_depth(&full, full.renderer.shadows[layer].texture(), layer as u32)?
                    == read_depth(
                        &trimmed,
                        trimmed.renderer.shadows[layer].texture(),
                        layer as u32
                    )?,
                "shadow depth in cascade {layer} at tick {tick}"
            );
        }
    }
    assert!(saved > 0, "expected at least one clipped tree");
    println!("Camera triangles skipped across 16 frames: {saved}");
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn occlusion_preserves_camera_depth() -> Result<(), Box<dyn std::error::Error>> {
    // Replay all 16 subpixel positions with moving foliage. Move an
    // opaque wall in and out, then cross to the opposite slope.
    let scene = Script::with_scene(12)?.frame(1. / 60., 0., [0.; 4])?;
    let mut reference = Vec::new();
    for enabled in [false, true] {
        let (mut engine, view) = sized_target(640, 360)?;
        engine.set_occlusion(enabled);
        engine.set_probe_gi(false);
        engine.set_local_reflections(false);
        let mut hidden = [0; 2];
        for tick in 0..16 {
            let mut packet = if tick == 0 { scene.clone() } else { Vec::new() };
            if tick == 4 || tick == 12 {
                let mut wall = [0.; 16];
                wall[0..8].copy_from_slice(&[
                    if tick == 4 { 1. } else { 8. },
                    99001.,
                    -1.,
                    6.,
                    -8.,
                    14.,
                    14.,
                    1.,
                ]);
                packet.extend(wall);
            }
            let shift = if tick == 12 { 0.54 } else { -0.031 };
            engine.render(&view, &packet, [0., 0., 0., shift], 1. / 60.)?;
            let depth = read_depth(&engine, engine.renderer.depth.texture(), 0)?;
            let sun = engine.vegetation_triangles()[1];
            if enabled {
                hidden[usize::from((4..12).contains(&tick))] += engine.occlusion_counts()[1];
                let (expected, shadows): &(Vec<u8>, _) = &reference[tick];
                assert_eq!(sun, *shadows);
                let differences = depth
                    .chunks_exact(4)
                    .zip(expected.chunks_exact(4))
                    .filter(|(a, b)| a != b)
                    .count();
                println!(
                    "depth {tick} hidden {:?} differences {differences}",
                    engine.occlusion_counts()
                );
                assert_eq!(differences, 0, "camera depth mismatch on tick {tick}");
            } else {
                reference.push((depth, sun));
            }
        }
        if enabled {
            assert!(
                hidden[0] > 0 && hidden[1] > hidden[0],
                "expected terrain and wall occlusion: {hidden:?}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn retained_ambient_bounds_cover_the_whole_filter() -> Result<(), Box<dyn std::error::Error>> {
    fn read(engine: &Engine) -> Result<Vec<[f32; 4]>, PollError> {
        let src = &engine.renderer.ambient.ranges;
        let copy = engine.device.create_buffer(&BufferDescriptor {
            label: Some("Read cached ambient bounds"),
            size: src.size(),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(src, 0, &copy, 0, src.size());
        engine.queue.submit([encoder.finish()]);
        copy.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        engine.device.poll(PollType::Wait)?;
        let result = bytemuck::cast_slice(&copy.slice(..).get_mapped_range()).to_vec();
        copy.unmap();
        Ok(result)
    }
    // Exhaustively reduce the actual map on the CPU. Check every region, not
    // just the ones visible to the test camera. Include map and tile edges.
    fn verify(engine: &Engine) -> Result<Vec<[f32; 4]>, PollError> {
        let bytes = read_depth(engine, engine.renderer.shadows[3].texture(), 3)?;
        let mut tile = vec![(1.0_f32, 0.0_f32); 64 * 64];
        for (index, &z) in bytemuck::cast_slice::<u8, f32>(&bytes).iter().enumerate() {
            let x = index % 2048 / 32;
            let y = index / 2048 / 32;
            let (min, max) = &mut tile[x + y * 64];
            *min = min.min(z);
            *max = max.max(z);
        }
        let cached = read(engine)?;
        assert_eq!(cached.len(), 64 * 64);
        for (i, bounds) in cached.iter().enumerate() {
            let (x, y) = (i % 64, i / 64);
            let mut expected = [1.0_f32, 1., 1., 0.];
            for row in y.saturating_sub(4)..=(y + 4).min(63) {
                for col in x.saturating_sub(4)..=(x + 4).min(63) {
                    let (lo, hi) = tile[col + 64 * row];
                    let d = x.abs_diff(col).max(y.abs_diff(row));
                    if d <= 3 {
                        expected[0] = expected[0].min(lo);
                    }
                    if d <= 1 {
                        expected[1] = expected[1].min(lo);
                    }
                    expected[2] = expected[2].min(lo);
                    expected[3] = expected[3].max(hi);
                }
            }
            assert_eq!(*bounds, expected, "ambient tile {x}, {y}");
        }
        Ok(cached)
    }

    let (mut engine, view) = target()?;
    let dt = 1. / 60.;
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    engine.set_local_reflections(false);
    for slot in [0, 3, 10] {
        let packet = Script::with_scene(slot)?.frame(dt, 0., [0.; 4])?;
        engine.render(&view, &packet, [0.; 4], dt)?;
        assert!(read(&engine)?.iter().all(|v| *v == [0.; 4]));
        engine.render(&view, &[], [0.; 4], dt)?;
        let retained = verify(&engine)?;
        if slot == 0 {
            assert!(retained.iter().any(|v| v[0] == 1.));
            assert!(retained.iter().any(|v| v[0] < 1. && v[1] == 1.));
            assert!(retained.iter().any(|v| v[1] < 1.));
        }
        // Wind affects sun maps only. A rotating eye and sun keep the same AO map.
        engine.render(&view, &sun(1.2), [84., 4., 0., 0.], dt)?;
        assert_eq!(retained, verify(&engine)?);
        // Insert an occluder without resetting the camera or temporal sequence.
        let box_cmd = [
            1., 9999., 3.4, 0.8, 0., 1., 1., 1., 0., 1., 1., 1., 0., 0.7, 0., 0.,
        ];
        engine.render(&view, &box_cmd, [0.; 4], dt)?;
        assert!(read(&engine)?.iter().all(|v| *v == [0.; 4]));
        engine.render(&view, &[], [0.; 4], dt)?;
        let changed = verify(&engine)?;
        if slot == 0 {
            assert!(changed != retained);
        }
        // A moving actor invalidates the map every tick. Do not rebuild
        // the cache until the current geometry has actually been retained.
        let mut moving = box_cmd;
        moving[0] = 7.;
        for x in [3., 2., 1.] {
            moving[2] = x;
            engine.render(&view, &moving, [0.; 4], dt)?;
            assert!(read(&engine)?.iter().all(|v| *v == [0.; 4]));
        }
        engine.render(&view, &[], [0.; 4], dt)?;
        verify(&engine)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn lake_preserves_mirror_texels() -> Result<(), Box<dyn std::error::Error>> {
    let (mut engine, view) = sized_target(1920, 1080)?;
    let scene = Script::with_scene(13)?.frame(1. / 60., 0., [0.; 4])?;
    engine.set_probe_gi(false);
    engine.set_dynamic_sky(false);
    engine.set_local_reflections(false);
    engine.render(&view, &scene, [0.; 4], 0.)?;
    let read = |engine: &Engine| {
        read_layer(
            engine,
            engine
                .renderer
                .lake_capture
                .as_ref()
                .unwrap()
                .radiance
                .texture(),
            0,
            TextureAspect::All,
            8,
        )
    };
    let mut checked = 0;
    let mut different = 0;
    for i in 0..16 {
        // Reuse a single scene and device. Freeze the weather clock and
        // replay the same projection jitter, changing only the mirror pass.
        engine.set_lake_culling(false);
        engine.render(&view, &[], [0., 0., 0., if i == 0 { 0. } else { 0.36 }], 0.)?;
        let reference = read(&engine)?;
        engine.renderer.frame -= 1;
        engine.set_lake_culling(true);
        engine.render(&view, &[], [0.; 4], 1. / 60.)?;
        let result = read(&engine)?;
        let [x, y, w, h] = engine.renderer.mirror_rect;
        let mut changed = 0;
        let mut depth = 0;
        for row in y..y + h {
            let a = ((row * 1920 + x) * 8) as usize;
            let b = a + (w * 8) as usize;
            for (p, q) in reference[a..b]
                .chunks_exact(8)
                .zip(result[a..b].chunks_exact(8))
            {
                checked += 1;
                changed += u64::from(p != q);
                depth += u64::from(p[6..] != q[6..]);
            }
        }
        different += changed;
        println!("sample {i} {w}x{h} {changed} different including {depth} depth");
    }
    println!("{checked} RGBA16F texels compared, {different} differences");
    assert!(checked > 0);
    assert_eq!(different, 0);
    Ok(())
}

// A small grove on the other side of a real pine. Moving just this pine
// must reveal every hidden part on the same frame, without changing its
// contribution to any sunlight map.
fn behind_pine() -> Vec<f32> {
    let mut camera = [0.; 16];
    camera[0] = 6.;
    camera[2..8].copy_from_slice(&[0., 1.35, 3., 0., 1., -6.]);
    camera[14] = 45.;
    let mut packet = [[0.; 16], camera, sun(0.6)].as_flattened().to_vec();
    let mut model = |id: f32, name: &str, x: f32, y: f32, z: f32, size: f32| {
        let mut op = [0.; 16];
        op[0] = 5.;
        op[1] = id;
        op[2..5].copy_from_slice(&[x, y, z]);
        op[5..8].fill(size);
        op[9..14].fill(1.);
        op[15] = name.len() as f32;
        packet.extend(op);
        packet.extend(name.bytes().map(f32::from));
    };
    model(1., "assets/nature/pine.glb", 0., 0., 0., 1.15);
    for i in 0..18 {
        let x = (i % 3) as f32 * 0.18 - 0.18;
        let z = -5. - (i / 3) as f32;
        model(
            2. + i as f32,
            if i % 2 == 0 {
                "assets/nature/grass.glb"
            } else {
                "assets/nature/fern.glb"
            },
            x,
            0.,
            z,
            0.85,
        );
    }
    // Foreground plants must never be hidden by the tree behind them.
    model(20., "assets/nature/fern.glb", 0., 0.95, 1., 0.35);
    packet
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn plant_culling_preserves_camera_and_sun_depth() -> Result<(), Box<dyn std::error::Error>> {
    let dt = 1. / 60.;
    let (mut old, a) = sized_target(960, 540)?;
    let (mut new, b) = sized_target(960, 540)?;
    old.set_plant_culling(false);
    for cap in [&mut old, &mut new] {
        cap.set_dynamic_sky(false);
        cap.set_probe_gi(false);
        cap.set_local_reflections(false);
        // Ask for complete maps. Separately exercise view-dependent
        // shadows in the orbit and paused-wind tests.
        cap.set_volumetric_fog(false);
    }
    for (name, packet) in [
        ("pine", behind_pine()),
        ("nature", Script::with_scene(3)?.frame(dt, 0., [0.; 4])?),
        ("lake", Script::with_scene(13)?.frame(dt, 0., [0.; 4])?),
    ] {
        let mut hidden = 0;
        let mut saved = [0u64; 2];
        for tick in 0..16 {
            let mut change = [0.; 16];
            let pine = name == "pine";
            let mut input = [0.; 4];
            let data: &[f32] = if tick == 0 {
                &packet
            } else if pine {
                change[0] = 7.;
                change[1] = 1.;
                change[2] = [
                    0., 0.03, 0.12, 0.22, 0.34, 0.45, 0.60, 0.85, 1.6, 2., 3., 4., 3., 0.42, 0.1,
                    0.,
                ][tick];
                change[5..8].fill(1.15);
                change[8] = tick as f32 * 0.43;
                &change
            } else {
                input[3] = std::f32::consts::TAU / 16.;
                &[]
            };
            old.render(&a, data, input, dt)?;
            new.render(&b, data, input, dt)?;
            let work = new.plant_work();
            if pine && (tick == 0 || tick == 15) {
                assert!(work[0] > 0);
            }
            if pine && tick == 11 {
                assert_eq!(work[0], 0);
            }
            hidden += work[0];
            for (i, out) in saved.iter_mut().enumerate() {
                let before = old.vegetation_triangles()[i].0;
                let after = new.vegetation_triangles()[i].0;
                assert!(after <= before);
                *out += before - after;
            }
            let depth = |e: &Engine| read_depth(e, e.renderer.depth.texture(), 0);
            assert!(
                depth(&old)? == depth(&new)?,
                "{name} camera depth at tick {tick}"
            );
            if matches!(tick, 0 | 7 | 15) {
                for layer in 0..3 {
                    let sun = |e: &Engine| {
                        read_depth(e, e.renderer.shadows[layer].texture(), layer as u32)
                    };
                    let d1 = sun(&old)?;
                    let d2 = sun(&new)?;
                    if d1 != d2 {
                        // Only the unused center of the outermost cascade can
                        // change. Compare in the actual snapped middle view.
                        assert_eq!(layer, 2, "{name} tick {tick}");
                        let views = super::cascades(new.game.sun, new.game.camera.focus);
                        let to_inner = views[1] * views[2].inverse();
                        let side = super::MAP_SIZE as usize;
                        for (i, (x, y)) in d1.chunks_exact(4).zip(d2.chunks_exact(4)).enumerate() {
                            if x == y {
                                continue;
                            }
                            let u = (i % side) as f32 + 0.5;
                            let v = (i / side) as f32 + 0.5;
                            let ndc = glam::Vec3::new(
                                2. * u / side as f32 - 1.,
                                1. - 2. * v / side as f32,
                                0.,
                            );
                            assert!(
                                to_inner
                                    .transform_point3(ndc)
                                    .truncate()
                                    .abs()
                                    .max_element()
                                    < super::SHADOW_CORE,
                                "{name} far map changed at {u} {v}"
                            );
                        }
                    }
                }
            }
        }
        println!(
            "{name}: 16 camera depth pairs, 9 sun map pairs, {hidden} fully hidden parts, {saved:?} camera/sun triangles saved"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn tree_batching_keeps_geometry_and_visible_surfaces() -> Result<(), Box<dyn std::error::Error>> {
    let (mut before, a) = sized_target(960, 540)?;
    let (mut after, b) = sized_target(960, 540)?;
    before.set_tree_batching(false);
    let dt = 1. / 60.;
    for cap in [&mut before, &mut after] {
        cap.set_dynamic_sky(false);
        cap.set_local_reflections(false);
        cap.set_probe_gi(false);
    }
    for (name, slot) in [("nature", 3), ("lake", 13)] {
        let packet = Script::with_scene(slot)?.frame(dt, 0., [0.; 4])?;
        let mut saved = [0_u64; 2];
        let mut max_mean = 0_f64;
        for tick in 0..16 {
            let input = [
                0.,
                0.,
                0.,
                if tick == 0 {
                    0.
                } else {
                    std::f32::consts::TAU / 16.
                },
            ];
            let data: &[f32] = if tick == 0 { &packet } else { &[] };
            before.render(&a, data, input, dt)?;
            after.render(&b, data, input, dt)?;
            assert_eq!(before.vegetation_triangles(), after.vegetation_triangles());
            let (x, y) = (before.plant_work(), after.plant_work());
            assert_eq!([x[0], x[1], x[3]], [y[0], y[1], y[3]]);
            assert!(x[2] >= y[2]);
            saved[0] += x[2] - y[2];
            let (mut x, y) = (before.lake_work(), after.lake_work());
            assert!(x[4] >= y[4]);
            saved[1] += x[4] - y[4];
            x[4] = y[4];
            assert_eq!(x, y);
            let depth = |e: &Engine| read_depth(e, e.renderer.depth.texture(), 0);
            assert!(depth(&before)? == depth(&after)?, "{name} depth at {tick}");
            let material =
                |e: &Engine| read_layer(e, e.renderer.albedo.texture(), 0, TextureAspect::All, 4);
            // Independently rendered texture gradients can differ even
            // between two reference runs. Depth remains an exact check.
            let sum: u64 = material(&before)?
                .into_iter()
                .zip(material(&after)?)
                .map(|(x, y)| u64::from(x.abs_diff(y)))
                .sum();
            let mean = sum as f64 / (960. * 540. * 4.);
            max_mean = max_mean.max(mean);
            assert!(mean < 0.02, "{name} base color at {tick}: {mean}");
            if tick == 0 {
                let mesh = before
                    .assets
                    .meshes
                    .values()
                    .flatten()
                    .find(|m| m.tree_ranges.is_some())
                    .unwrap();
                super::tree_batches::verify_runs(mesh);
            }
            if slot == 13 {
                let mirror = |e: &Engine| {
                    read_layer(
                        e,
                        e.renderer.lake_capture.as_ref().unwrap().radiance.texture(),
                        0,
                        TextureAspect::All,
                        8,
                    )
                };
                let old = mirror(&before)?;
                let new = mirror(&after)?;
                let [x, y, w, h] = after.renderer.mirror_rect;
                assert_eq!(before.renderer.mirror_rect, after.renderer.mirror_rect);
                for row in y..y + h {
                    let start = ((row * 960 + x) * 8) as usize;
                    let end = start + (w * 8) as usize;
                    assert!(
                        old[start..end]
                            .chunks_exact(8)
                            .zip(new[start..end].chunks_exact(8))
                            .all(|(p, q)| p[6..] == q[6..]),
                        "mirror depth at tick {tick} row {row}"
                    );
                }
            }
        }
        println!(
            "{name} · 16 frames · max mean material error {max_mean:.6} · removed {} camera and {} mirror draws",
            saved[0], saved[1]
        );
        assert!(saved[0] > 0 && (slot != 13 || saved[1] > 0));
    }
    Ok(())
}

fn valley_camera(tick: u32) -> [f32; 16] {
    let mut camera = [0.; 16];
    camera[0] = 6.;
    let u = tick as f32 / 15.;
    camera[2..8].copy_from_slice(&[
        3. - 6. * u,
        5. - 3.25 * u,
        19. - 9. * u,
        -2. + 5. * u,
        4. - 0.5 * u,
        -14.,
    ]);
    camera[14] = 52.;
    camera
}

fn check_valley_views(full: &Engine, other: &Engine, tick: u32) -> Result<u64, PollError> {
    let mirror = |engine: &Engine| {
        read_layer(
            engine,
            engine
                .renderer
                .lake_capture
                .as_ref()
                .unwrap()
                .radiance
                .texture(),
            0,
            TextureAspect::All,
            8,
        )
    };
    for layer in 0..3 {
        let shadow = |e: &Engine| read_depth(e, e.renderer.shadows[layer].texture(), layer as u32);
        assert!(
            shadow(full)? == shadow(other)?,
            "sun depth {layer} at {tick}"
        );
    }
    let [x, y, w, h] = other.renderer.mirror_rect;
    assert_eq!(full.renderer.mirror_rect, other.renderer.mirror_rect);
    let (left, right) = (mirror(full)?, mirror(other)?);
    for row in y..y + h {
        let start = ((row * 1920 + x) * 8) as usize;
        let end = start + (w * 8) as usize;
        let z = |bytes: &[u8]| u16::from_le_bytes([bytes[6], bytes[7]]);
        for (p, q) in left[start..end]
            .chunks_exact(8)
            .zip(right[start..end].chunks_exact(8))
        {
            assert_eq!(z(p), z(q), "mirror depth at {tick}, row {row}");
        }
    }
    Ok(u64::from(w) * u64::from(h))
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn distant_valley_keeps_depth_across_both_origin_shifts() -> Result<(), Box<dyn std::error::Error>>
{
    use glam::DVec3;
    const OFFSET: DVec3 = DVec3::new(60_000., 0., -80_000.);

    // Translate in f64 before splitting the high and low words. Some of the
    // source trees already have residuals. Path bytes follow both words.
    fn translated(mut source: &[f32]) -> Vec<f32> {
        let mut out = Vec::new();
        while !source.is_empty() {
            let (header, rest) = source.split_at(16);
            let tag = header[0] as u32;
            let op = tag & !16;
            let count = match op {
                6 => 6,
                1 | 2 | 3 | 5 | 7 => 3,
                _ => 0,
            };
            let (low, rest) = rest.split_at(if tag == op { 0 } else { count });
            let (path, rest) = rest.split_at(header[15] as usize);
            let start = out.len();
            out.extend_from_slice(header);
            if count > 0 {
                out[start] = (op + 16) as f32;
                for i in 0..count {
                    let value = f64::from(header[2 + i])
                        + f64::from(low.get(i).copied().unwrap_or_default())
                        + OFFSET[i % 3];
                    let high = value as f32;
                    out[start + 2 + i] = high;
                    out.push((value - f64::from(high)) as f32);
                }
            }
            out.extend_from_slice(path);
            source = rest;
        }
        out
    }

    let dt = 1. / 60.;
    let mut local = Script::with_scene(17)?.frame(dt, 0., [0.; 4])?;
    let (mut near, a) = sized_target(1920, 1080)?;
    let (mut far, b) = sized_target(1920, 1080)?;
    let step = 1. / 2048.;
    let route = [
        30.,
        32.,
        32. + step,
        32. + 2. * step,
        38.,
        16.,
        16. - step,
        16. - 2. * step,
        30.,
    ];
    let mut reflected = 0;
    for (tick, z) in route.into_iter().enumerate() {
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[2..8].copy_from_slice(&[0., 9.5, z, 0., 8.65, 8.]);
        camera[14] = 52.;
        local.extend(camera);
        near.render(&a, &local, [0.; 4], dt)?;
        near.device.poll(PollType::Wait)?;
        far.render(&b, &translated(&local), [0.; 4], dt)?;
        far.device.poll(PollType::Wait)?;
        local.clear();

        // At exactly 32 m and 16 m the old origin must still be in use.
        let origin = if (2..=5).contains(&tick) { 48. } else { 0. };
        assert_eq!(near.game.origin, DVec3::Z * origin);
        assert_eq!(far.game.origin, OFFSET + near.game.origin);
        assert_eq!(near.game.camera.eye.z, z - origin as f32);
        assert!(near.game.camera == far.game.camera, "camera at {tick}");
        assert_eq!(near.renderer.frame, tick as u32 + 1);
        assert_eq!(near.renderer.frame, far.renderer.frame);
        let depth = |e: &Engine| read_depth(e, e.renderer.depth.texture(), 0);
        assert!(depth(&near)? == depth(&far)?, "camera depth at {tick}");
        reflected += check_valley_views(&near, &far, tick as u32)?;
    }
    assert!(reflected > 0);
    let frames = route.len() as u64;
    let eye = frames * 1920 * 1080;
    let sun = near.renderer.shadows[..3]
        .iter()
        .map(|view| {
            let tex = view.texture();
            frames * u64::from(tex.width()) * u64::from(tex.height())
        })
        .sum::<u64>();
    println!(
        "100 km · {frames} × 1080p · 2 origin shifts · identical depth samples · camera {eye} · 3 sun cascades {sun} · mirror {reflected}"
    );
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn valley_tiles_preserve_depth() -> Result<(), Box<dyn std::error::Error>> {
    let dt = 1. / 60.;
    let scene = Script::with_scene(17)?.frame(dt, 0., [0.; 4])?;
    let (mut full, a) = sized_target(1920, 1080)?;
    let (mut tiles, b) = sized_target(1920, 1080)?;
    for (engine, view) in [(&mut full, &a), (&mut tiles, &b)] {
        engine.render(view, &scene, [0.; 4], dt)?;
        engine.device.poll(PollType::Wait)?;
    }
    // Remove only the tile metadata. Positions, index order, material,
    // plants, culling volumes, camera jitter and water are unchanged.
    let mut removed = 0;
    for mesh in full.assets.meshes.values_mut().flatten() {
        if mesh.terrain.take().is_some() {
            removed += 1;
        }
    }
    assert_eq!(removed, 1);
    let mut saved = 0;
    let mut reflected = 0;
    for tick in 0..16 {
        let camera = valley_camera(tick);
        full.render(&a, &camera, [0.; 4], dt)?;
        full.device.poll(PollType::Wait)?;
        tiles.render(&b, &camera, [0.; 4], dt)?;
        let [drawn, all, runs] = tiles.terrain_work();
        assert!(runs > 0 && drawn <= all && all > 0);
        saved += all - drawn;
        let depth = |e: &Engine| read_depth(e, e.renderer.depth.texture(), 0);
        assert!(depth(&full)? == depth(&tiles)?, "camera depth at {tick}");
        reflected += check_valley_views(&full, &tiles, tick)?;
    }
    assert!(saved > 0 && reflected > 0);
    println!(
        "16 × 1080p · Camera and all three sun cascades identical · {reflected} mirror depth samples identical · {saved} terrain triangles skipped"
    );
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn static_lod_preserves_valley_sun_and_mirror() -> Result<(), Box<dyn std::error::Error>> {
    let dt = 1. / 60.;
    let scene = Script::with_scene(17)?.frame(dt, 0., [0.; 4])?;
    let (mut full, a) = sized_target(1920, 1080)?;
    let (mut auto, b) = sized_target(1920, 1080)?;
    full.set_static_lod(false);
    for (engine, view) in [(&mut full, &a), (&mut auto, &b)] {
        engine.render(view, &scene, [0.; 4], dt)?;
        engine.device.poll(PollType::Wait)?;
    }
    let mut reflected = 0;
    let mesh = auto
        .assets
        .meshes
        .values()
        .flatten()
        .find(|m| m.plant.is_none() && m.lod.is_some())
        .expect("missing static LOD mesh");
    super::tree_batches::verify_runs(mesh);
    for tick in [0, 5, 10, 15] {
        let camera = valley_camera(tick);
        full.render(&a, &camera, [0.; 4], dt)?;
        full.device.poll(PollType::Wait)?;
        auto.render(&b, &camera, [0.; 4], dt)?;
        let (reference, selected) = (full.static_lod_work(), auto.static_lod_work());
        assert!(selected[0] < reference[0] && selected[4] > 0);
        assert_eq!(&reference[5..], &selected[5..]);
        reflected += check_valley_views(&full, &auto, tick)?;
    }
    assert!(reflected > 0);
    println!("4 × 1080p · Üç güneş kademesi ve {reflected} yansıma derinlik örneği aynı");
    Ok(())
}

#[test]
#[ignore = "requires Metal and the stone and car assets"]
fn static_lod_preserves_near_depth_and_counts_edges() -> Result<(), Box<dyn std::error::Error>> {
    let (mut full, a) = sized_target(1920, 1080)?;
    let (mut auto, b) = sized_target(1920, 1080)?;
    full.set_static_lod(false);
    for engine in [&mut full, &mut auto] {
        engine.set_dynamic_sky(false);
        engine.set_probe_gi(false);
        engine.set_local_reflections(false);
    }
    println!(
        "model\tangle_rad\tdistance_m\ttriangles\tfull\tcovered_full\tcovered_lod\tsilhouette_xor\tdepth_diff"
    );
    for (path, focus, size) in [
        ("assets/nature/stone.glb", 0.16, 2.64),
        ("assets/car/concept.glb", 0.76, 4.36),
    ] {
        // Isolate the model so even a single silhouette pixel against the
        // sky can be counted, without the ground or foreground occluders.
        let mut model = [0.; 16];
        model[0] = 5.;
        model[1] = 1.;
        model[5..8].fill(1.);
        model[9..14].fill(1.);
        model[15] = path.len() as f32;
        let mut packet = [[0.; 16], model].as_flattened().to_vec();
        packet.extend(path.bytes().map(f32::from));
        for angle in [0.55_f32, 1.42] {
            // At 48° and 1080p each doubling samples the next LOD.
            for step in [2, 10, 20, 40, 80, 2] {
                let d = step as f32 * size;
                let mut camera = [0.; 16];
                camera[0] = 6.;
                camera[2..8].copy_from_slice(&[
                    angle.sin() * d,
                    focus + d * 0.19,
                    angle.cos() * d,
                    0.,
                    focus,
                    0.,
                ]);
                camera[14] = 48.;
                packet.extend(camera);
                full.render(&a, &packet, [0.; 4], 1. / 60.)?;
                let left = read_depth(&full, full.renderer.depth.texture(), 0)?;
                auto.render(&b, &packet, [0.; 4], 1. / 60.)?;
                let right = read_depth(&auto, auto.renderer.depth.texture(), 0)?;
                packet.clear();
                let (reference, selected) = (full.static_lod_work(), auto.static_lod_work());
                assert_eq!(reference[0], selected[1]);
                let (mut before, mut after, mut xor, mut changes) = (0, 0, 0, 0);
                for (p, q) in left.chunks_exact(4).zip(right.chunks_exact(4)) {
                    // Reverse Z clears the depth target to zero.
                    let (old, new) = (p != [0; 4], q != [0; 4]);
                    before += u32::from(old);
                    after += u32::from(new);
                    xor += u32::from(old != new);
                    changes += u32::from(p != q);
                }
                println!(
                    "{path}\t{angle}\t{d:.2}\t{}\t{}\t{before}\t{after}\t{xor}\t{changes}",
                    selected[0], reference[0]
                );
                assert!(before > 0 && after > 0);
                if step == 2 {
                    assert_eq!(selected[0], reference[0]);
                    assert_eq!(changes, 0, "{path} near depth at {angle}");
                } else {
                    assert!(selected[0] < reference[0] && selected[4] > 0);
                    assert!(
                        xor <= 2,
                        "{path} silhouette at {angle}, {d} m: {xor} pixels"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn streaming_keeps_camera_sun_mirror_and_releases_pages() -> Result<(), Box<dyn std::error::Error>>
{
    let dt = 1. / 60.;
    let valley = Script::with_scene(17)?.frame(dt, 0., [0.; 4])?;
    let (mut full, a) = sized_target(1920, 1080)?;
    let (mut stream, b) = sized_target(1920, 1080)?;
    full.set_streaming(false);
    let mut reflected = 0;
    let mut previous = 0;
    let mut partial = false;
    for tick in 0u32..=16 {
        let camera = valley_camera(tick.saturating_sub(1));
        let packet = if tick == 0 {
            valley.as_slice()
        } else {
            camera.as_slice()
        };
        full.render(&a, packet, [0.; 4], dt)?;
        full.device.poll(PollType::Wait)?;
        stream.render(&b, packet, [0.; 4], dt)?;
        let depth = |e: &Engine| read_depth(e, e.renderer.depth.texture(), 0);
        assert!(
            depth(&full)? == depth(&stream)?,
            "Camera depth at tick {tick}"
        );
        reflected += check_valley_views(&full, &stream, tick)?;
        assert_eq!(&full.terrain_work()[..2], &stream.terrain_work()[..2]);
        let stats = stream.stream_stats();
        if tick == 0 {
            assert_eq!(stats[0], 0);
            assert!(stats[3] > 0 && stats[1] > 0);
        }
        assert!(stats[1] <= 6 && stats[0] <= 40 && stats[5] - previous <= 2);
        assert_eq!(stats[7], 0);
        previous = stats[5];
        partial |= stats[0] > 0 && stats[3] > 0;
    }
    assert!(reflected > 0 && partial);
    let stats = stream.stream_stats();
    assert!(stats[0] > 0 && stats[2] > 0 && stats[3] == 0);
    let stone = crate::scene::Shape::Model("assets/nature/stone.glb".into());
    let vertex = stream.assets.meshes[&stone][0].vertex.storage.clone();
    let river = Script::with_scene(14)?.frame(dt, 0., [0.; 4])?;
    stream.render(&b, &river, [0.; 4], dt)?;
    stream.device.poll(PollType::Wait)?;
    assert_eq!(stream.stream_stats(), [0; 12]);
    assert_eq!(stream.assets.meshes[&stone][0].vertex.storage, vertex);
    let main = Script::with_scene(0)?.frame(dt, 0., [0.; 4])?;
    stream.render(&b, &main, [0.; 4], dt)?;
    stream.device.poll(PollType::Wait)?;
    assert!(!stream.assets.meshes.contains_key(&stone));
    println!(
        "17 × 1080p · camera + 3 sun cascades identical · {reflected} mirror depth samples identical · {} pages resident, then 0 · river reused stone buffer",
        stats[0]
    );
    Ok(())
}
