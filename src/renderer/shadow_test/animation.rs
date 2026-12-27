use super::{read_depth, target};
use crate::{
    Engine,
    mesh::{self, Mesh},
    scene::Object,
};
use glam::{Mat4, Vec3};
use wgpu::*;

fn command(op: f32, payload: &str) -> Vec<f32> {
    let mut packet = vec![0.; 16];
    packet[0] = op;
    packet[1] = 1.;
    packet[15] = payload.len() as f32;
    packet.extend(payload.bytes().map(f32::from));
    packet
}

const CRANE: &str = "assets/animation/crane.glb";

pub(super) fn bird(clip: Option<&str>) -> Vec<f32> {
    let mut model = command(5., CRANE);
    model[2..5].copy_from_slice(&[60_000., 1., -80_000.]);
    model[5..8].fill(1.);
    model[9..14].fill(1.);
    let mut data = command(0., "");
    data.extend(model);
    if let Some(name) = clip {
        let mut animation = command(9., name);
        animation[3..5].fill(1.);
        data.extend(animation);
    }
    data.extend(camera(0.));
    data
}

fn camera(dx: f32) -> Vec<f32> {
    let mut c = command(6., "");
    c[2..8].copy_from_slice(&[60_000. + dx, 2., -79_993., 60_000. + dx, 1., -80_000.]);
    c[14] = 38.;
    c
}

// Read every GPU vertex, independently sum transformed source points on CPU,
// then verify both streams and the conservative local bounds used by all views.
fn check(
    engine: &Engine,
    cpu: &[Mesh],
    clip: Option<&str>,
    time: f32,
    prev: Option<f32>,
) -> Result<(), PollError> {
    let rig = &cpu[0].skin.as_ref().unwrap().rig;
    let mut current = Vec::new();
    let mut last = Vec::new();
    rig.sample(clip, time, &mut current).unwrap();
    if let Some(t) = prev {
        rig.sample(clip, t, &mut last).unwrap()
    }
    check_positions(engine, cpu, &current, prev.map(|_| last.as_slice()))
}

fn check_positions(
    engine: &Engine,
    cpu: &[Mesh],
    current: &[Mat4],
    prev: Option<&[Mat4]>,
) -> Result<(), PollError> {
    let entity = engine
        .game
        .world
        .query::<&Object>()
        .iter()
        .next()
        .unwrap()
        .0;
    let parts = engine.renderer.poses.meshes(entity).unwrap();
    assert_eq!(parts.len(), cpu.len());
    let size = parts
        .iter()
        .map(|m| m.vertex.pose.as_ref().unwrap().size())
        .sum();
    let staging = engine.device.create_buffer(&BufferDescriptor {
        label: None,
        size,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = engine.device.create_command_encoder(&Default::default());
    let mut offset = 0;
    for m in parts {
        let b = m.vertex.pose.as_ref().unwrap();
        encoder.copy_buffer_to_buffer(b, 0, &staging, offset, b.size());
        offset += b.size();
    }
    engine.queue.submit([encoder.finish()]);
    staging.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    engine.device.poll(PollType::Wait)?;
    let mapped = staging.slice(..).get_mapped_range();
    let mut values: &[f32] = bytemuck::cast_slice(&mapped);
    for (part, m) in parts.iter().zip(cpu) {
        assert_eq!(part.vertex.history, prev.is_some());
        let skin = m.skin.as_ref().unwrap();
        let n = m.vertices.len();
        let (data, rest) = values.split_at(13 * n);
        values = rest;
        for (i, (v, weights)) in m.vertices.iter().zip(&skin.weights).enumerate() {
            let point = |matrices: &[Mat4]| {
                weights
                    .joints
                    .iter()
                    .zip(weights.weights)
                    .map(|(&joint, w)| {
                        matrices[joint as usize].transform_point3(v.position.into()) * w
                    })
                    .sum::<Vec3>()
            };
            let pos = Vec3::from_slice(&data[i * 3..]);
            assert!(pos.distance(point(current)) < 1e-5);
            assert!(pos.cmpge(part.min).all() && pos.cmple(part.max).all());
            let basis = &data[3 * n + 7 * i..];
            assert!((Vec3::from_slice(basis).length() - 1.).abs() < 1e-5);
            assert!((Vec3::from_slice(&basis[3..]).length() - 1.).abs() < 1e-5);
            if let Some(last) = prev {
                let old = Vec3::from_slice(&data[10 * n + i * 3..]);
                assert!(old.distance(point(last)) < 1e-5);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal"]
fn poses_follow_clips_across_shadow_history_rebase_and_reload()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut engine, view) = target()?;
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    engine.set_local_reflections(false);
    let cpu = mesh::load(&std::fs::read(CRANE)?, |_| None)?;
    let depth = |e: &Engine| read_depth(e, e.renderer.shadows[0].texture(), 0);
    let play = Some("Flight");
    let idle = [0.; 4];
    engine.render(&view, &bird(None), idle, 0.)?;
    check(&engine, &cpu, None, 0., None)?;
    engine.render(&view, &bird(play), idle, 0.84375)?;
    check(&engine, &cpu, play, 0., None)?;
    let first = depth(&engine)?;
    engine.render(&view, &[], idle, 1.15625)?;
    check(&engine, &cpu, play, 0.84375, Some(0.))?;
    let changed = first
        .chunks_exact(4)
        .zip(depth(&engine)?.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert!(changed > 100, "unchanged sun map");
    eprintln!("N01 · {changed} shadow texels changed");
    engine.render(&view, &[], idle, 0.25)?;
    check(&engine, &cpu, play, 0., Some(0.84375))?;
    assert!(first == depth(&engine)?);
    let origin = engine.game.origin;
    engine.render(&view, &camera(48.), idle, 0.)?;
    assert_eq!(engine.game.origin.x, origin.x + 48.);
    check(&engine, &cpu, play, 0.25, Some(0.))?;
    engine.render(&view, &camera(0.), idle, 0.)?;
    check(&engine, &cpu, play, 0.25, None)?;
    engine.render(&view, &bird(Some("Glide")), idle, 0.)?;
    check(&engine, &cpu, Some("Glide"), 0., None)?;
    engine.render(&view, &command(8., ""), idle, 0.)?;
    assert_eq!(engine.skin_stats()[0], 0);
    assert_eq!(&engine.skin_stats()[3..], &[0, 0]);
    assert!(engine.render(&view, &bird(Some("Typo")), idle, 0.).is_err());
    engine.renderer.strict_assets = false;
    engine.render(&view, &bird(Some("Typo")), idle, 0.)?;
    check(&engine, &cpu, None, 0., None)?;
    let mut recovery = bird(Some("Typo"));
    recovery.extend(command(10., "Glide"));
    engine.render(&view, &recovery, idle, 0.)?;
    check(&engine, &cpu, Some("Glide"), 0., None)?;
    Ok(())
}

#[test]
#[ignore = "requires Metal"]
fn interrupted_fade_keeps_previous_vertices_and_shadow_at_rebase()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::skin::Playback;
    let (mut engine, view) = target()?;
    engine.set_dynamic_sky(false);
    engine.set_probe_gi(false);
    engine.set_local_reflections(false);
    let cpu = mesh::load(&std::fs::read(CRANE)?, |_| None)?;
    let rig = cpu[0].skin.as_ref().unwrap().rig.as_ref();
    let depth = |e: &Engine| read_depth(e, e.renderer.shadows[0].texture(), 0);
    let mut play = Playback::new(Some("Flight".into()), 0., 1., true);
    let mut previous = Vec::new();
    let mut tick = |engine: &mut Engine,
                    mut packet: Vec<f32>,
                    clip: Option<&str>,
                    dt: f32,
                    history: bool|
     -> Result<(), Box<dyn std::error::Error>> {
        if let Some(name) = clip {
            let mut cmd = command(10., name);
            cmd[2] = 0.375;
            packet.extend(cmd);
            play.request(name.into(), 0.375);
        }
        play.prepare([rig].into_iter())?;
        let mut matrices = Vec::new();
        rig.evaluate(play.pose(0, 0.), &mut matrices)?;
        engine.render(&view, &packet, [0.; 4], dt)?;
        check_positions(
            engine,
            &cpu,
            &matrices,
            history.then_some(previous.as_slice()),
        )?;
        previous = matrices;
        play.advance(dt);
        Ok(())
    };
    tick(&mut engine, bird(Some("Flight")), None, 0.625, false)?;
    let bytes = engine.skin_stats();
    tick(&mut engine, vec![], Some("Glide"), 0.125, true)?;
    tick(&mut engine, vec![], None, 0., true)?;
    let before = depth(&engine)?;
    // The identical instant with a new target must have the exact same pose.
    tick(&mut engine, vec![], Some("Flight"), 0.125, true)?;
    assert!(before == depth(&engine)?);
    let origin = engine.game.origin;
    tick(&mut engine, camera(48.), None, 0.125, true)?;
    assert_eq!(engine.game.origin.x, origin.x + 48.);
    engine.game.reset = true;
    tick(&mut engine, camera(0.), None, 0.125, false)?;
    tick(&mut engine, vec![], None, 0., true)?;
    assert!(before != depth(&engine)?);
    assert_eq!(engine.skin_stats(), bytes);
    // Earlier Flight phase is resumed, not restarted from zero.
    engine.render(&view, &[], [0.; 4], 0.)?;
    check(&engine, &cpu, Some("Flight"), 1.125, None)?;
    engine.renderer.strict_assets = false;
    let mut typo = command(10., "Missing");
    typo[2] = 0.35;
    engine.render(&view, &typo, [0.; 4], 0.)?;
    check(&engine, &cpu, Some("Flight"), 1.125, None)?;
    Ok(())
}
