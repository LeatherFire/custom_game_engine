//! One packet per frame. IDs belong to the game, entity generations to Rust.
use crate::physics::{BodySpec, Physics};
use glam::{DVec3, Mat4, Quat, Vec3};
use hecs::{Entity, World};
use std::collections::HashMap;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Shape {
    Box,
    Sphere,
    Ground,
    Model(String),
    Lantern,
}

pub(crate) use crate::skin::Playback;

pub struct Object {
    /// Stable batch tie-breaker, independent of ECS storage and camera distance.
    pub id: u32,
    pub lod: usize,
    pub shape: Shape,
    // Keep the source translation. Repeated cell changes must never round
    // the same stationary object back and forth, even when it was far away.
    pub position: DVec3,
    pub transform: Mat4,
    pub previous: Mat4,
    pub color: Vec3,
    pub metallic: f32,
    pub roughness: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Camera {
    pub eye: Vec3,
    pub focus: Vec3,
    pub fov: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            eye: Vec3::new(1., 2.35, 6.85),
            focus: Vec3::new(0., 0.96, 0.),
            fov: 32.,
        }
    }
}

impl Camera {
    pub fn orbit(&mut self, [x, y, z, key]: [f32; 4]) {
        if x == 0. && y == 0. && z == 0. && key == 0. {
            return;
        }
        // One camera per frame. Keep orbital math in f64 until the final
        // position. Native and WASM f32 trig can differ by a bit that then
        // accumulates across inputs, shifting subpixel coverage on leaves.
        let [x, y, z, key] = [x, y, z, key].map(f64::from);
        let focus = self.focus.as_dvec3();
        let d = self.eye.as_dvec3() - focus;
        let radius = (d.length() * (z * 0.001).exp()).clamp(0.15, 120.);
        let phi = d.x.atan2(d.z) - x * 0.006 - key;
        let theta = (d.y.atan2(d.x.hypot(d.z)) + y * 0.006).clamp(-1.54, 1.54);
        let (az, cz) = phi.sin_cos();
        let (ay, cy) = theta.sin_cos();
        let direction = glam::DVec3::new(az * cy, ay, cz * cy);
        self.eye = (focus + radius * direction).as_vec3();
    }
}

pub struct Scene {
    pub world: World,
    ids: HashMap<u32, Entity>,
    pub(crate) physics: Option<Box<Physics>>,
    pub camera: Camera,
    pub origin: DVec3,
    // Fixed reference for wind, lighting and material phase during a visit.
    anchor: Option<DVec3>,
    // Viewer input moves the live camera, never the pose authored by the scene.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    camera_home: Camera,
    pub sun: Vec3,
    pub power: f32,
    pub reset: bool,
    /// Geometry or shadow-map centre changed. The renderer tracks sun
    /// changes separately so they never invalidate the ground/sky AO layer.
    pub dirty: bool,
    pub models_changed: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            world: World::new(),
            ids: HashMap::new(),
            physics: None,
            camera: Camera::default(),
            origin: DVec3::ZERO,
            anchor: None,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            camera_home: Camera::default(),
            sun: Vec3::new(-2.8, 3.3, 3.6).normalize(),
            power: 1.,
            reset: true,
            dirty: true,
            models_changed: true,
        }
    }
}

fn linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

impl Scene {
    pub fn sample() -> Self {
        let mut scene = Self::default();
        scene.world.spawn((Object {
            id: 1,
            lod: 0,
            shape: Shape::Ground,
            position: DVec3::ZERO,
            transform: Mat4::from_scale(Vec3::splat(200.)),
            previous: Mat4::from_scale(Vec3::splat(200.)),
            color: Vec3::new(0.27, 0.23, 0.19),
            metallic: 0.,
            roughness: 0.76,
        },));
        let m = Mat4::from_scale(Vec3::splat(2.5));
        scene.world.spawn((Object {
            id: 2,
            lod: 0,
            shape: Shape::Lantern,
            position: m.w_axis.truncate().as_dvec3(),
            transform: m,
            previous: m,
            color: Vec3::ONE,
            metallic: 1.,
            roughness: 1.,
        },));
        scene.set_camera(Camera {
            eye: Vec3::new(1.6, 1.52, 4.9),
            focus: Vec3::new(0., 1.24, 0.),
            fov: 34.,
        });
        scene
    }
    pub fn phase(&self) -> DVec3 {
        self.origin - self.anchor.unwrap_or_default()
    }

    // 48 m = 60 probe spacings. The 32 m dead band leaves 16 m of
    // hysteresis. Only the axes that actually need moving are shifted.
    fn center_on(&mut self, eye: DVec3) {
        let first = self.anchor.is_none();
        let anchor = *self
            .anchor
            .get_or_insert_with(|| (eye / 200.).round() * 200.);
        let mut next = if first { anchor } else { self.origin };
        for axis in 0..3 {
            if (eye[axis] - next[axis]).abs() > 32. {
                next[axis] = anchor[axis] + ((eye[axis] - anchor[axis]) / 48.).round() * 48.;
            }
        }
        if next == self.origin {
            return;
        }
        let delta = (self.origin - next).as_vec3();
        self.origin = next;
        self.camera.eye += delta;
        self.camera.focus += delta;
        #[cfg(all(target_os = "macos", feature = "editor"))]
        {
            self.camera_home.eye += delta;
            self.camera_home.focus += delta;
        }
        for (_, o) in self.world.query_mut::<&mut Object>() {
            let stationary = o.previous.w_axis == o.transform.w_axis;
            o.transform.w_axis = (o.position - next).as_vec3().extend(1.);
            if stationary {
                o.previous.w_axis = o.transform.w_axis;
            } else {
                o.previous.w_axis += delta.extend(0.);
            }
        }
        // Local-space caches must be refilled. Keep temporal history alive.
        self.dirty = true;
    }

    pub fn follow_viewer(&mut self) {
        self.center_on(self.origin + self.camera.eye.as_dvec3());
    }

    pub fn advance_physics(&mut self, dt: f32) {
        if let Some(physics) = &mut self.physics {
            self.dirty |= physics.advance(&mut self.world, self.origin, dt);
        }
    }

    fn despawn(&mut self, entity: Entity) {
        if let Some(physics) = &mut self.physics {
            physics.remove(entity);
            if physics.is_empty() {
                self.physics = None;
            }
        }
        let _ = self.world.despawn(entity);
    }

    fn set_camera(&mut self, camera: Camera) {
        self.dirty |= camera.focus != self.camera.focus;
        self.camera = camera;
        #[cfg(all(target_os = "macos", feature = "editor"))]
        {
            self.camera_home = camera;
        }
    }
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub fn reset_camera(&mut self) {
        if self.camera != self.camera_home {
            self.camera = self.camera_home;
            // Treat this jump as a cut so TAA cannot blend the previous view.
            self.reset = true;
        }
    }
    pub fn apply(&mut self, mut packet: &[f32]) -> Result<(), String> {
        let mut pose = None;
        while !packet.is_empty() {
            let (c, rest) = packet.split_at_checked(16).ok_or("truncated TS command")?;
            if !c.iter().all(|v| v.is_finite()) {
                return Err("non-finite TS command".into());
            }
            packet = rest;
            let tag = c[0] as u32;
            let op = tag & !16;
            let id = c[1] as u32;
            let mut position = Vec3::from_slice(&c[2..]).as_dvec3();
            let size = Vec3::from_slice(&c[5..]);
            let mut target = size.as_dvec3();
            if tag != op {
                if !matches!(op, 1 | 2 | 3 | 5 | 6 | 7) {
                    return Err("Invalid precision flag".into());
                }
                let (low, rest) = packet
                    .split_at_checked(if op == 6 { 6 } else { 3 })
                    .ok_or("Truncated position residual")?;
                if !low.iter().all(|x| x.is_finite()) {
                    return Err("Non-finite position residual".into());
                }
                packet = rest;
                position += Vec3::from_slice(low).as_dvec3();
                if op == 6 {
                    target += Vec3::from_slice(&low[3..]).as_dvec3();
                }
            }
            let pos = (position - self.origin).as_vec3();
            let matrix =
                Mat4::from_scale_rotation_translation(size, Quat::from_rotation_y(c[8]), pos);
            match op {
                0 => {
                    *self = Self::default();
                    pose = None;
                }
                1 | 2 | 3 | 5 => {
                    let shape = match op {
                        1 => Shape::Box,
                        2 => Shape::Sphere,
                        3 => Shape::Ground,
                        _ => {
                            let (path, rest) = packet
                                .split_at_checked(c[15] as usize)
                                .ok_or("bad model path")?;
                            packet = rest;
                            let name = String::from_utf8(path.iter().map(|x| *x as u8).collect())
                                .map_err(|e| e.to_string())?;
                            if name.is_empty() {
                                Shape::Lantern
                            } else {
                                Shape::Model(name)
                            }
                        }
                    };
                    let body = BodySpec::decode(c[14], &shape, size)?;
                    let entity = self.world.spawn((Object {
                        id,
                        shape,
                        lod: 0,
                        position,
                        transform: matrix,
                        previous: matrix,
                        color: Vec3::from_slice(&c[9..]).map(linear),
                        metallic: c[12],
                        roughness: c[13],
                    },));
                    if let Some(old) = self.ids.insert(id, entity) {
                        self.despawn(old);
                    }
                    if let Some(spec) = body {
                        self.physics
                            .get_or_insert_default()
                            .insert(entity, spec, position, c[8]);
                    }
                    self.dirty = true;
                    self.models_changed = true;
                }
                4 => {
                    self.sun = Vec3::from_slice(&c[2..])
                        .try_normalize()
                        .unwrap_or(self.sun);
                    self.power = c[14];
                }
                6 => pose = Some((position, target, c[14].clamp(5., 120.))),
                7 => {
                    if let Some(entity) = self.ids.get(&id) {
                        let mut object = self.world.get::<&mut Object>(*entity).unwrap();
                        if let Some(physics) = &mut self.physics {
                            physics.reset_pose(*entity, &object.shape, position, size, c[8])?;
                        }
                        self.dirty |= object.transform != matrix;
                        object.position = position;
                        object.transform = matrix;
                    }
                }
                8 => {
                    if let Some(old) = self.ids.remove(&id) {
                        self.despawn(old);
                        self.dirty = true;
                        self.models_changed = true;
                    }
                }
                9 | 10 => {
                    let entity = *self.ids.get(&id).ok_or("Missing animation target")?;
                    if !matches!(
                        self.world.get::<&Object>(entity).unwrap().shape,
                        Shape::Model(_) | Shape::Lantern
                    ) || (op == 9 && self.world.satisfies::<&Playback>(entity).unwrap())
                    {
                        return Err("Expected a model without an animation".into());
                    }
                    if c[2] < 0.
                        || (op == 10 && c[3..15].iter().any(|&x| x != 0.))
                        || c[3] < 0.
                        || !matches!(c[4], 0. | 1.)
                        || c[15] <= 0.
                        || c[15].fract() != 0.
                    {
                        return Err("Invalid animation options".into());
                    }
                    let (bytes, rest) = packet
                        .split_at_checked(c[15] as usize)
                        .ok_or("Truncated animation name")?;
                    if bytes
                        .iter()
                        .any(|&b| !((0.0..=255.0).contains(&b) && b.fract() == 0.))
                    {
                        return Err("Invalid animation name bytes".into());
                    }
                    let clip = String::from_utf8(bytes.iter().map(|&b| b as u8).collect())
                        .map_err(|e| e.to_string())?;
                    if clip.trim().is_empty() {
                        return Err("Empty animation name".into());
                    }
                    packet = rest;
                    if op == 9 {
                        self.world
                            .insert_one(entity, Playback::new(Some(clip), c[2], c[3], c[4] == 1.))
                            .map_err(|e| e.to_string())?;
                    } else {
                        if !self.world.satisfies::<&Playback>(entity).unwrap() {
                            self.world
                                .insert_one(entity, Playback::new(None, 0., 1., true))
                                .map_err(|e| e.to_string())?;
                        }
                        self.world
                            .get::<&mut Playback>(entity)
                            .unwrap()
                            .request(clip, c[2]);
                    }
                }
                _ => return Err(format!("Unknown TS opcode {op}")),
            }
        }
        if let Some((eye, focus, fov)) = pose {
            self.center_on(eye);
            self.set_camera(Camera {
                eye: (eye - self.origin).as_vec3(),
                focus: (focus - self.origin).as_vec3(),
                fov,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(op: u32, position: DVec3, target: DVec3) -> Vec<f32> {
        let mut values = vec![0.; 16];
        values[0] = (op + 16) as f32;
        values[1] = 1.;
        values[5..8].fill(1.);
        if op == 6 {
            values[14] = 52.;
        }
        for (j, v) in [position, target]
            .into_iter()
            .take(if op == 6 { 2 } else { 1 })
            .enumerate()
        {
            let start = 2 + 3 * j;
            values[start..start + 3].copy_from_slice(&v.as_vec3().to_array());
            values.extend((v - v.as_vec3().as_dvec3()).as_vec3().to_array());
        }
        values
    }

    #[test]
    fn travel_then_return_recovers_stationary_and_moving_positions() {
        let mut scene = Scene::default();
        let far = DVec3::new(60_000.000_75, 0.125, -80_000.000_25);
        let pose = |target| wide(6, target + DVec3::Z * 4., target);
        scene.apply(&pose(DVec3::ZERO)).unwrap();
        scene.apply(&wide(1, far, DVec3::ZERO)).unwrap();
        let sun = scene.sun;
        scene.reset = false;
        for turn in 0..4 {
            for i in (0..=1000).chain((0..1000).rev()) {
                let point = far * (i as f64 / 1000.);
                scene.apply(&pose(point)).unwrap();
                assert!(scene.camera.eye.abs().max_element() <= 32.);
                assert!(!scene.reset);
                if i == 1000 {
                    let o = scene.world.get::<&Object>(scene.ids[&1]).unwrap();
                    assert_eq!(o.transform.w_axis.truncate(), scene.camera.focus);
                    assert_eq!(o.transform, o.previous);
                    assert!(
                        (o.transform.w_axis.truncate().as_dvec3() + scene.origin - far).length()
                            < 0.000002
                    );
                }
            }
            assert_eq!(scene.origin, DVec3::ZERO, "return {turn}");
        }
        scene.apply(&pose(far)).unwrap();
        let next = far + DVec3::X * 0.0005;
        scene.apply(&wide(7, next, DVec3::ZERO)).unwrap();
        let o = scene.world.get::<&Object>(scene.ids[&1]).unwrap();
        assert!((o.transform.w_axis.x - o.previous.w_axis.x - 0.0005).abs() < 0.000002);
        drop(o);
        let mut light = [0.; 16];
        light[0] = 4.;
        light[2..5].copy_from_slice(&[-2.8, 3.3, 3.6]);
        scene.apply(&light).unwrap();
        assert_eq!(scene.sun, sun);
        scene.apply(&[0.; 16]).unwrap();
        assert_eq!(scene.origin, DVec3::ZERO);
        assert!(scene.world.is_empty() && scene.anchor.is_none());
    }

    #[test]
    fn precise_wire_checks_residuals_and_bounds_origin_churn() {
        let mut scene = Scene::default();
        let pose = |x: f64| wide(6, DVec3::new(x, 1., 4.), DVec3::new(x, 1., 0.));
        for (x, origin) in [
            (0., 0.),
            (32., 0.),
            (32.0005, 48.),
            (31.9995, 48.),
            (16., 48.),
            (15.9995, 0.),
            (-32.1, -48.),
        ] {
            scene.apply(&pose(x)).unwrap();
            assert_eq!(scene.origin.x, origin);
            assert!((scene.origin.x + f64::from(scene.camera.eye.x) - x).abs() < 0.000002);
        }
        let mut bad = pose(100_000.);
        assert!(scene.apply(&bad[..21]).is_err());
        bad[18] = f32::NAN;
        assert!(scene.apply(&bad).is_err());
        bad[0] = 20.;
        assert!(scene.apply(&bad).is_err());
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    #[test]
    fn viewer_reset_restores_the_current_scene_camera_only_after_a_move() {
        let mut scene = Scene::sample();
        let mut authored = [0.; 16];
        authored[0] = 6.;
        authored[2..8].copy_from_slice(&[1., 3., 4., 0., 1., 0.]);
        authored[14] = 42.;
        // Built-in lantern, a scripted camera, then a scene reload without a camera.
        for packet in [&[][..], &authored, &[0.; 16]] {
            scene.apply(packet).unwrap();
            let pose = scene.camera;
            let count = scene.world.len();
            scene.reset = false;
            scene.camera.orbit([83., 12., 70., 0.]);
            assert_ne!(scene.camera.eye, pose.eye);
            scene.reset_camera();
            assert_eq!(scene.camera.eye, pose.eye);
            assert_eq!(scene.camera.focus, pose.focus);
            assert_eq!(scene.camera.fov, pose.fov);
            assert_eq!(scene.world.len(), count);
            assert!(scene.reset);
            scene.reset = false;
            scene.reset_camera();
            assert!(!scene.reset);
        }
        assert_eq!(scene.camera.eye, Camera::default().eye);
    }
    #[test]
    fn orbit_returns_to_the_same_view_and_stays_finite_at_the_poles() {
        let mut camera = Camera::default();
        let original = camera.eye;
        for input in [[2., 0.5, -4., 0.], [-2., -0.5, 4., 0.]] {
            for _ in 0..12 {
                camera.orbit(input);
            }
        }
        assert!(original.distance(camera.eye) < 1e-6);
        let before = camera.eye;
        camera.orbit([0.; 4]);
        assert_eq!(camera.eye, before);
        for sign in [-1., 1.] {
            camera.eye = camera.focus + sign * Vec3::Y;
            camera.orbit([1., sign * 100., 0., 0.]);
            let direction = camera.eye - camera.focus;
            assert!(direction.is_finite() && direction.y * sign > 0.99);
            assert!(direction.cross(Vec3::Y).length() > 0.01);
        }
    }

    #[test]
    fn batch_update_and_delete() {
        let mut s = Scene::default();
        let mut p = [0.; 48];
        p[16] = 1.;
        p[17] = 1.;
        p[32] = 7.;
        p[33] = 1.;
        p[34] = 5.;
        s.apply(&p).unwrap();
        assert_eq!(s.world.len(), 1);
        assert_eq!(
            s.world
                .get::<&Object>(s.ids[&1])
                .unwrap()
                .transform
                .w_axis
                .x,
            5.
        );
        p[0] = 8.;
        p[1] = 1.;
        s.apply(&p[..16]).unwrap();
        assert!(s.world.is_empty());
        assert!(s.apply(&p[..3]).is_err());
    }
    #[test]
    fn model_path_is_measured_in_utf8_bytes() {
        let name = "assets/ışık.glb";
        let mut packet = vec![0.; 16];
        packet[0] = 5.;
        packet[1] = 42.;
        packet[5..8].fill(1.);
        packet[15] = name.len() as f32;
        packet.extend(name.bytes().map(f32::from));
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[4] = 4.;
        camera[6] = 2.;
        camera[14] = 38.;
        packet.extend(camera);
        let mut scene = Scene::default();
        scene.apply(&packet).unwrap();
        let object = scene.world.get::<&Object>(scene.ids[&42]).unwrap();
        assert_eq!(object.shape, Shape::Model(name.into()));
        assert_eq!(scene.camera.fov, 38.);
        assert_eq!(scene.camera.focus.y, 2.);
    }

    fn model(id: f32) -> Vec<f32> {
        let path = "assets/animation/crane.glb";
        let mut packet = vec![0.; 16];
        packet[0] = 5.;
        packet[1] = id;
        packet[5..8].fill(1.);
        packet[15] = path.len() as f32;
        packet.extend(path.bytes().map(f32::from));
        packet
    }

    fn animation(id: f32, clip: &str, params: [f32; 3]) -> Vec<f32> {
        let mut packet = vec![0.; 16];
        packet[0] = 9.;
        packet[1] = id;
        packet[2..5].copy_from_slice(&params);
        packet[15] = clip.len() as f32;
        packet.extend(clip.bytes().map(f32::from));
        packet
    }

    fn play(id: f32, clip: &str, fade: f32) -> Vec<f32> {
        let mut packet = animation(id, clip, [fade, 0., 0.]);
        packet[0] = 10.;
        packet
    }

    #[test]
    fn play_without_initial_animation_preserves_utf8_and_adjacent_transform() {
        let mut scene = Scene::default();
        let far = DVec3::new(60_000.000_5, 1.25, -80_000.000_5);
        let clip = "Süzülüş 🪶";
        scene.apply(&model(1.)).unwrap();
        let entity = scene.ids[&1];
        assert!(!scene.world.satisfies::<&Playback>(entity).unwrap());
        scene
            .apply(&[play(1., clip, 123.5), wide(7, far, DVec3::ZERO)].concat())
            .unwrap();
        let position = scene.world.get::<&Object>(entity).unwrap().position;
        assert!(position.distance(far) < 1e-8);
        {
            let playback = scene.world.get::<&Playback>(entity).unwrap();
            assert_eq!(playback.target(), None);
            assert_eq!(playback.requested(), Some((clip, 123.5)));
        }
        let mut delete = vec![0.; 16];
        delete[..2].copy_from_slice(&[8., 1.]);
        scene
            .apply(&[wide(7, far, DVec3::ZERO), play(1., "Flight", 0.), delete].concat())
            .unwrap();
        assert!(scene.world.is_empty() && scene.ids.is_empty());
        assert!(scene.apply(&play(1., clip, 0.)).is_err());
    }

    #[test]
    fn play_keeps_the_authored_clip_and_only_the_last_request_per_model() {
        let mut scene = Scene::default();
        let initial = animation(1., "Flight", [0.83, 0.91, 1.]);
        let packet = [
            model(1.),
            initial.clone(),
            model(2.),
            play(1., "Glide", 0.35),
            play(2., "Glide", 0.35),
            play(1., "İniş", 0.),
        ]
        .concat();
        scene.apply(&packet).unwrap();
        // Opcode 9 initializes a clock once. Only 10 may change the selection.
        assert!(scene.apply(&initial).is_err());
        let lead = scene.world.get::<&Playback>(scene.ids[&1]).unwrap();
        let second = scene.world.get::<&Playback>(scene.ids[&2]).unwrap();
        assert_eq!(lead.target(), Some("Flight"));
        assert_eq!(lead.requested(), Some(("İniş", 0.)));
        assert_eq!(second.target(), None);
        assert_eq!(second.requested(), Some(("Glide", f64::from(0.35_f32))));
    }

    #[test]
    fn play_rejects_bad_targets_precision_fade_and_names_before_mutating_playback() {
        let mut scene = Scene::default();
        let valid = play(1., "A", 0.5);
        assert!(scene.apply(&valid).is_err());
        scene.apply(&wide(1, DVec3::ZERO, DVec3::ZERO)).unwrap();
        assert!(scene.apply(&valid).is_err());
        scene.apply(&model(1.)).unwrap();
        let entity = scene.ids[&1];
        let mut flagged = valid.clone();
        flagged[0] = 26.;
        flagged.splice(16..16, [0.; 3]);
        assert!(scene.apply(&flagged).is_err());
        assert!(scene.apply(&play(1., "   ", 0.)).is_err());
        assert!(!scene.world.satisfies::<&Playback>(entity).unwrap());
        scene.apply(&valid).unwrap();
        for (slot, value) in [
            (2, -0.1),
            (2, f32::INFINITY),
            (2, f32::NAN),
            (3, 1.), // Reserved, unlike the speed field in opcode 9.
            (4, 1.),
            (14, 1.),
            (15, 0.),
            (15, 0.5),
            (15, 2.), // Truncated name.
            (16, -1.),
            (16, 65.5),
            (16, 256.),
            (16, f32::NAN),
            (16, 255.), // Invalid UTF-8.
        ] {
            let mut bad = play(1., "B", 0.);
            bad[slot] = value;
            assert!(scene.apply(&bad).is_err(), "slot {slot}, value {value}");
            let playback = scene.world.get::<&Playback>(entity).unwrap();
            assert_eq!(playback.requested(), Some(("A", 0.5)));
        }
    }

    fn sample(scene: &Scene, id: u32, duration: f32, dt: f32) -> f32 {
        scene
            .world
            .get::<&mut Playback>(scene.ids[&id])
            .unwrap()
            .sample_time(duration, dt)
    }

    #[test]
    fn animation_packet_keeps_utf8_names_and_independent_model_clocks() {
        let mut scene = Scene::default();
        let packet = [
            model(1.),
            animation(1., "Uçuş", [1.5, 2., 1.]),
            model(2.),
            animation(2., "Uçuş", [0.25, 1., 0.]),
        ]
        .concat();
        scene.apply(&packet).unwrap();
        assert_eq!(
            scene
                .world
                .get::<&Playback>(scene.ids[&1])
                .unwrap()
                .target(),
            Some("Uçuş")
        );
        // Sample the authored offset before advancing. Only the first model loops.
        assert_eq!(sample(&scene, 1, 2., 0.25), 1.5);
        assert_eq!(sample(&scene, 2, 2., 0.25), 0.25);
        assert_eq!(sample(&scene, 1, 2., 3.25), 0.);
        assert_eq!(sample(&scene, 2, 2., 3.25), 0.5);
        assert_eq!(sample(&scene, 1, 2., 1.), 0.5);
        assert_eq!(sample(&scene, 2, 2., 1.), 2.);
        assert_eq!(sample(&scene, 2, 2., 1.), 2.);
    }

    #[test]
    fn animation_holds_paused_and_zero_duration_clips() {
        let mut scene = Scene::default();
        scene
            .apply(
                &[
                    model(1.),
                    animation(1., "Flight", [100_000.25, 0., 1.]),
                    model(2.),
                    animation(2., "SingleKey", [1., 1., 1.]),
                ]
                .concat(),
            )
            .unwrap();
        for dt in [0., 1., 30.] {
            assert_eq!(sample(&scene, 1, 2., dt), 0.25);
            assert_eq!(sample(&scene, 2, 0., dt), 0.);
        }
    }

    #[test]
    fn animation_rejects_invalid_targets_headers_and_clip_bytes() {
        let mut scene = Scene::default();
        let valid = animation(1., "A", [0., 1., 1.]);
        assert!(scene.apply(&valid).is_err());
        let mut cube = [0.; 16];
        cube[..2].copy_from_slice(&[1., 1.]);
        cube[5..8].fill(1.);
        scene.apply(&cube).unwrap();
        assert!(scene.apply(&valid).is_err());
        scene.apply(&model(1.)).unwrap();
        for (slot, value) in [
            (0, 25.), // Position residuals must never follow opcode 9.
            (2, -1.),
            (3, -1.),
            (3, f32::INFINITY),
            (4, 0.5),
            (15, 0.),
            (15, 1.5),
            (15, 2.),
            (16, -1.),
            (16, 0.5),
            (16, 256.),
            (16, f32::NAN),
            (16, 255.), // Invalid UTF-8.
            (16, 32.),  // Whitespace only.
        ] {
            let mut bad = valid.clone();
            bad[slot] = value;
            assert!(scene.apply(&bad).is_err(), "slot {slot}, value {value}");
            assert!(!scene.world.satisfies::<&Playback>(scene.ids[&1]).unwrap());
        }
        scene.apply(&valid).unwrap();
        assert!(scene.apply(&valid).is_err());
    }

    #[test]
    fn animation_clock_is_discarded_on_delete_replacement_and_reset() {
        let mut scene = Scene::default();
        let spawn = [model(1.), animation(1., "Flight", [0.25, 1., 1.])].concat();
        let mut delete = [0.; 16];
        delete[..2].copy_from_slice(&[8., 1.]);
        for command in [delete.to_vec(), model(1.), vec![0.; 16]] {
            scene.apply(&spawn).unwrap();
            assert_eq!(sample(&scene, 1, 2., 1.), 0.25);
            assert_eq!(sample(&scene, 1, 2., 0.), 1.25);
            scene.apply(&command).unwrap();
            assert_eq!(scene.world.query_mut::<&Playback>().into_iter().count(), 0);
        }
        assert!(scene.ids.is_empty());
        assert!(scene.world.is_empty());
    }
}
