//! L09 · exercise the real depth array, including partial updates. A cache
//! hit counter alone cannot tell if another tile was accidentally discarded.
use super::{read_depth, target};
use crate::{
    Engine,
    game::{Commands, Light, LightId, Object, Transform},
};
use wgpu::TextureView;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
fn frame(e: &mut Engine, v: &TextureView, c: &mut Commands) -> Result {
    e.apply_commands(c)?;
    e.render(v, &[], [0.; 4], 0.)?;
    Ok(())
}
fn depth(e: &Engine) -> Result<Vec<u8>> {
    Ok(read_depth(e, e.renderer.shadows[0].texture(), 4)?)
}
fn stats(e: &Engine, id: LightId) -> (u32, u32) {
    e.renderer
        .local_shadow
        .as_ref()
        .unwrap()
        .records
        .iter()
        .find(|r| r.id == id.get())
        .map_or((0, 0), |r| (r.faces, r.drawn))
}
fn occupied(b: &[u8], slot: usize) -> usize {
    let w = crate::pipeline::MAP_SIZE as usize;
    let n = w / 4;
    (0..n)
        .map(|row| {
            let start = ((slot / 4 * n + row) * w + slot % 4 * n) * 4;
            b[start..start + 4 * n]
                .chunks_exact(4)
                .filter(|x| *x != 1f32.to_le_bytes())
                .count()
        })
        .sum()
}

#[test]
#[ignore = "requires Metal"]
fn local_shadow_depth_tracks_each_light_and_caster() -> Result {
    let (mut e, v) = target()?;
    e.set_dynamic_sky(false);
    let mut c = Commands::default();
    c.reset();
    c.camera([0., 0., 7.], [0.; 3], 45.);
    // One small occluder in the middle of each cube face. Two are
    // completely outside the eye frustum. No floor in this experiment.
    let cubes = [
        glam::DVec3::X,
        glam::DVec3::NEG_X,
        glam::DVec3::Y,
        glam::DVec3::NEG_Y,
        glam::DVec3::Z,
        glam::DVec3::NEG_Z,
    ]
    .map(|dir| c.spawn(Object::cube().at((dir * 3.).to_array()).size([0.5; 3])));
    let p = Light::point().at([0.; 3]).range(7.);
    let s = Light::spot()
        .at([0.; 3])
        .direction([0., 0., -1.])
        .angle_deg(24.)
        .range(5.);
    let point = c.spawn_light(p);
    let spot = c.spawn_light(s);
    frame(&mut e, &v, &mut c)?;
    assert!(e.renderer.local_shadow.is_none());
    assert_eq!(e.renderer.shadows[0].texture().depth_or_array_layers(), 4);
    let sun = (0..4)
        .map(|i| read_depth(&e, e.renderer.shadows[0].texture(), i))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    c.set_light(point, p.shadow(true));
    c.set_light(spot, s.shadow(true));
    frame(&mut e, &v, &mut c)?;
    assert_eq!(e.renderer.shadows[0].texture().depth_or_array_layers(), 5);
    for (i, old) in sun.iter().enumerate() {
        assert!(
            old == &read_depth(&e, e.renderer.shadows[0].texture(), i as u32)?,
            "sun/AO depth {i} changed"
        );
    }
    assert_eq!(stats(&e, point), (6, 6));
    assert_eq!(stats(&e, spot), (1, 1));
    let original = depth(&e)?;
    let pixels: Vec<_> = (0..7).map(|s| occupied(&original, s)).collect();
    eprintln!("local initial depth, 6 cube + 1 cone: {pixels:?}");
    assert!(pixels.iter().all(|n| *n > 900));
    assert!(pixels[6] > pixels[0] * 3);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, point), (6, 0));
    assert_eq!(stats(&e, spot), (1, 0));
    c.set_light(
        spot,
        s.penumbra(0.03)
            .color([224, 155, 146])
            .intensity(3.)
            .shadow(true),
    );
    c.camera([0., 7., 1.], [0.; 3], 48.);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, point), (6, 0));
    assert_eq!(stats(&e, spot), (1, 0));
    assert!(original == depth(&e)?);
    c.set(
        cubes[1],
        Transform {
            position: [-3., 0.35, 0.],
            size: [0.5; 3],
            yaw: 0.3,
        },
    );
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, point), (6, 1));
    assert_eq!(stats(&e, spot), (1, 0));
    let partial = depth(&e)?;
    assert!(original != partial);
    e.renderer.local_shadow.as_mut().unwrap().discard();
    frame(&mut e, &v, &mut c)?;
    assert!(
        partial == depth(&e)?,
        "partial move differed from a fresh draw"
    );
    c.remove(cubes[5]);
    frame(&mut e, &v, &mut c)?;
    let removed = depth(&e)?;
    assert_eq!(stats(&e, point), (6, 1));
    assert_eq!(stats(&e, spot), (1, 1));
    assert_eq!(occupied(&removed, 5), 0);
    assert_eq!(occupied(&removed, 6), 0);
    e.renderer.local_shadow.as_mut().unwrap().discard();
    frame(&mut e, &v, &mut c)?;
    assert!(
        removed == depth(&e)?,
        "partial clear differed from a fresh draw"
    );
    c.set_light(spot, s.direction([1., 0., 0.]).shadow(true));
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, point), (6, 0));
    assert_eq!(stats(&e, spot), (1, 1));
    let rotated = occupied(&depth(&e)?, 6);
    assert_eq!(rotated, pixels[6]);
    c.set_light(point, p.at([0.2, 0.1, 0.]).shadow(true));
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, point), (6, 6));
    assert_eq!(stats(&e, spot), (1, 0));
    c.remove_light(point);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, point), (0, 0));
    assert_eq!(stats(&e, spot), (1, 0));
    assert_eq!(
        occupied(&depth(&e)?, 6),
        rotated,
        "retiring a point moved the spot"
    );
    c.set_light(spot, s.direction([1., 0., 0.]).range(2.).shadow(true));
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, spot), (1, 1));
    assert_eq!(occupied(&depth(&e)?, 6), 0);
    c.set_light(spot, s.shadow(false));
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, spot), (0, 0));
    Ok(())
}

#[test]
#[ignore = "requires Metal"]
fn local_shadow_full_cubes_or_none() -> Result {
    let (mut e, v) = target()?;
    let mut c = Commands::default();
    c.reset();
    c.camera([0., 1., 8.], [0.; 3], 45.);
    c.spawn(Object::cube());
    let points = [0., 1., 2.].map(|x| c.spawn_light(Light::point().at([x, 3., 0.]).shadow(true)));
    let cones = [0., 1., 2., 3., 4.]
        .map(|x| c.spawn_light(Light::spot().at([x, 2., 0.]).aim_at([0.; 3]).shadow(true)));
    frame(&mut e, &v, &mut c)?;
    assert_eq!(points.map(|id| stats(&e, id)), [(6, 6), (6, 6), (0, 0)]);
    assert_eq!(
        cones.map(|id| stats(&e, id)),
        [(1, 1), (1, 1), (1, 1), (1, 1), (0, 0)]
    );
    c.remove_light(points[1]);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(points.map(|id| stats(&e, id)), [(6, 0), (0, 0), (6, 6)]);
    assert_eq!(
        cones.map(|id| stats(&e, id)),
        [(1, 0), (1, 0), (1, 0), (1, 0), (0, 0)]
    );
    c.remove_light(points[0]);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(
        cones.map(|id| stats(&e, id)),
        [(1, 0), (1, 0), (1, 0), (1, 0), (1, 1)]
    );
    c.reset();
    frame(&mut e, &v, &mut c)?;
    assert!(e.renderer.local_shadow.as_ref().unwrap().records.is_empty());
    Ok(())
}

#[test]
#[ignore = "requires Metal"]
fn local_shadow_skinned_animation() -> Result {
    let (mut e, v) = target()?;
    let mut c = Commands::default();
    e.render(&v, &super::animation::bird(Some("Flight")), [0.; 4], 0.)?;
    let id = c.spawn_light(
        Light::spot()
            .at([60_000., 5., -80_000.])
            .angle_deg(37.)
            .shadow(true),
    );
    e.apply_commands(&mut c)?;
    e.render(&v, &[], [0.; 4], 0.84375)?;
    let before = depth(&e)?;
    e.render(&v, &[], [0.; 4], 0.)?;
    let after = depth(&e)?;
    assert_eq!(stats(&e, id), (1, 1));
    let changed = before
        .chunks_exact(4)
        .zip(after.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    eprintln!("animated local shadow changed {changed} texels");
    assert!(changed > 100);
    e.render(&v, &[], [0.; 4], 0.)?;
    assert_eq!(stats(&e, id), (1, 0));
    assert!(after == depth(&e)?);
    Ok(())
}

#[test]
#[ignore = "requires Metal and fern asset"]
fn local_shadow_cutouts_and_wind_share_the_sun_path() -> Result {
    let (mut e, v) = target()?;
    let mut c = Commands::default();
    c.reset();
    c.camera([0., 1.4, 3.], [0., 0.4, 0.], 45.);
    c.spawn(Object::model("assets/nature/fern.glb").size([2.; 3]));
    let id = c.spawn_light(Light::spot().at([0., 2.1, 0.]).range(5.).shadow(true));
    e.set_sky_time(1.25);
    e.set_wind(true);
    frame(&mut e, &v, &mut c)?;
    let first = depth(&e)?;
    assert!(occupied(&first, 0) > 300);
    assert_eq!(stats(&e, id), (1, 1));
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, id), (1, 0));
    e.set_sky_time(2.75);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, id), (1, 1));
    let second = depth(&e)?;
    let changed = first
        .chunks_exact(4)
        .zip(second.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert!(changed > 100);
    e.set_wind(false);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, id), (1, 1));
    let still = depth(&e)?;
    assert!(still != second);
    e.set_sky_time(4.);
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, id), (1, 0));
    // The original RGBA alpha test must match the compact leaf mask.
    let mut any = false;
    for m in e.assets.meshes.values_mut().flatten() {
        if m.leaf_mask.take().is_some() {
            any = true;
            assert!(m.masked);
        }
    }
    assert!(any);
    e.game.dirty = true;
    frame(&mut e, &v, &mut c)?;
    assert_eq!(stats(&e, id), (1, 1));
    assert!(still == depth(&e)?);
    // Deliberately force an opaque pass to prove the earlier test was not
    // comparing two full rectangles or unmodified cached data.
    for m in e.assets.meshes.values_mut().flatten() {
        m.masked = false;
    }
    e.game.dirty = true;
    frame(&mut e, &v, &mut c)?;
    let opaque = occupied(&depth(&e)?, 0);
    let masked = occupied(&still, 0);
    eprintln!("fern mask {masked} opaque {opaque}, wind moved {changed} texels");
    assert!(opaque > masked + 100);
    Ok(())
}

// A power cut can span any number of edits. Compare the recovered cascades
// to a direct render of the same geometry. Keep local lamps and AO live.
#[test]
#[ignore = "requires Metal"]
fn zero_sun_returns_after_a_caster_moves() -> Result {
    let (mut e, v) = target()?;
    e.set_dynamic_sky(false);
    e.set_volumetric_fog(false);
    let mut c = Commands::default();
    c.reset();
    c.camera([0., 1., 6.], [0.; 3], 47.);
    let sun = [0.45, 1., 0.35];
    c.sun(sun, 1.);
    let cube = c.spawn(Object::cube().at([1., 0., 0.]).size([1.; 3]));
    c.spawn_light(
        Light::spot()
            .at([0., 4., 0.])
            .direction([0., -1., 0.])
            .angle_deg(42.)
            .shadow(true),
    );
    frame(&mut e, &v, &mut c)?;
    let layer = |e: &Engine, i| read_depth(e, e.renderer.shadows[0].texture(), i);
    let original = (0..5)
        .map(|i| layer(&e, i))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let pose = |x| Transform {
        position: [x, 0., 0.],
        size: [1.; 3],
        yaw: 0.,
    };
    c.set(cube, pose(-1.));
    frame(&mut e, &v, &mut c)?;
    let other = layer(&e, 0)?;
    assert!(other != original[0]);
    assert!(layer(&e, 3)? != original[3] && layer(&e, 4)? != original[4]);
    c.sun(sun, 0.);
    c.set(cube, pose(1.));
    frame(&mut e, &v, &mut c)?;
    assert!(layer(&e, 0)? == other);
    assert!(layer(&e, 3)? == original[3] && layer(&e, 4)? == original[4]);
    c.sun(sun, 1.);
    frame(&mut e, &v, &mut c)?;
    for (i, expected) in original.iter().enumerate() {
        assert!(&layer(&e, i as u32)? == expected, "recovery layer {i}");
    }
    Ok(())
}
