use super::*;
use crate::{
    game::{Commands, Id, Object as Spawn},
    mesh,
};
use glam::Quat;

#[test]
fn rotated_fixed_box_updates_floor_and_camera_before_first_tick() {
    use crate::{
        physics::{BodySpec, Physics},
        scene::Shape,
    };
    let mut objects = hecs::World::new();
    let entity = objects.spawn(());
    let mut physics = Physics::default();
    let center = DVec3::new(60_000., 0., -80_000.);
    let size = Vec3::new(4., 1., 1.);
    let spec = BodySpec::new(false, &Shape::Box, size).unwrap();
    physics.insert(entity, spec, center, 0.);
    let top = center + DVec3::Y * 2.;
    assert!(physics.floor_y(top).is_none());
    let roll = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    physics
        .edit_fixed(entity, &Shape::Box, center, size, roll)
        .unwrap();
    let check = |physics: &Physics| {
        assert!((physics.floor_y(top).unwrap() - 2.).abs() < 1e-6);
        let distance = physics.camera_distance(center + DVec3::X * 3., center, 0.1);
        assert!((distance - 2.4).abs() < 1e-5);
    };
    check(&physics);
    physics.advance(&mut objects, center, 1. / 60.);
    check(&physics);
}

#[test]
fn projected_corners_use_screen_ray_and_local_axis_order() {
    let transform = Mat4::from_scale_rotation_translation(
        Vec3::new(0.6, 1.4, 2.),
        Quat::from_rotation_y(0.82),
        Vec3::new(0.4, 1.4, -2.),
    );
    let camera = Camera::default();
    let aspect = 16. / 9.;
    let matrix = clip(camera, aspect);
    let points = corners(transform, -Vec3::ONE * 0.5, Vec3::ONE * 0.5);
    for (i, point) in points.map(Vec3::from_array).into_iter().enumerate() {
        // Aynı tutamaç konumundan gönderilen ışın aynı köşeden geçmeli.
        let p = matrix.project_point3(point);
        assert!((0.0..1.).contains(&p.z));
        let (ray, _) = Ray::view(camera, aspect, [(1. + p.x) * 0.5, (1. - p.y) * 0.5]).unwrap();
        let depth = (point - camera.eye).dot((camera.focus - camera.eye).normalize());
        assert!(
            (ray.origin + ray.direction * f64::from(depth)).abs_diff_eq(point.as_dvec3(), 2e-6)
        );
        let local = transform.inverse().transform_point3(point);
        for axis in 0..3 {
            assert_eq!(local[axis] > 0., i & (1 << axis) != 0);
        }
    }
}

#[test]
fn rotated_support_uses_drawn_vertices_and_ignores_lod_suffix() {
    for narrow in [true, false] {
        let mut cube = mesh::cube();
        let count = cube.indices.len();
        cube.indices.extend([0, 0, 0]);
        let compact = narrow.then(|| cube.indices.iter().map(|i| *i as u16).collect());
        let vertical = DVec3::new(0., 1., 1.).normalize();
        let expected = cube.indices[..count]
            .iter()
            .map(|&i| vertical.dot(Vec3::from(cube.vertices[i as usize].position).as_dvec3()))
            .fold(f64::INFINITY, f64::min);
        let face = Surface::editor_only(&mut cube, compact, count as u32);
        assert!(face.parts.len() > 1);
        assert_eq!(face.parts.last().unwrap().indices.end, count as u32);
        assert_eq!(face.bottom(vertical), expected);
        // Pahın köşesi kutu sınırının içinde.
        assert!(expected > -std::f64::consts::FRAC_1_SQRT_2);
    }
}

#[test]
fn editor_terrain_intersects_loaded_base_triangles() {
    let data = std::fs::read(crate::stream::BASE).unwrap();
    let mut mesh = crate::stream::decode(&data).unwrap().remove(0);
    let count = mesh.indices.len() as u32;
    let surface = Surface::editor_only(&mut mesh, None, count);
    // game/valley-field.ts · sample(field(valleySeed).height, x, z)
    for (x, z, y) in [
        (0., 21.5, 0.49411989961351666),
        (8.52, 22.12, 0.5045187616348266),
        (-8.4, 19.4, 1.1697756403968445),
    ] {
        let ray = Ray {
            origin: DVec3::new(x, 20., z),
            direction: DVec3::NEG_Y,
            mirrored: false,
            near: 0.,
        };
        let mut nearest = Nearest {
            depth: f64::INFINITY,
            part: None,
        };
        surface.intersect(&ray, 1, &mut nearest);
        let error = (ray.origin.y - nearest.depth - y).abs();
        eprintln!("Arazi ({x}, {z}) · merkez temas hatası {error:.9} m");
        assert!(error < 1e-6);
    }
}

fn key(engine: &Engine, id: Id) -> u64 {
    engine
        .game
        .world
        .query::<&Object>()
        .iter()
        .find(|(_, object)| object.id == id.get())
        .unwrap()
        .0
        .to_bits()
        .get()
}

fn assert_locked_before_draw(engine: &mut Engine, id: Id) -> Result<(), String> {
    engine.editor_prepare()?;
    let mut snapshot = crate::editor_scene::Snapshot::default();
    snapshot.sync(engine);
    let object = snapshot.objects.iter().find(|o| o.id == id.get()).unwrap();
    assert!(object.loaded && !object.editable());
    let mut pose = object.pose();
    pose.rotation[0] = 30.;
    assert!(!object.accepts(pose));
    let (sample, epoch, _) = engine.editor_scene_key();
    assert!(
        engine
            .editor_transform((sample, epoch), object.key(), object.id, pose)
            .is_err()
    );
    Ok(())
}

#[test]
#[ignore = "requires Metal"]
fn editor_pick_occlusion_ground_and_shared_models() -> Result<(), Box<dyn std::error::Error>> {
    use wgpu::{
        Backends, Instance, InstanceDescriptor, TextureDescriptor, TextureDimension, TextureUsages,
    };
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, 320, 180))?;
    let view = engine
        .device
        .create_texture(&TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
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
    let mut commands = Commands::default();
    let offset = 100_000.;
    commands.camera([offset, offset + 2., 5.], [offset, offset + 2., 0.], 38.);
    let ground = commands.spawn(Spawn::ground().at([offset, offset, 0.]));
    let far = commands.spawn(Spawn::cube().at([offset, offset + 2., -2.]));
    let near = commands.spawn(
        Spawn::cube()
            .at([offset, offset + 2., 1.])
            .size([0.5, 1.5, 1.])
            .yaw(0.8),
    );
    let ball = commands.spawn(Spawn::sphere().at([offset, offset + 2., 3.]));
    engine.game.apply_commands(&mut commands)?;
    engine.render(&view, &[], [0.; 4], 0.)?;
    let selected = key(&engine, ball);
    assert_eq!(engine.editor_pick(0.5, 0.5), Some(selected));
    assert_eq!(engine.editor_pick(0.5, 0.), None);
    assert_eq!(engine.editor_pick(0., 1.), Some(key(&engine, ground)));
    assert_eq!(engine.editor_ground_y(selected), Some(offset + 0.5));
    assert_eq!(
        engine.editor_ground_y(key(&engine, near)),
        Some(offset + 0.75)
    );
    commands.remove(ball);
    engine.game.apply_commands(&mut commands)?;
    assert!(engine.editor_bounds(selected).is_none());
    assert!(engine.editor_ground_y(selected).is_none());
    assert_eq!(engine.editor_pick(0.5, 0.5), Some(key(&engine, near)));
    commands.remove(near);
    engine.game.apply_commands(&mut commands)?;
    assert_eq!(engine.editor_pick(0.5, 0.5), Some(key(&engine, far)));

    commands.reset();
    commands.camera([9.4, 2.54, 9.64], [0., 0.76, 0.16], 29.);
    let car = Spawn::model("assets/car/concept.glb");
    let left = commands.spawn(car.clone().at([-1.92, 0., 1.9]));
    let right = commands.spawn(car.at([1.92, 0., -1.9]));
    engine.game.apply_commands(&mut commands)?;
    engine.editor_prepare()?;
    let mut snapshot = crate::editor_scene::Snapshot::default();
    snapshot.sync(&engine);
    assert_eq!(snapshot.objects.len(), 2);
    assert!(snapshot.objects.iter().all(|o| o.loaded && o.editable()));
    engine.render(&view, &[], [0.; 4], 0.)?;
    for (x, y, id) in [(342., 614., left), (668., 592., left), (1160., 614., right)] {
        assert_eq!(
            engine.editor_pick(x / 1920., y / 1080.),
            Some(key(&engine, id))
        );
    }

    commands.reset();
    commands.camera([0., 9.5, 30.], [0., 8.65, 8.], 52.);
    let terrain = commands.spawn(Spawn::model(crate::stream::SOURCE));
    let box_id = commands.spawn(Spawn::cube().at([8.52, 20., 22.12]).size([1., 2., 1.]));
    engine.game.apply_commands(&mut commands)?;
    assert_locked_before_draw(&mut engine, terrain)?;
    engine.render(&view, &[], [0.; 4], 0.)?;
    let y = engine.editor_ground_y(key(&engine, box_id)).unwrap();
    assert!((y - 1.5045187616348266).abs() < 1e-6);
    eprintln!("Dağ Vadisi · kutu merkezi Y {y:.9} m");
    commands.reset();
    let ocean = commands.spawn(Spawn::model("assets/nature/ocean.glb"));
    engine.game.apply_commands(&mut commands)?;
    assert_locked_before_draw(&mut engine, ocean)?;
    engine.render(&view, &[], [0.; 4], 0.)?;
    Ok(())
}
