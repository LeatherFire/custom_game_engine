//! Compare the reflection textures directly. The test camera looks away
//! from the blocker, so a comparison of the final image alone could miss it.
use super::{read_layer, sun, target};
use crate::Engine;
use wgpu::{PollError, TextureAspect};

fn face(engine: &Engine, layer: u32) -> Result<[Vec<u8>; 2], PollError> {
    let cube = &engine.renderer.reflections;
    let read =
        |view: &wgpu::TextureView| read_layer(engine, view.texture(), layer, TextureAspect::All, 8);
    Ok([read(&cube.color)?, read(&cube.planes)?])
}

fn object(op: f32, id: f32, x: f32, z: f32, w: f32, d: f32) -> [f32; 16] {
    let mut cmd = [0.; 16];
    cmd[..8].copy_from_slice(&[op, id, x, 1.4, z, w, w, d]);
    cmd[9..12].copy_from_slice(&[0.93, 0.33, 0.21]);
    cmd[13] = 0.3;
    cmd
}

#[test]
#[ignore = "requires Metal"]
fn reflection_coverage_and_relight() -> Result<(), Box<dyn std::error::Error>> {
    let mut camera = [0.; 16];
    camera[0] = 6.;
    camera[2..8].copy_from_slice(&[0., 1.4, 2., 0., 1.4, 0.]);
    camera[14] = 40.;
    let sphere = object(2., 1., 0., 8., 1., 1.);
    let wall = object(1., 2., 0., 3., 3., 0.2);
    let open = object(7., 2., 8., 3., 3., 0.2);
    let scene = [[0.; 16], camera, sun(0.8), sphere, wall];
    let mut reference: Vec<[Vec<u8>; 2]> = Vec::new();
    let mut submitted = [0; 2];
    for enabled in [false, true] {
        let (mut engine, view) = target()?;
        engine.set_probe_gi(false);
        engine.set_dynamic_sky(false);
        engine.set_occlusion(enabled);
        for (step, packet) in [
            scene.as_flattened(),
            &sun(-0.7),
            &open,
            &object(7., 1., 12., 8., 1., 1.),
        ]
        .into_iter()
        .enumerate()
        {
            engine.render(&view, packet, [0.; 4], 0.)?;
            let [relit, drawn, ..] = engine.reflection_work();
            assert_eq!(relit, 63);
            let image = face(&engine, 4)?;
            if step == 0 {
                submitted[usize::from(enabled)] = engine.reflection_work()[10];
                assert!(image[1].iter().any(|&b| b != 0));
            } else if step == 1 {
                assert_eq!(drawn, 0);
                assert!(
                    reference[0][1] == image[1],
                    "relight changed the tangent planes"
                );
                assert!(reference[0][0] != image[0], "light did not update");
            } else if step == 2 {
                assert!(
                    image[1].iter().any(|&b| b != 0) && image[1] != reference[0][1],
                    "sphere behind the removed blocker must become visible"
                );
            } else {
                assert!(
                    image.iter().flatten().all(|&v| v == 0),
                    "vacated face was not cleared"
                );
            }
            if enabled {
                assert!(
                    image == reference[step],
                    "cube color or plane mismatch at step {step}"
                );
            } else {
                reference.push(image);
            }
        }
    }
    assert!(
        submitted[1] < submitted[0],
        "expected an occluded sphere: {submitted:?}"
    );
    println!("H11 · +Z wall · triangles {submitted:?} · radiance + planes exact");
    Ok(())
}

#[test]
#[ignore = "requires Metal and the streamed terrain asset"]
fn streamed_normals_refresh_at_rest() -> Result<(), Box<dyn std::error::Error>> {
    // A fixed polished sphere makes the streamed terrain visible to the
    // cube even when the default valley materials don't request reflections.
    let (mut engine, view) = target()?;
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    let mut camera = [0.; 16];
    camera[0] = 6.;
    camera[2..8].copy_from_slice(&[0., 9.5, 30., 0., 8.65, 8.]);
    camera[14] = 52.;
    let mut sphere = object(2., 1., 0., 8., 1., 1.);
    sphere[3] = 8.65;
    sphere[12] = 1.;
    let mut model = [0.; 16];
    model[0] = 5.;
    model[1] = 2.;
    model[5..8].fill(1.);
    model[9..14].fill(1.);
    model[15] = crate::stream::SOURCE.len() as f32;
    let mut scene = [[0.; 16], camera, sun(0.5), sphere, model]
        .as_flattened()
        .to_vec();
    scene.extend(crate::stream::SOURCE.bytes().map(f32::from));
    engine.render(&view, &scene, [0.; 4], 0.)?;
    assert_eq!(engine.reflection_work()[1], 63);
    for _ in 0..40 {
        engine.device.poll(wgpu::PollType::Wait)?;
        engine.render(&view, &[], [0.; 4], 1. / 60.)?;
        let stats = engine.stream_stats();
        if stats[5] > 0 {
            assert_eq!(
                engine.reflection_work()[1],
                63,
                "new material page at fixed eye"
            );
            println!(
                "H11 · stationary cube refreshed on {} uploaded pages",
                stats[5]
            );
            return Ok(());
        }
    }
    Err("No page arrived".into())
}
