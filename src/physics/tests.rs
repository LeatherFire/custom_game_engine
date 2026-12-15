use super::*;
use crate::scene::Scene;

const FAR: DVec3 = DVec3::new(60_000., 0., -80_000.);

fn command(op: u32, id: u32, mode: u32, p: DVec3, size: Vec3) -> Vec<f32> {
    let mut c = vec![0.; 16];
    c[0] = op as f32;
    c[1] = id as f32;
    c[5..8].copy_from_slice(&size.to_array());
    c[14] = mode as f32;
    if op != 0 && op != 8 {
        c[0] += 16.;
        c[2..5].copy_from_slice(&p.as_vec3().to_array());
        c.extend((p - p.as_vec3().as_dvec3()).as_vec3().to_array());
    }
    c
}

fn body(scene: &Scene, id: u32) -> &rapier3d_f64::prelude::RigidBody {
    let p = scene.physics.as_ref().unwrap();
    let (&entity, binding) = p
        .bindings
        .iter()
        .find(|(e, _)| scene.world.get::<&Object>(**e).unwrap().id == id)
        .unwrap();
    assert!(scene.world.contains(entity));
    &p.world.bodies[binding.handle]
}

fn floor_and_ball() -> Scene {
    let mut scene = Scene::default();
    scene
        .apply(&command(3, 1, 1, FAR, Vec3::splat(18.)))
        .unwrap();
    scene
        .apply(&command(2, 2, 2, FAR + 4.5 * DVec3::Y, Vec3::ONE))
        .unwrap();
    scene.camera.eye = FAR.as_vec3() + Vec3::Z * 5.;
    scene.follow_viewer();
    scene
}

fn settle(scene: &mut Scene) {
    for _ in 0..240 {
        scene.advance_physics(1. / 60.);
    }
}

#[test]
fn sleeping_contacts_survive_origin_shifts_and_wake_when_support_leaves() {
    let mut scene = floor_and_ball();
    settle(&mut scene);
    let rest = *body(&scene, 2).position();
    assert!(body(&scene, 2).is_sleeping());
    assert!((rest.translation.y - 0.5).abs() < 0.0001);
    for dx in [48., -48., 48., -48.] {
        scene.camera.eye.x += dx;
        scene.follow_viewer();
        scene.dirty = false;
        scene.advance_physics(1. / 60.);
        assert_eq!(*body(&scene, 2).position(), rest);
        assert_eq!(body(&scene, 2).linvel(), Vector::ZERO);
        assert!(!scene.dirty);
    }
    scene.apply(&command(8, 1, 0, FAR, Vec3::ONE)).unwrap();
    scene.advance_physics(0.1);
    assert!(body(&scene, 2).linvel().y < -0.8);
    scene.apply(&command(8, 2, 0, FAR, Vec3::ONE)).unwrap();
    assert!(scene.physics.is_none() && scene.world.is_empty());
}

#[test]
fn teleport_resets_momentum_shape_and_previous_step_without_leaking_handles() {
    let mut scene = floor_and_ball();
    settle(&mut scene);
    let spawn = FAR + DVec3::new(0.0005, 2., 0.);
    let edit = command(7, 2, 0, spawn, Vec3::splat(2.));
    for _ in 0..8 {
        scene.apply(&edit).unwrap();
        let p = scene.physics.as_ref().unwrap();
        assert_eq!(
            (
                p.bindings.len(),
                p.world.bodies.len(),
                p.world.colliders.len()
            ),
            (2, 2, 2)
        );
        assert_eq!(body(&scene, 2).linvel(), Vector::ZERO);
        assert!((body(&scene, 2).translation().x - 0.0005).abs() < 1e-8);
        scene.advance_physics(0.1);
        assert!(body(&scene, 2).linvel().y < -0.8);
    }
    settle(&mut scene);
    assert!((body(&scene, 2).translation().y - 1.).abs() < 0.0001);
    // A visual replacement with the same ID cannot keep an earlier collider.
    scene.apply(&command(1, 2, 0, spawn, Vec3::ONE)).unwrap();
    assert_eq!(scene.physics.as_ref().unwrap().world.bodies.len(), 1);
    scene.apply(&[0.; 16]).unwrap();
    assert!(scene.physics.is_none());
}

#[test]
fn no_unrequested_physics_or_malformed_colliders() {
    let mut scene = Scene::default();
    scene.apply(&command(1, 1, 0, FAR, Vec3::ONE)).unwrap();
    for (op, mode, size) in [
        (1, 3, Vec3::ONE),
        (3, 2, Vec3::ONE),
        (2, 1, Vec3::new(2., 1., 2.)),
        (1, 2, Vec3::ZERO),
        (5, 1, Vec3::ONE),
    ] {
        assert!(scene.apply(&command(op, 1, mode, FAR, size)).is_err());
    }
    assert!(scene.physics.is_none());
    let mut scene = floor_and_ball();
    assert!(scene.apply(&command(7, 2, 0, FAR, Vec3::X)).is_err());
    assert_eq!(body(&scene, 2).translation().y, 4.5);
}

#[test]
fn fractional_ticks_interpolate_and_stalls_are_bounded() {
    let mut scene = floor_and_ball();
    let ball_y = |scene: &Scene| {
        scene
            .world
            .query::<&Object>()
            .iter()
            .find(|(_, o)| o.id == 2)
            .unwrap()
            .1
            .position
            .y
    };
    for dt in [0., -1., f32::NAN] {
        scene.advance_physics(dt);
    }
    assert_eq!(ball_y(&scene), 4.5);
    scene.advance_physics(1. / 120.);
    let current = body(&scene, 2).translation().y;
    assert!(current < 4.5);
    scene.advance_physics(1. / 240.);
    assert!((ball_y(&scene) - (4.5 + current) * 0.5).abs() < 1e-8);
    scene.advance_physics(60.);
    assert!(body(&scene, 2).translation().y > 4.4);
    assert!(scene.physics.as_ref().unwrap().bank < STEP);
}

#[test]
fn tower_is_stable_at_all_three_rates_and_after_hot_reload() {
    let mut scene = Scene::default();
    for hz in [30, 60, 120] {
        scene.apply(&[0.; 16]).unwrap();
        scene
            .apply(&command(3, 1, 1, FAR, Vec3::splat(64.)))
            .unwrap();
        for i in 0..8 {
            let y = 0.75 + f64::from(i) * (1. + 1. / 64.);
            scene
                .apply(&command(1, i + 2, 2, FAR + y * DVec3::Y, Vec3::ONE))
                .unwrap();
        }
        for _ in 0..5 * hz {
            scene.advance_physics(1. / hz as f32);
        }
        for i in 0..8 {
            let b = body(&scene, i + 2);
            assert!(b.is_sleeping());
            assert!((b.translation().y - 0.5 - f64::from(i)).abs() < 0.0011);
            assert!(b.translation().x.hypot(b.translation().z) < 0.0041);
        }
    }
}
