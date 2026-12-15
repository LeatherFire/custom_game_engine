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

/// Sound identity is scoped to the scene generation, independent of model IDs.
#[derive(Debug)]
pub(crate) struct Sound {
    pub id: u32,
    pub follow: Option<Entity>,
    pub path: String,
    pub clip: Option<String>,
    pub looping: bool,
    /// Last transport position of a loop across a lost output device.
    pub resume_at: f64,
    pub queued_seconds: f32,
    /// Seconds, speed and weight at the rendered pose, before clocks advance.
    pub sample: Option<(f64, f64, f32)>,
}

fn valid_sound_path(path: &str) -> bool {
    path.starts_with("assets/")
        && !path.contains(['\\', ':', '%', '?', '#'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|part| {
            !matches!(part, "" | "." | "..")
                && part.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}') == part
        })
        && path
            .rsplit('/')
            .next()
            .and_then(|name| name.rsplit_once('.'))
            .is_some_and(|(stem, ext)| !stem.is_empty() && ext.eq_ignore_ascii_case("wav"))
}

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
    // Only edited instances allocate an inner map. Source materials stay shared.
    pub(crate) paint: HashMap<u32, HashMap<u32, Vec3>>,
    pub(crate) repainted: bool,
    pub(crate) sounds: Vec<Sound>,
    pub(crate) audio_generation: u64,
    last_sound_id: u32,
    pub(crate) physics: Option<Box<Physics>>,
    player: Option<Box<Player>>,
    pub(crate) hidden_avatar: Option<Entity>,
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
    pub(crate) wants_movement: bool,
    /// Geometry or shadow-map centre changed. The renderer tracks sun
    /// changes separately so they never invalidate the ground/sky AO layer.
    pub dirty: bool,
    pub models_changed: bool,
}

// The visual and camera consume the resolved pose. Replacing the kinematic
// motor with a dynamic body need not change either consumer.
struct Player {
    avatar: Entity,
    movement: [f32; 2],
    elevation: f64,
    follow: crate::follow::Follow,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            world: World::new(),
            ids: HashMap::new(),
            paint: HashMap::new(),
            repainted: false,
            sounds: Vec::new(),
            audio_generation: 0,
            last_sound_id: 0,
            physics: None,
            player: None,
            hidden_avatar: None,
            camera: Camera::default(),
            origin: DVec3::ZERO,
            anchor: None,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            camera_home: Camera::default(),
            sun: Vec3::new(-2.8, 3.3, 3.6).normalize(),
            power: 1.,
            reset: true,
            wants_movement: false,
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

    fn spawn_player(&mut self, feet: DVec3) -> Result<(), String> {
        if self.player.is_some() {
            return Err("A scene can have only one controlled character".into());
        }
        self.physics.get_or_insert_default().set_character(feet);
        let transform = Mat4::from_rotation_translation(
            Quat::from_rotation_y(std::f32::consts::PI),
            (feet - self.origin).as_vec3(),
        );
        // Private visual. Its reserved sort key cannot overlap a float32 game ID.
        let avatar = self.world.spawn((
            Object {
                id: u32::MAX,
                lod: 0,
                shape: Shape::Model("assets/animation/walker.glb".into()),
                position: feet,
                transform,
                previous: transform,
                color: Vec3::ONE,
                metallic: 1.,
                roughness: 1.,
            },
            Playback::new(Some("Idle".into()), 0., 1., true),
        ));
        self.player = Some(Box::new(Player {
            avatar,
            movement: [0.; 2],
            elevation: feet.y,
            follow: crate::follow::Follow::new(feet),
        }));
        self.wants_movement = true;
        self.models_changed = true;
        self.dirty = true;
        Ok(())
    }

    pub(crate) fn controlled_avatar(&self) -> Option<Entity> {
        self.player.as_ref().map(|p| p.avatar)
    }

    pub fn update_view(&mut self, input: [f32; 4], dt: f32) {
        let Some(player) = &mut self.player else {
            self.camera.orbit(input);
            self.follow_viewer();
            self.advance_physics(dt);
            return;
        };
        let physics = self.physics.as_mut().expect("missing character world");
        let direction = player.follow.steer(input, player.movement, dt);
        physics.drive(direction);
        self.dirty |= physics.advance(&mut self.world, self.origin, dt);
        let pose = physics.character().expect("missing character pose");
        // A capsule can mount a whole stair in one physics tick. Let the
        // pelvis travel over several frames while the feet sample actual treads.
        let mut feet = pose.feet;
        if pose.grounded {
            let lag = (player.elevation - feet.y) * (-20. * f64::from(dt.max(0.))).exp();
            if lag.abs() > 1e-6 {
                feet.y += lag.clamp(-0.18, 0.18);
            }
        }
        player.elevation = feet.y;
        let yaw = pose.facing.x.atan2(pose.facing.z) as f32;
        let avatar = player.avatar;
        {
            let (object, playback) = self
                .world
                .query_one_mut::<(&mut Object, &mut Playback)>(avatar)
                .expect("missing character visual");
            playback.walk(pose.distance, pose.speed, pose.grounded, dt);
            let transform = Mat4::from_rotation_translation(
                Quat::from_rotation_y(yaw),
                (feet - self.origin).as_vec3(),
            );
            self.dirty |= transform != object.transform;
            object.position = feet;
            object.transform = transform;
        }
        let (eye, focus, fov) = player.follow.update(pose, physics, dt);
        self.hidden_avatar = player.follow.hide_avatar().then_some(avatar);
        self.center_on(eye);
        self.camera = Camera {
            eye: (eye - self.origin).as_vec3(),
            focus: (focus - self.origin).as_vec3(),
            fov,
        };
    }

    fn despawn(&mut self, entity: Entity) {
        if !self.paint.is_empty()
            && let Ok(o) = self.world.get::<&Object>(entity)
        {
            self.paint.remove(&o.id);
        }
        self.sounds.retain(|s| s.follow != Some(entity));
        if let Some(physics) = &mut self.physics {
            physics.remove(entity);
            if physics.is_empty() {
                self.physics = None;
            }
        }
        let _ = self.world.despawn(entity);
    }

    pub(crate) fn object(&self, id: u32) -> Option<hecs::Ref<'_, Object>> {
        self.world.get::<&Object>(*self.ids.get(&id)?).ok()
    }

    fn paint_node(&mut self, c: &[f32]) -> Result<(), String> {
        // These IDs occupy single f32 slots, just like model creation.
        let uint = |x: f32| (0.0..=16_777_215.).contains(&x) && x.fract() == 0.;
        if c[0] != 13.
            || !uint(c[1])
            || c[1] == 0.
            || !uint(c[2])
            || !matches!(c[3], 0. | 1.)
            || c[4..9].iter().chain(&c[12..]).any(|&x| x != 0.)
            || c[9..12].iter().any(|&x| !(0.0..=c[3]).contains(&x))
        {
            return Err("Invalid part color command".into());
        }
        let (id, node) = (c[1] as u32, c[2] as u32);
        if !matches!(
            self.object(id).ok_or("Missing paint target")?.shape,
            Shape::Model(_) | Shape::Lantern
        ) {
            return Err("Expected model for part color".into());
        }
        if c[3] == 1. {
            let color = Vec3::from_slice(&c[9..]).map(linear);
            let old = self.paint.entry(id).or_default().insert(node, color);
            self.repainted |= old != Some(color);
        } else if let Some(colors) = self.paint.get_mut(&id) {
            self.repainted |= colors.remove(&node).is_some();
            if colors.is_empty() {
                self.paint.remove(&id);
            }
        }
        Ok(())
    }

    fn add_sound<'a>(&mut self, c: &[f32], packet: &'a [f32]) -> Result<&'a [f32], String> {
        // Counts are in UTF-8 bytes. The shared f32 packet can carry all
        // integers in this range exactly. Sound commands have no residuals.
        if c[0] != 11.
            || !matches!(c[2], 0. | 1.)
            || [c[1], c[3], c[15]]
                .iter()
                .any(|v| !(0.0..=16_777_215.).contains(v) || v.fract() != 0.)
            || c[3] >= c[15]
            || c[4..15].iter().any(|&v| v != 0.)
        {
            return Err("Invalid sound command".into());
        }
        let (payload, rest) = packet
            .split_at_checked(c[15] as usize)
            .ok_or("Truncated sound command")?;
        if payload
            .iter()
            .any(|v| !(0.0..=255.).contains(v) || v.fract() != 0.)
        {
            return Err("Invalid sound payload bytes".into());
        }
        let (path, clip) = payload.split_at(payload.len() - c[3] as usize);
        let text = |bytes: &[f32]| {
            String::from_utf8(bytes.iter().map(|&v| v as u8).collect())
                .map_err(|_| "Invalid UTF-8 in sound command")
        };
        let path = text(path)?;
        if !valid_sound_path(&path) {
            return Err("Expected a WAV file under assets/".into());
        }
        let follow = match c[1] as u32 {
            0 => None,
            id => Some(*self.ids.get(&id).ok_or("Missing sound target")?),
        };
        let looping = c[2] == 1.;
        let clip = if clip.is_empty() {
            None
        } else {
            let clip = text(clip)?;
            let entity = follow.ok_or("Clip sound requires a model")?;
            if looping
                || clip.trim().is_empty()
                || !matches!(
                    self.world.get::<&Object>(entity).unwrap().shape,
                    Shape::Model(_) | Shape::Lantern
                )
            {
                return Err("Expected a non-looping clip sound on a model".into());
            }
            Some(clip)
        };
        self.last_sound_id = self
            .last_sound_id
            .checked_add(1)
            .ok_or("Sound ID space exhausted")?;
        self.sounds.push(Sound {
            id: self.last_sound_id,
            follow,
            path,
            clip,
            looping,
            resume_at: 0.,
            queued_seconds: 0.,
            sample: None,
        });
        Ok(rest)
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
        if let Some(player) = &mut self.player
            && let Some(pose) = self.physics.as_ref().and_then(|p| p.character())
        {
            player.follow.reset(pose.feet);
            self.reset = true;
            return;
        }
        if self.camera != self.camera_home {
            self.camera = self.camera_home;
            // Treat this jump as a cut so TAA cannot blend the previous view.
            self.reset = true;
        }
    }
    // A hot-reload candidate must be self-contained. Parsing its first packet
    // directly into the live scene could reset it before a later command fails.
    #[cfg(any(target_os = "macos", target_arch = "wasm32"))]
    pub(crate) fn validate_reload(packet: &[f32]) -> Result<(), String> {
        if packet.first() != Some(&0.) {
            return Err("The new game must start with a scene reset".into());
        }
        Self::default().apply(packet)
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
                if !matches!(op, 1 | 2 | 3 | 5 | 6 | 7 | 14) {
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
                    // Only a new game packet resets audio. Camera cuts,
                    // asset uploads and resizes can reset visual history.
                    *self = Self {
                        audio_generation: self.audio_generation.wrapping_add(1),
                        ..Self::default()
                    };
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
                11 => packet = self.add_sound(c, packet)?,
                // The game takes WASD when it first reads input.move. Only
                // a scene reset releases it, independent of camera history.
                12 if c[0] == 12. && c[1..].iter().all(|&n| n == 0.) => {
                    self.wants_movement = true;
                }
                13 => self.paint_node(c)?,
                14 if matches!(c[0], 14. | 30.)
                    && c[1] == 0.
                    && c[5..].iter().all(|&n| n == 0.) =>
                {
                    self.spawn_player(position)?;
                }
                // An edge, including release. No resending a held stick and no
                // per-frame transform for the player or the camera.
                15 if c[0] == 15.
                    && c[1] == 0.
                    && c[4..].iter().all(|&n| n == 0.)
                    && c[2] * c[2] + c[3] * c[3] <= 1. + f32::EPSILON =>
                {
                    self.player
                        .as_mut()
                        .ok_or("No controlled character")?
                        .movement = [c[2], c[3]];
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

    #[test]
    fn movement_claim_lives_until_game_reset_and_rejects_malformed_headers() {
        let mut scene = Scene::default();
        let mut claim = [0.; 16];
        claim[0] = 12.;
        assert!(!scene.wants_movement);
        scene.apply(&claim).unwrap();
        scene.apply(&[]).unwrap();
        assert!(scene.wants_movement);
        scene.apply(&[0.; 16]).unwrap();
        assert!(!scene.wants_movement);
        for (index, value) in [(0, 12.5), (0, 28.), (1, 1.), (13, 1.), (15, 1.)] {
            let mut malformed = claim;
            malformed[index] = value;
            assert!(scene.apply(&malformed).is_err());
            assert!(!scene.wants_movement);
        }
    }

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
    fn walking_keeps_camera_and_avatar_together_across_world_origin_changes() {
        fn route(offset: DVec3) -> Vec<(Vec3, Vec3)> {
            let mut scene = Scene::default();
            let start = offset + DVec3::new(0.003, 0., -0.001);
            let mut spawn = wide(14, start, DVec3::ZERO);
            spawn[1] = 0.;
            spawn[5..8].fill(0.);
            let mut floor = wide(3, offset, DVec3::ZERO);
            floor[5..8].copy_from_slice(&[200., 1., 200.]);
            floor[14] = 1.;
            scene.apply(&spawn).unwrap();
            scene.apply(&floor).unwrap();
            let mut movement = [0_f32; 16];
            movement[0] = 15.;
            movement[3] = -1.;
            scene.apply(&movement).unwrap();
            let mut frames = Vec::new();
            let mut last = start;
            for i in 0..1500 {
                if i == 1440 {
                    movement[3] = 0.;
                    scene.apply(&movement).unwrap();
                }
                scene.update_view([0.; 4], 1. / 60.);
                let entity = scene.player.as_ref().unwrap().avatar;
                let object = scene.world.get::<&Object>(entity).unwrap();
                let shown = object.transform.w_axis.truncate();
                let pose = scene.physics.as_ref().unwrap().character().unwrap();
                assert!(object.position.distance(pose.feet) < 0.001);
                assert!((scene.origin + shown.as_dvec3()).distance(object.position) < 0.000005);
                assert!(object.transform.z_axis.z < -0.9999);
                if (30..1440).contains(&i) {
                    assert!(
                        (last.z - pose.feet.z - 1.65 / 60.).abs() < 0.00005,
                        "frame {i} {pose:?}"
                    );
                }
                last = pose.feet;
                frames.push((shown, scene.camera.eye));
            }
            assert!(last.distance(start) > 39.);
            assert_eq!(scene.origin.z, offset.z - 48.);
            assert!(scene.physics.as_ref().unwrap().character().unwrap().speed < 1e-7);
            frames
        }
        let far = DVec3::new(60_000., 0., -80_000.);
        for ((a, eye), (b, other)) in route(DVec3::ZERO).into_iter().zip(route(far)) {
            assert!(a.distance(b) < 0.000005 && eye.distance(other) < 0.000005);
        }
    }

    #[test]
    fn player_checks_wire_and_releases_ownership_on_scene_change() {
        let mut scene = Scene::default();
        let mut spawn = [0.; 16];
        spawn[0] = 14.;
        let mut input = [0.; 16];
        input[0] = 15.;
        assert!(scene.apply(&input).is_err());
        for (slot, value) in [(0, 14.5), (0, 30.), (1, 1.), (6, 1.), (2, f32::NAN)] {
            let mut malformed = spawn;
            malformed[slot] = value;
            assert!(scene.apply(&malformed).is_err());
        }
        scene.apply(&spawn).unwrap();
        assert!(scene.apply(&spawn).is_err());
        assert!(scene.wants_movement);
        for (slot, value) in [(0, 15.5), (0, 31.), (1, 1.), (4, 1.), (2, 1.1)] {
            let mut malformed = input;
            malformed[slot] = value;
            assert!(scene.apply(&malformed).is_err());
        }
        input[2..4].fill(1.);
        assert!(scene.apply(&input).is_err());
        input[2..4].fill(std::f32::consts::FRAC_1_SQRT_2);
        scene.apply(&input).unwrap();
        scene.apply(&[0.; 16]).unwrap();
        assert!(!scene.wants_movement && scene.player.is_none() && scene.physics.is_none());
        assert!(scene.world.is_empty());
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

    #[test]
    fn paint_is_sparse_and_ends_with_the_instance() {
        let mut s = Scene::default();
        s.apply(&model(1.)).unwrap();
        s.apply(&model(2.)).unwrap();
        s.dirty = false;
        let mut cmd = [0.; 16];
        cmd[..4].copy_from_slice(&[13., 1., 0., 1.]);
        cmd[10] = 0.5;
        s.apply(&cmd).unwrap();
        assert_eq!(s.paint[&1][&0], Vec3::Y * linear(0.5));
        assert!(!s.paint.contains_key(&2) && s.repainted && !s.dirty);
        s.repainted = false;
        s.apply(&cmd).unwrap();
        assert!(!s.repainted);
        let mut clear = cmd;
        clear[3] = 0.;
        assert!(s.apply(&clear).is_err());
        clear[10] = 0.;
        s.apply(&clear).unwrap();
        assert!(s.paint.is_empty() && s.repainted);
        for (k, bad) in [
            (0, 13.5),
            (0, 29.),
            (1, 3.),
            (1, 1.5),
            (2, -1.),
            (2, 0.3),
            (2, 16_777_216.),
            (3, 2.),
            (5, 1.),
            (11, 1.1),
            (15, 1.),
        ] {
            let mut packet = cmd;
            packet[k] = bad;
            assert!(s.apply(&packet).is_err());
        }
        assert!(s.paint.is_empty());
        s.apply(&cmd).unwrap();
        s.apply(&model(1.)).unwrap();
        assert!(s.paint.is_empty());
        s.apply(&cmd).unwrap();
        s.apply(&[0.; 16]).unwrap();
        assert!(s.paint.is_empty());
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

    fn sound(follow: f32, path: &str, clip: &str, looping: bool) -> Vec<f32> {
        let mut packet = vec![0.; 16];
        packet[..4].copy_from_slice(&[11., follow, f32::from(looping), clip.len() as f32]);
        packet[15] = (path.len() + clip.len()) as f32;
        packet.extend(path.bytes().chain(clip.bytes()).map(f32::from));
        packet
    }

    #[test]
    fn sound_packet_keeps_utf8_and_follows_the_entity_across_origin_changes() {
        let mut scene = Scene::default();
        let path = "assets/audio/Kanat vuruşu.WAV";
        let clip = "Süzülüş 🪶";
        let far = DVec3::new(60_000.000_5, 1.25, -80_000.000_5);
        let packet = [
            model(1.),
            sound(1., path, clip, false),
            wide(7, far, DVec3::ZERO),
            sound(0., "assets/wind.wav", "", true),
            wide(6, far + DVec3::Z * 4., far),
        ]
        .concat();
        scene.apply(&packet).unwrap();
        assert_eq!(scene.sounds.len(), 2);
        let wing = &scene.sounds[0];
        assert_eq!((wing.id, wing.follow), (1, Some(scene.ids[&1])));
        assert_eq!(wing.path, path);
        assert_eq!(wing.clip.as_deref(), Some(clip));
        assert!(!wing.looping && wing.sample.is_none());
        let wind = &scene.sounds[1];
        assert!(wind.looping && wind.follow.is_none() && wind.clip.is_none());
        let generation = scene.audio_generation;
        scene.reset = true;
        scene.apply(&wide(6, far + DVec3::X * 80., far)).unwrap();
        assert_eq!(scene.audio_generation, generation);
        let object = scene
            .world
            .get::<&Object>(scene.sounds[0].follow.unwrap())
            .unwrap();
        assert!(object.position.distance(far) < 1e-8);
    }

    #[test]
    fn sound_ids_survive_deletions_but_reload_starts_a_new_generation() {
        let mut scene = Scene::default();
        let ambient = sound(0., "assets/wind.wav", "", true);
        let attached = sound(1., "assets/bell.wav", "", false);
        scene
            .apply(
                &[
                    wide(1, DVec3::ZERO, DVec3::ZERO),
                    ambient.clone(),
                    attached.clone(),
                ]
                .concat(),
            )
            .unwrap();
        let mut remove = [0.; 16];
        remove[..2].copy_from_slice(&[8., 1.]);
        scene.apply(&remove).unwrap();
        assert_eq!(scene.sounds.len(), 1);
        assert_eq!(scene.sounds[0].id, 1);
        scene.apply(&[model(1.), attached].concat()).unwrap();
        assert_eq!(scene.sounds[1].id, 3);
        scene.apply(&model(1.)).unwrap();
        assert_eq!(scene.sounds.len(), 1);
        let generation = scene.audio_generation;
        scene.apply(&[vec![0.; 16], ambient].concat()).unwrap();
        assert_ne!(scene.audio_generation, generation);
        assert_eq!(scene.sounds.len(), 1);
        assert_eq!(scene.sounds[0].id, 1);
        let generation = scene.audio_generation;
        scene.apply(&[0.; 16]).unwrap();
        assert!(scene.sounds.is_empty());
        assert_ne!(scene.audio_generation, generation);
    }

    #[test]
    fn sound_rejects_escaped_paths_and_invalid_clip_targets() {
        let mut scene = Scene::default();
        for path in [
            "x.wav",
            "/assets/x.wav",
            "assets//x.wav",
            "assets/./x.wav",
            "assets/../x.wav",
            "assets/dir\\x.wav",
            "assets/%2e%2e/x.wav",
            "assets/a?x.wav",
            "assets/a#x.wav",
            "assets/a:b.wav",
            "assets/ a/x.wav",
            "assets/a /x.wav",
            "assets/x\0.wav",
            "assets/.wav",
            "assets/x.mp3",
        ] {
            assert!(scene.apply(&sound(0., path, "", false)).is_err(), "{path}");
        }
        let path = "assets/audio/x.wav";
        assert!(scene.apply(&sound(1., path, "", true)).is_err());
        assert!(scene.apply(&sound(0., path, "Fly", false)).is_err());
        scene.apply(&wide(1, DVec3::ZERO, DVec3::ZERO)).unwrap();
        assert!(scene.apply(&sound(1., path, "Fly", false)).is_err());
        scene.apply(&model(1.)).unwrap();
        assert!(scene.apply(&sound(1., path, "Fly", true)).is_err());
        assert!(scene.apply(&sound(1., path, "  ", false)).is_err());
        assert!(scene.sounds.is_empty());
    }

    #[test]
    fn sound_rejects_malformed_headers_and_split_utf8_before_allocating_an_id() {
        let mut scene = Scene::default();
        scene.apply(&model(1.)).unwrap();
        let valid = sound(1., "assets/x.wav", "İ", false);
        for (slot, value) in [
            (0, 27.),
            (0, 11.5),
            (1, -1.),
            (1, 1.5),
            (2, 2.),
            (3, 0.5),
            (3, 1.),
            (3, valid[15]),
            (4, 1.),
            (14, 1.),
            (15, 1.5),
            (15, valid[15] + 1.),
            (16, -1.),
            (16, 97.5),
            (16, f32::NAN),
            (16, 256.),
            (valid.len() - 1, 255.),
        ] {
            let mut bad = valid.clone();
            bad[slot] = value;
            assert!(scene.apply(&bad).is_err(), "slot {slot}, value {value}");
        }
        assert!(scene.sounds.is_empty());
        scene.apply(&valid).unwrap();
        assert_eq!(scene.sounds[0].id, 1);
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
