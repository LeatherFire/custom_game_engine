//! Shore simulation checks independent of the camera, TAA and exposure.
use super::sea;

const NX: usize = 385;
const NZ: usize = 241;

fn xz(i: usize) -> (f32, f32) {
    ((i % NX) as f32 * 0.125 - 24., (i / NX) as f32 * 0.125 - 18.)
}

#[test]
fn sea_bed_checks_grid_layout_and_elevations() {
    let mut points: Vec<_> = (0..NX * NZ)
        .map(|i| {
            let (x, z) = xz(i);
            [x, 0.25, z]
        })
        .collect();
    points[0][1] = -8.;
    points[NX][1] = 12.;
    let load = |v: &[[f32; 3]]| sea::bed(v.iter().copied());
    let bed = load(&points).unwrap();
    assert_eq!((bed[0], bed[1], bed[NX]), (-1.65, 0.25, 3.));
    assert!(load(&points[1..]).is_err());
    points.swap(1, NX);
    assert!(load(&points).is_err());
    points.swap(1, NX);
    points[NX][1] = f32::NAN;
    assert!(load(&points).is_err());
}

// Independently sample the long-wave texture and the four sheltered waves
// at the boundary. This catches a half-texel shift, stale frame or wrong band.
#[cfg(target_os = "macos")]
fn boundary_level(x: f32, t: f32, texels: &[[u16; 4]]) -> f32 {
    let z = -18.;
    let coord = |v: f32| (v * 256. / 271.).rem_euclid(256.);
    let (u, v) = (coord(x), coord(z));
    let row = |j: usize| {
        let sample = |i: usize| half::f16::from_bits(texels[256 * (j % 256) + i % 256][0]).to_f32();
        let a = sample(u as usize);
        a + (sample(u as usize + 1) - a) * u.fract()
    };
    let long = row(v as usize) * (1. - v.fract()) + row(v as usize + 1) * v.fract();
    [
        (0.086, 0.406, 1.65347, 1.2, 0.256),
        (-0.17, 0.514, 2.036, -0.73, 0.085),
        (0.31, 0.807, 2.72, 1.83, 0.042),
        (-0.81, 1.11, 3.63, 0., 0.021),
    ]
    .into_iter()
    .fold(0.14 * long, |sum, (kx, kz, w, offset, amp)| {
        let angle = kx * x + kz * z - w * t - offset;
        sum + amp * (angle.cos() + 0.155 * (2. * angle).cos())
    })
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires Metal and assets/nature/seabed.glb"]
fn sea_preserves_dry_rocks_and_recedes_over_wet_sand() -> Result<(), Box<dyn std::error::Error>> {
    use crate::profile::Timings;
    use wgpu::*;

    const FRAMES: usize = 810;
    const STRIDE: usize = 15;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/nature/seabed.glb");
    let bed = crate::mesh::load(&std::fs::read(path)?, |_| None)?
        .into_iter()
        .find_map(|m| m.sea)
        .ok_or("Koy modelinde su tabanı eksik")?;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
    let mut surf = sea::Sea::new(&device, &bed, true);
    let sea::Domain::Cove(bed) = bed.as_ref() else {
        panic!("Expected a cove")
    };
    let state = surf.coast.as_ref().unwrap().state.clone();
    let staging = device.create_buffer(&BufferDescriptor {
        label: Some("Surf state samples"),
        size: state.size() + 256 * 256 * 8,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    #[derive(Clone, Copy, Default)]
    struct Sand {
        flooded: bool,
        exposed: bool,
        fading: bool,
        previous: Option<f32>,
    }
    let mut worst_boundary = 0f32;
    let mut samples = 0;
    let mut history = vec![Sand::default(); NX * NZ];
    let mut rocks = 0;
    let mut max_spray = 0;
    let (mut incoming, mut outgoing) = (0f32, 0f32);
    let (mut depth, mut foam, mut crest) = (0f32, 0f32, 0f32);

    for frame in 1..=FRAMES {
        let _ = surf.advance(&queue, 1. / 60., true);
        let mut encoder = device.create_command_encoder(&Default::default());
        surf.simulate(&mut encoder, &mut Timings::begin(None, &device, &queue));
        // Submit every tick so the uniform writes stay paired with their own
        // dispatches. Only synchronize and copy to the CPU four times per second.
        if !frame.is_multiple_of(STRIDE) {
            queue.submit([encoder.finish()]);
            continue;
        }
        encoder.copy_buffer_to_buffer(&state, 0, &staging, 0, state.size());
        encoder.copy_texture_to_buffer(
            surf.waves.field.texture().as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &staging,
                layout: TexelCopyBufferLayout {
                    offset: state.size(),
                    bytes_per_row: Some(8 * 256),
                    rows_per_image: Some(256),
                },
            },
            Extent3d {
                width: 256,
                height: 256,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        slice.map_async(MapMode::Read, |result| result.unwrap());
        device.poll(PollType::Wait)?;
        let mapped = slice.get_mapped_range();
        let (coast_bytes, long_wave) = mapped.split_at(state.size() as usize);
        let cells: &[[f32; 12]] = bytemuck::cast_slice(coast_bytes);
        let texels = bytemuck::cast_slice(long_wave);
        assert_eq!(cells.len(), NX * NZ);
        let mut spray = 0;
        for (i, cell) in cells.iter().enumerate() {
            let &[h, qx, qz, bubbles, ground, wetness, breaking, .., age] = cell;
            assert!(
                cell.iter().all(|v| v.is_finite()),
                "frame {frame}, cell {i}"
            );
            assert_eq!(ground, bed[i]);
            assert!((0.0..=4.).contains(&h), "depth {h} at {frame}/{i}");
            assert!(qx.abs().max(qz.abs()) < 25.);
            for value in [wetness, bubbles, breaking] {
                assert!((-0.00001..=1.00001).contains(&value));
            }
            depth = depth.max(h);
            let (x, z) = xz(i);
            if i < NX && x.abs() <= 12. {
                let expected = boundary_level(x, frame as f32 / 60., texels);
                worst_boundary = worst_boundary.max((expected - (ground + h)).abs());
                samples += 1;
            }
            // Sample high, seaward rock tops, not the dry hills behind the beach.
            if ground > 1.2 && x.abs() < 12. && (-10.0..-2.).contains(&z) {
                assert!(
                    h < 0.001 && bubbles < 0.001,
                    "rock {i} flooded at frame {frame}"
                );
                if frame == STRIDE {
                    rocks += 1;
                }
            }
            if x.abs() < 10. && (-9.0..3.).contains(&z) {
                foam = foam.max(bubbles);
                crest = crest.max(breaking);
                if (0.0..0.48).contains(&age) {
                    spray += 1;
                }
            }
            if x.abs() > 1.75 || !(-3.0..4.).contains(&z) {
                continue;
            }
            // +Z points inland. Verify both directions of the flow in the
            // open channel, then follow individual sand cells above sea level.
            incoming = incoming.max(qz);
            outgoing = outgoing.min(qz);
            if ground <= 0.015 {
                continue;
            }
            let sand = &mut history[i];
            sand.flooded |= h > 0.015;
            if sand.flooded && h <= 0.003 {
                sand.exposed = true;
                sand.fading |= wetness > 0. && sand.previous.is_some_and(|prev| prev > wetness);
                sand.previous = Some(wetness);
            } else {
                sand.previous = None;
            }
        }
        max_spray = max_spray.max(spray);
        drop(mapped);
        staging.unmap();
    }

    let flooded = history.iter().filter(|s| s.flooded).count();
    let exposed = history.iter().filter(|s| s.exposed).count();
    let fading = history.iter().filter(|s| s.fading).count();
    println!(
        "Koy · {FRAMES} kare · {} örnek · en büyük su derinliği {depth:.3} m · kuru kaya hücresi {rocks}",
        FRAMES / STRIDE
    );
    println!(
        "Kıyı · karaya doğru debi {incoming:.3} m²/s · denize doğru {outgoing:.3} m²/s · köpük {foam:.3} · kırılma {crest:.3} · eşzamanlı sıçrama en çok {max_spray}"
    );
    println!(
        "Kum hücresi · suyla kaplanan {flooded} · yeniden açığa çıkan {exposed} · yavaşça kuruyan {fading}"
    );
    println!(
        "Açık su ve kıyı sınırı · {samples} noktada en büyük yükseklik farkı {:.4} mm",
        worst_boundary * 1000.
    );
    assert!(samples > 10000 && worst_boundary < 0.001);
    assert!(rocks > 0 && foam > 0.01 && crest > 0.01);
    assert!(incoming > 0.001 && outgoing < -0.001);
    assert!(
        fading > 0,
        "Su çekildikten sonra kademeli kuruma gözlenmedi"
    );
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires Metal and npm run build"]
fn sea_history_follows_the_bed_across_camera_and_resize() -> Result<(), Box<dyn std::error::Error>>
{
    use crate::{Engine, pipeline::target, script::Script};
    use wgpu::*;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 176, 100))?;
    let draw = |engine: &mut Engine, packet: &[f32]| {
        let (w, h) = engine.size;
        let view = target(&engine.device, "Sea history test", w, h, 1, engine.format)
            .create_view(&Default::default());
        engine.render(&view, packet, [0.; 4], 1. / 60.)
    };
    let coast = Script::with_scene(15)?.frame(1. / 60., 0., [0.; 4])?;
    draw(&mut engine, &coast)?;
    let coast_state = |engine: &Engine| {
        engine
            .renderer
            .sea
            .as_ref()
            .unwrap()
            .coast
            .as_ref()
            .unwrap()
            .state
            .clone()
    };
    let state = coast_state(&engine);
    engine.resize(224, 120);
    engine.set_wind(false);
    draw(&mut engine, &[])?;
    assert_eq!(state, coast_state(&engine));
    assert!(engine.renderer.lake_capture.is_none());
    engine.set_water(false);
    draw(&mut engine, &[])?;
    assert!(engine.renderer.sea.is_none());
    engine.set_water(true);
    draw(&mut engine, &[])?;
    assert_ne!(state, coast_state(&engine));

    let ocean = Script::with_scene(16)?.frame(1. / 60., 0., [0.; 4])?;
    draw(&mut engine, &ocean)?;
    assert!(engine.renderer.sea.as_ref().unwrap().coast.is_none());
    let atlas = engine.renderer.sea.as_ref().unwrap().waves.field.clone();
    engine.resize(256, 144);
    draw(&mut engine, &[])?;
    assert_eq!(atlas, engine.renderer.sea.as_ref().unwrap().waves.field);
    let empty = Script::new()?.frame(1. / 60., 0., [0.; 4])?;
    draw(&mut engine, &empty)?;
    assert!(engine.renderer.sea.is_none());
    engine.device.poll(PollType::Wait)?;
    Ok(())
}
