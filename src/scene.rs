//! One packet per frame. IDs belong to the game, entity generations to Rust.
use crate::{
    game::{self, Body, Command, Commands, Transform},
    physics::{BodySpec, Physics},
};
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

pub const MAX_LIGHTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LightKind {
    Point,
    Spot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalLight {
    pub id: u32,
    pub kind: LightKind,
    /// Absolute world position in metres (f64 for 100 km precision).
    pub position: DVec3,
    /// Normalized direction the beam points toward (for spot lights).
    pub direction: Vec3,
    /// Linear RGB color.
    pub color: Vec3,
    pub intensity: f32,
    pub range: f32,
    /// Spot light outer half-angle in radians.
    pub outer_angle: f32,
    /// Soft cone edge ratio in [0, 1].
    pub penumbra: f32,
    pub shadow: bool,
}

pub(crate) use crate::skin::Playback;

#[derive(Clone, Copy, Debug)]
pub(crate) enum VehicleVoice {
    Layer(u32, crate::vehicle::VoiceKind),
    Hit(f64, f32),
}

/// Sound identity is scoped to the scene generation, independent of model IDs.
#[derive(Debug)]
pub(crate) struct Sound {
    pub vehicle: Option<VehicleVoice>,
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

pub(crate) fn valid_sound_path(path: &str) -> bool {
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

/// All rigid meshes belonging to the same chassis share one reflection origin.
#[derive(Clone, Copy)]
pub(crate) struct Assembly(pub Entity, pub u32);

pub struct Object {
    /// Stable batch tie-breaker, independent of ECS storage and camera distance.
    pub id: u32,
    /// Nonzero only on the shell of a vehicle with bound emissive materials.
    pub lamp_owner: u32,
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

mod camera_mount;
use camera_mount::{CameraMount, View};

#[derive(Clone, Copy, PartialEq)]
pub struct Camera {
    pub(crate) mount: Option<CameraMount>,
    pub eye: Vec3,
    pub focus: Vec3,
    pub fov: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            mount: None,
            eye: Vec3::new(1., 2.35, 6.85),
            focus: Vec3::new(0., 0.96, 0.),
            fov: 32.,
        }
    }
}

impl Camera {
    pub(crate) fn up(self, forward: Vec3) -> Vec3 {
        self.mount
            .map_or_else(|| crate::renderer::up(forward), |m| m.up)
    }

    pub fn orbit(&mut self, input: [f32; 4]) {
        self.orbit_with_limit(input, 120.);
    }
    fn orbit_with_limit(&mut self, [x, y, z, key]: [f32; 4], max: f64) {
        if x == 0. && y == 0. && z == 0. && key == 0. {
            return;
        }
        // The frozen editor can inspect a mounted view. Its home keeps the
        // attachment until the user returns or play resumes.
        self.mount = None;
        // One camera per frame. Keep orbital math in f64 until the final
        // position. Native and WASM f32 trig can differ by a bit that then
        // accumulates across inputs, shifting subpixel coverage on leaves.
        let [x, y, z, key] = [x, y, z, key].map(f64::from);
        let focus = self.focus.as_dvec3();
        let d = self.eye.as_dvec3() - focus;
        let radius = (d.length() * (z * 0.001).exp()).clamp(0.15, max);
        let phi = d.x.atan2(d.z) - x * 0.006 - key;
        let theta = (d.y.atan2(d.x.hypot(d.z)) + y * 0.006).clamp(-1.54, 1.54);
        let (az, cz) = phi.sin_cos();
        let (ay, cy) = theta.sin_cos();
        let direction = glam::DVec3::new(az * cy, ay, cz * cy);
        self.eye = (focus + radius * direction).as_vec3();
    }
}

mod documents;
mod vehicles;
pub struct Scene {
    pub(crate) documents: documents::Documents,
    pub(crate) ui: crate::ui::State,
    pub world: World,
    ids: HashMap<u32, Entity>,
    // Only edited instances allocate an inner map. Source materials stay shared.
    pub(crate) paint: HashMap<u32, HashMap<u32, Vec3>>,
    pub(crate) repainted: bool,
    pub(crate) lights: Vec<LocalLight>,
    pub(crate) lights_dirty: bool,
    pub(crate) sounds: Vec<Sound>,
    pub(crate) audio_generation: u64,
    pub(crate) last_sound_id: u32,
    pub(crate) physics: Option<Box<Physics>>,
    player: Option<Box<Player>>,
    pub(crate) checkpoint: Option<String>,
    pub(crate) hidden_avatar: Option<Entity>,
    #[cfg(feature = "editor")]
    pub(crate) editor_hidden: std::collections::HashSet<u32>,
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) editor_pick_locked: std::collections::HashSet<u32>,
    pub camera: Camera,
    pub(crate) camera_settings: game::CameraSettings,
    pub origin: DVec3,
    // Fixed reference for wind, lighting and material phase during a visit.
    anchor: Option<DVec3>,
    // Viewer input moves the live camera, never the pose authored by the scene.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    camera_home: (Camera, DVec3),
    #[cfg(all(target_os = "macos", feature = "editor"))]
    inspect_camera: bool,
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

// The original TS stream permits replacing IDs and skipping transforms for
// missing objects. Typed Rust buffers allocate their own unique IDs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CommandSource {
    TypeScript,
    Rust,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            documents: Default::default(),
            ui: Default::default(),
            world: World::new(),
            ids: HashMap::new(),
            paint: HashMap::new(),
            repainted: false,
            lights: Vec::new(),
            lights_dirty: false,
            sounds: Vec::new(),
            audio_generation: 0,
            last_sound_id: 0,
            physics: None,
            player: None,
            checkpoint: None,
            hidden_avatar: None,
            #[cfg(feature = "editor")]
            editor_hidden: Default::default(),
            #[cfg(all(target_os = "macos", feature = "editor"))]
            editor_pick_locked: Default::default(),
            camera: Camera::default(),
            camera_settings: game::CameraSettings::default(),
            origin: DVec3::ZERO,
            anchor: None,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            camera_home: (Camera::default(), DVec3::ZERO),
            #[cfg(all(target_os = "macos", feature = "editor"))]
            inspect_camera: false,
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
            lamp_owner: 0,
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
            lamp_owner: 0,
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
            mount: None,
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
        if !self.lights.is_empty() {
            self.lights_dirty = true;
        }
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn inspect_manual_camera(&mut self) {
        // Only the frozen native editor may orbit a game-owned camera.
        self.inspect_camera |= self.camera_settings.manual;
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn inspect_from(&mut self, eye: DVec3, target: DVec3, fov: f32, cut: bool) {
        // Rebase before reducing absolute positions to GPU precision. Keep the
        // camera authored by TS, so K can always return to it.
        self.center_on(eye);
        self.camera = Camera {
            mount: None,
            eye: (eye - self.origin).as_vec3(),
            focus: (target - self.origin).as_vec3(),
            fov,
        };
        self.inspect_camera = true;
        self.reset |= cut;
        self.dirty = true;
    }

    pub fn follow_viewer(&mut self) {
        self.center_on(self.origin + self.camera.eye.as_dvec3());
    }

    pub fn advance_physics(&mut self, dt: f32) {
        if let Some(physics) = &mut self.physics {
            self.dirty |= physics.advance(&mut self.world, self.origin, dt);
            self.finish_camera(None);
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
                lamp_owner: 0,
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
        // A start menu may pause simulation before the very first frame.
        if self.ui.paused {
            self.update_view([0.; 4], 0.);
        }
        self.models_changed = true;
        self.dirty = true;
        Ok(())
    }

    fn reset_character(&mut self, feet: DVec3) -> Result<(), String> {
        let player = self.player.as_mut().ok_or("No controlled character")?;
        self.physics
            .as_mut()
            .ok_or("No character physics")?
            .set_character(feet);
        player.follow = crate::follow::Follow::new(feet);
        player.elevation = feet.y;
        // Keep held input (the JS controller sends changes only).
        let (object, playback) = self
            .world
            .query_one_mut::<(&mut Object, &mut Playback)>(player.avatar)
            .map_err(|_| "Missing character visual")?;
        *playback = Playback::new(Some("Idle".into()), 0., 1., true);
        object.previous = Mat4::from_rotation_translation(
            Quat::from_rotation_y(std::f32::consts::PI),
            (feet - self.origin).as_vec3(),
        );
        self.dirty = true;
        self.reset = true;
        self.update_view([0.; 4], 0.);
        Ok(())
    }

    pub(crate) fn controlled_avatar(&self) -> Option<Entity> {
        self.player.as_ref().map(|p| p.avatar)
    }

    pub fn update_view(&mut self, input: [f32; 4], dt: f32) {
        #[cfg(all(target_os = "macos", feature = "editor"))]
        if self.inspect_camera {
            if dt == 0. {
                self.camera.orbit_with_limit(input, 400.);
                self.follow_viewer();
                return;
            }
            // A game may set up the vehicle view just once. Discard the
            // editor's temporary orbit on resume, before the next physics
            // step resolves the seat. A newer camera command sets a new home.
            if self.camera_home.0.mount.is_some() {
                self.reset_camera();
            }
            self.inspect_camera = false;
        }
        let Some(player) = &mut self.player else {
            if !self.camera_settings.manual {
                self.camera.orbit(input);
            }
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
            mount: None,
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

    #[cfg(all(target_os = "macos", feature = "editor"))]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn editor_spawn_object(
        &mut self,
        id: u32,
        shape: Shape,
        position: DVec3,
        size: Vec3,
        rotation: Quat,
        color: Vec3,
        metallic: f32,
        roughness: f32,
        fixed: bool,
    ) -> Result<Entity, String> {
        if !(1..=0xff_ffff).contains(&id)
            || self.ids.contains_key(&id)
            || self
                .world
                .query::<&Object>()
                .iter()
                .any(|(_, o)| o.id == id)
        {
            return Err("Duplicate or invalid entity ID".into());
        }
        let transform = Mat4::from_scale_rotation_translation(
            size,
            rotation,
            (position - self.origin).as_vec3(),
        );
        let entity = self.world.spawn((Object {
            id,
            lamp_owner: 0,
            lod: 0,
            shape: shape.clone(),
            position,
            transform,
            previous: transform,
            color,
            metallic,
            roughness,
        },));
        if fixed {
            let physics = self.physics.get_or_insert_default();
            if let Err(err) = physics.insert_fixed_rotated(entity, &shape, position, size, rotation)
            {
                let _ = self.world.despawn(entity);
                if physics.is_empty() {
                    self.physics = None;
                }
                return Err(err);
            }
        }
        self.ids.insert(id, entity);
        self.dirty = true;
        self.models_changed = true;
        Ok(entity)
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn editor_despawn_object(&mut self, entity: Entity, id: u32) -> Result<(), String> {
        let matches = self
            .world
            .get::<&Object>(entity)
            .ok()
            .is_some_and(|o| o.id == id);
        if !matches {
            return Err("Stale entity".into());
        }
        self.ids.remove(&id);
        self.despawn(entity);
        self.dirty = true;
        self.models_changed = true;
        Ok(())
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn editor_upsert_light(
        &mut self,
        light: LocalLight,
        expect_new: bool,
    ) -> Result<(), String> {
        if !(1..=0xff_ffff).contains(&light.id) {
            return Err("Invalid light ID".into());
        }
        let existing = self.lights.iter().position(|l| l.id == light.id);
        if expect_new && existing.is_some() {
            return Err("Duplicate light ID".into());
        }
        if !expect_new && existing.is_none() {
            return Err("Missing light".into());
        }
        if let Some(idx) = existing {
            self.lights[idx] = light;
        } else {
            self.lights.push(light);
        }
        self.lights_dirty = true;
        Ok(())
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn editor_remove_light(&mut self, id: u32) -> Result<(), String> {
        let idx = self
            .lights
            .iter()
            .position(|l| l.id == id)
            .ok_or("Missing light")?;
        self.lights.remove(idx);
        self.lights_dirty = true;
        Ok(())
    }

    pub(crate) fn light(&self, id: u32) -> Option<&LocalLight> {
        self.lights.iter().find(|l| l.id == id)
    }

    fn upsert_light(
        &mut self,
        source: CommandSource,
        id: u32,
        settings: game::LightSettings,
        is_spawn: bool,
    ) -> Result<(), String> {
        let game::LightSettings { light, shadow } = settings;
        if !(1..=0xff_ffff).contains(&id) {
            return Err("Invalid light ID".into());
        }
        let existing = self.lights.iter().position(|l| l.id == id);
        if source == CommandSource::Rust {
            if is_spawn && existing.is_some() {
                return Err(format!(
                    "Light {id} already exists. Reuse the game's Commands buffer"
                ));
            }
            if !is_spawn && existing.is_none() {
                return Err(format!("Missing light {id}"));
            }
        }
        let position = point(light.position)?;
        if light.color.into_iter().any(|c| !(0.0..=1.0).contains(&c)) {
            return Err("Light color must be in [0, 1]".into());
        }
        if !light.intensity.is_finite()
            || light.intensity < 0.
            || !light.range.is_finite()
            || light.range <= 0.
        {
            return Err("Light intensity must be >= 0 and range > 0".into());
        }
        let (direction, outer_angle, penumbra) = match light.kind {
            LightKind::Point => (Vec3::NEG_Y, 0., 0.),
            LightKind::Spot => {
                let dir = Vec3::from_array(light.direction)
                    .try_normalize()
                    .ok_or("Spot light direction must be nonzero")?;
                let max_angle = std::f32::consts::FRAC_PI_2 - 0.01;
                if !light.angle.is_finite()
                    || !(0.01..=max_angle).contains(&light.angle)
                    || !light.penumbra.is_finite()
                    || !(0.0..=1.0).contains(&light.penumbra)
                {
                    return Err(
                        "Spot light angle must be in (0, 90°) and penumbra in [0, 1]".into(),
                    );
                }
                (dir, light.angle, light.penumbra)
            }
        };
        let entry = LocalLight {
            id,
            kind: light.kind,
            position,
            direction,
            color: Vec3::from_array(light.color).map(linear),
            intensity: light.intensity,
            range: light.range,
            outer_angle,
            penumbra,
            shadow,
        };
        if let Some(idx) = existing {
            if self.lights[idx] != entry {
                self.lights[idx] = entry;
                self.lights_dirty = true;
            }
        } else {
            self.lights.push(entry);
            self.lights_dirty = true;
        }
        Ok(())
    }

    pub(crate) fn object(&self, id: u32) -> Option<hecs::Ref<'_, Object>> {
        self.world.get::<&Object>(*self.ids.get(&id)?).ok()
    }

    pub(crate) fn object_count(&self) -> usize {
        self.ids.len()
    }

    fn paint_node(&mut self, id: u32, node: u32, color: Option<[f32; 3]>) -> Result<(), String> {
        if id == 0 || node > 0xff_ffff {
            return Err("Invalid part color command".into());
        }
        if !matches!(
            self.object(id).ok_or("Missing paint target")?.shape,
            Shape::Model(_) | Shape::Lantern
        ) {
            return Err("Expected model for part color".into());
        }
        if let Some(rgb) = color {
            let color = Vec3::from_array(rgb).map(linear);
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

    fn add_sound(&mut self, request: game::Sound) -> Result<(), String> {
        let game::Sound {
            path,
            follow,
            looping,
            clip,
        } = request;
        if !valid_sound_path(&path) || path.len() + clip.as_ref().map_or(0, String::len) > 0xff_ffff
        {
            return Err("Expected a WAV file under assets/".into());
        }
        let follow = follow
            .map(|id| self.ids.get(&id.0).copied().ok_or("Missing sound target"))
            .transpose()?;
        if let Some(name) = &clip {
            let entity = follow.ok_or("Clip sound requires a model")?;
            if looping
                || name.trim().is_empty()
                || !matches!(
                    self.world.get::<&Object>(entity).unwrap().shape,
                    Shape::Model(_) | Shape::Lantern
                )
            {
                return Err("Expected a non-looping clip sound on a model".into());
            }
        }
        self.last_sound_id = self
            .last_sound_id
            .checked_add(1)
            .ok_or("Sound ID space exhausted")?;
        self.sounds.push(Sound {
            vehicle: None,
            id: self.last_sound_id,
            follow,
            path,
            clip,
            looping,
            resume_at: 0.,
            queued_seconds: 0.,
            sample: None,
        });
        Ok(())
    }

    fn set_camera(&mut self, camera: Camera) {
        self.dirty |= camera.focus != self.camera.focus;
        self.camera = camera;
        #[cfg(all(target_os = "macos", feature = "editor"))]
        {
            self.camera_home = (camera, self.origin);
            self.inspect_camera = false;
        }
    }
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub fn reset_camera(&mut self) {
        self.inspect_camera = false;
        if let Some(player) = &mut self.player
            && let Some(pose) = self.physics.as_ref().and_then(|p| p.character())
        {
            player.follow.reset(pose.feet);
            self.reset = true;
            return;
        }
        // Keep the authored origin separate. A detour of 100 km must not
        // round the original sub-millimetre eye and focus coordinates.
        let (mut home, original) = self.camera_home;
        let eye = original + home.eye.as_dvec3();
        let focus = original + home.focus.as_dvec3();
        self.center_on(eye);
        home.eye = (eye - self.origin).as_vec3();
        home.focus = (focus - self.origin).as_vec3();
        if self.camera != home {
            self.camera = home;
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
        // Stream commands out of the JS buffer without a second Vec.
        let commands =
            std::iter::from_fn(|| (!packet.is_empty()).then(|| game::wire::decode(&mut packet)));
        self.checkpoint = None;
        let result = self.apply_all(CommandSource::TypeScript, commands);
        if result.is_err() {
            self.checkpoint = None;
        }
        result
    }

    pub(crate) fn apply_commands(&mut self, commands: &mut Commands) -> Result<(), String> {
        self.apply_all(CommandSource::Rust, commands.pending.drain(..).map(Ok))
    }

    fn apply_all(
        &mut self,
        source: CommandSource,
        commands: impl Iterator<Item = Result<Command, String>>,
    ) -> Result<(), String> {
        let mut pose = None;
        for item in commands {
            self.execute(source, item?, &mut pose)?;
        }
        self.finish_camera(pose);
        Ok(())
    }
    fn execute(
        &mut self,
        source: CommandSource,
        command: Command,
        pose: &mut Option<View>,
    ) -> Result<(), String> {
        if let Command::Set(id, _) | Command::Remove(id) | Command::Spawn(id, _) = &command
            && let Some(&entity) = self.ids.get(&id.get())
            && self
                .physics
                .as_ref()
                .is_some_and(|p| p.vehicle_part(entity))
        {
            return Err("Araç parçalarını gövde üzerinden yönetin".into());
        }
        match command {
            Command::Vehicle(id, v) => {
                let at = v.pose()?;
                self.spawn_vehicle(id.get(), id.get() + 1, v.spec, at)?;
            }
            Command::DriveVehicle(id, d) => self
                .physics
                .as_mut()
                .ok_or("Araç yok")?
                .drive_vehicle(id.get(), d)?,
            Command::VehiclePanel(id, key, target) => self
                .physics
                .as_mut()
                .ok_or("Araç yok")?
                .panel(id.get(), &key, target)?,
            Command::ResetVehicle(id, v) => {
                let at = v
                    .map(|p| p.matrix().and_then(crate::document::Pose::decompose))
                    .transpose()?;
                self.reset_vehicle(id.get(), at)?;
            }
            Command::RemoveVehicle(id) => self.remove_vehicle(id.get())?,
            Command::Load(m) => self.load_scene(m, pose)?,
            Command::Unload(key) => self.unload_scene(key, pose)?,
            Command::Local(key, index, value) => self.set_local(key, index, value, pose)?,
            Command::Ui(edit) => self.ui.apply(*edit)?,
            Command::Reset => {
                // Only a new game resets audio. Camera cuts and resizes
                // may reset visual history independently.
                *self = Self {
                    audio_generation: self.audio_generation.wrapping_add(1),
                    ..Self::default()
                };
                *pose = None;
            }
            Command::Spawn(id, object) => {
                let id = id.get();
                if !(1..=0xff_ffff).contains(&id) {
                    return Err("Invalid entity ID".into());
                }
                if source == CommandSource::Rust && self.ids.contains_key(&id) {
                    return Err(format!(
                        "Entity {id} already exists. Reuse the game's Commands buffer"
                    ));
                }
                let game::Object {
                    shape,
                    transform,
                    material,
                    body,
                } = object;
                if let Shape::Model(path) = &shape
                    && (!path.starts_with("assets/")
                        || path.contains('\\')
                        || path.split('/').any(|p| p == ".."))
                {
                    return Err("Model paths must start with assets/".into());
                }
                if material
                    .color
                    .into_iter()
                    .chain([material.metallic, material.roughness])
                    .any(|x| !(0.0..=1.).contains(&x))
                {
                    return Err("Color, metallic and roughness must be in [0, 1]".into());
                }
                let (position, size, matrix) = self.transform(transform)?;
                let body = body
                    .map(|b| BodySpec::new(b == Body::Dynamic, &shape, size))
                    .transpose()?;
                let entity = self.world.spawn((Object {
                    id,
                    shape,
                    lamp_owner: 0,
                    lod: 0,
                    position,
                    transform: matrix,
                    previous: matrix,
                    color: Vec3::from_array(material.color).map(linear),
                    metallic: material.metallic,
                    roughness: material.roughness,
                },));
                if let Some(old) = self.ids.insert(id, entity) {
                    self.despawn(old);
                }
                if let Some(spec) = body {
                    self.physics.get_or_insert_default().insert(
                        entity,
                        spec,
                        position,
                        transform.yaw,
                    );
                }
                self.dirty = true;
                self.models_changed = true;
            }
            Command::Sun(direction, power) => {
                let direction = Vec3::from_array(direction)
                    .try_normalize()
                    .ok_or("Invalid sun direction")?;
                if !power.is_finite() || power < 0. {
                    return Err("Invalid sun power".into());
                }
                self.documents.sun = None;
                self.sun = direction;
                self.power = power;
            }
            Command::Camera(eye, target, fov, settings, mount) => {
                let eye = point(eye)?;
                let target = point(target)?;
                if eye == target || !(5.0..=120.).contains(&fov) {
                    return Err("Invalid camera".into());
                }
                if !settings.valid() {
                    return Err("Invalid camera settings".into());
                }
                let mut view = View::world(eye, target, fov, settings);
                if let Some((id, horizon)) = mount {
                    view = view.attached(self, id, horizon)?;
                }
                self.documents.camera = None;
                *pose = Some(view);
            }
            Command::Set(id, transform) => {
                let Some(&entity) = self.ids.get(&id.get()) else {
                    // An exception in JS can discard the packet that spawned the object.
                    return match source {
                        CommandSource::TypeScript => Ok(()),
                        CommandSource::Rust => Err("Missing transform target".into()),
                    };
                };
                let (position, size, matrix) = self.transform(transform)?;
                let mut object = self.world.get::<&mut Object>(entity).unwrap();
                if let Some(physics) = &mut self.physics {
                    physics.reset_pose(entity, &object.shape, position, size, transform.yaw)?;
                }
                self.dirty |= object.transform != matrix;
                object.position = position;
                object.transform = matrix;
            }
            Command::Remove(id) => {
                if let Some(old) = self.ids.remove(&id.get()) {
                    self.despawn(old);
                    self.dirty = true;
                    self.models_changed = true;
                }
            }
            Command::Animate(id, animation) => {
                let game::Animation {
                    clip,
                    start,
                    speed,
                    looping,
                } = animation;
                let entity = self.animation_target(id, &clip)?;
                if self.world.satisfies::<&Playback>(entity).unwrap()
                    || !start.is_finite()
                    || !speed.is_finite()
                    || start < 0.
                    || speed < 0.
                {
                    return Err("Invalid animation options or duplicate animation".into());
                }
                self.world
                    .insert_one(entity, Playback::new(Some(clip), start, speed, looping))
                    .map_err(|e| e.to_string())?;
            }
            Command::Play(id, clip, fade) => {
                let entity = self.animation_target(id, &clip)?;
                if !fade.is_finite() || fade < 0. {
                    return Err("Invalid animation fade".into());
                }
                if !self.world.satisfies::<&Playback>(entity).unwrap() {
                    self.world
                        .insert_one(entity, Playback::new(None, 0., 1., true))
                        .map_err(|e| e.to_string())?;
                }
                self.world
                    .get::<&mut Playback>(entity)
                    .unwrap()
                    .request(clip, fade);
            }
            Command::Animator(id, machine) => {
                let entity = self.animation_model(id)?;
                if self.world.satisfies::<&Playback>(entity).unwrap() {
                    return Err("Model already has animation playback".into());
                }
                self.world
                    .insert_one(entity, Playback::machine(machine)?)
                    .map_err(|e| e.to_string())?;
            }
            Command::AnimationInputs(id, inputs) => self.playback(id)?.set_inputs(inputs)?,
            Command::ResumeAnimation(id) => self.playback(id)?.resume()?,
            Command::Sound(sound) => self.add_sound(sound)?,
            Command::ClaimMovement => self.wants_movement = true,
            Command::Paint(id, node, color) => self.paint_node(id.get(), node, color)?,
            Command::Character(feet) => self.spawn_player(point(feet)?)?,
            Command::ResetCharacter(feet) => self.reset_character(point(feet)?)?,
            Command::Checkpoint(json) => {
                if self.checkpoint.is_some() {
                    return Err("Multiple saves in one frame".into());
                }
                self.checkpoint = Some(json);
            }
            Command::Drive([x, y]) => {
                if !(x * x + y * y <= 1. + f32::EPSILON) {
                    return Err("Invalid character input".into());
                }
                self.player
                    .as_mut()
                    .ok_or("No controlled character")?
                    .movement = [x, y];
            }
            Command::SpawnLight(id, light) => self.upsert_light(source, id.get(), light, true)?,
            Command::SetLight(id, light) => self.upsert_light(source, id.get(), light, false)?,
            Command::RemoveLight(id) => {
                let id = id.get();
                if let Some(idx) = self.lights.iter().position(|l| l.id == id) {
                    self.lights.remove(idx);
                    self.lights_dirty = true;
                }
            }
        }
        Ok(())
    }

    fn transform(&self, t: Transform) -> Result<(DVec3, Vec3, Mat4), String> {
        let position = point(t.position)?;
        let size = Vec3::from_array(t.size);
        if !size.is_finite() || size.min_element() <= 0. || !t.yaw.is_finite() {
            return Err("Expected positive size and finite rotation".into());
        }
        let matrix = Mat4::from_scale_rotation_translation(
            size,
            Quat::from_rotation_y(t.yaw),
            (position - self.origin).as_vec3(),
        );
        Ok((position, size, matrix))
    }

    fn animation_model(&self, id: game::Id) -> Result<Entity, String> {
        let entity = *self.ids.get(&id.get()).ok_or("Missing animation target")?;
        if !matches!(
            self.world.get::<&Object>(entity).unwrap().shape,
            Shape::Model(_) | Shape::Lantern
        ) {
            return Err("Expected a model".into());
        }
        Ok(entity)
    }

    fn playback(&self, id: game::Id) -> Result<hecs::RefMut<'_, Playback>, String> {
        self.world
            .get::<&mut Playback>(self.animation_model(id)?)
            .map_err(|_| "Model has no animation playback".into())
    }

    fn animation_target(&self, id: game::Id, clip: &str) -> Result<Entity, String> {
        let entity = self.animation_model(id)?;
        if clip.trim().is_empty() {
            return Err("Empty animation name".into());
        }
        Ok(entity)
    }
}

fn point(position: [f64; 3]) -> Result<DVec3, String> {
    let p = DVec3::from_array(position);
    if !p.as_vec3().is_finite() {
        return Err("Invalid world coordinate".into());
    }
    Ok(p)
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
        p[21..24].fill(1.);
        p[37..40].fill(1.);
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

    const FLIGHT_MACHINE: &str = r#"{
        "initial":"uç",
        "states":{"uç":"Flight","süzül":"Glide"},
        "transitions":[
            {"from":"uç","to":"süzül","when":{"speed":{"gt":0.5},"interacting":false}},
            {"from":"süzül","to":"uç","when":{"interacting":true}}
        ]
    }"#;

    fn animator(op: u32, id: f32, json: &str) -> Vec<f32> {
        let mut packet = animation(id, json, [0.; 3]);
        packet[0] = op as f32;
        packet
    }

    #[test]
    fn u05_save_is_bounded_and_dropped_on_bad_packets() {
        let mut s = Scene::default();
        let valid = animator(40, 0., r#"{"n":1}"#);
        s.apply(&valid).unwrap();
        assert_eq!(s.checkpoint.take().unwrap(), r#"{"n":1}"#);
        let clear = animator(40, 0., "");
        s.apply(&clear).unwrap();
        assert_eq!(s.checkpoint.take().unwrap(), "");
        for bad in [
            animator(40, 1., "{}"),
            animator(40, 0., "[1]"),
            animator(40, 0., "{"),
            animator(40, 0., &format!("{{}}{}", " ".repeat(16_383))),
            [valid.clone(), clear].concat(),
            [valid.clone(), vec![1.]].concat(),
        ] {
            assert!(s.apply(&bad).is_err());
            assert!(s.checkpoint.is_none());
        }
    }

    #[test]
    fn u05_reset_keeps_one_avatar_and_restores_stationary_feet_and_camera() {
        let mut s = Scene::default();
        let goal = DVec3::new(60_000.001, 0., -80_000.002);
        let mut reset = wide(39, goal, DVec3::ZERO);
        reset[1] = 0.;
        reset[5..8].fill(0.);
        assert!(s.apply(&reset).is_err());
        s.spawn_player(DVec3::ZERO).unwrap();
        s.update_view([75., 0., 0., 0.], 0.05);
        let player = s.controlled_avatar().unwrap();
        s.apply(&reset).unwrap();
        let p = s.physics.as_ref().unwrap().character().unwrap();
        assert!(goal.distance(p.feet) < 1e-7);
        assert_eq!((p.distance, p.speed, p.grounded), (0., 0., false));
        assert_eq!(s.controlled_avatar(), Some(player));
        assert_eq!(s.world.len(), 1);
        assert!((s.camera.focus.as_dvec3() + s.origin - goal - DVec3::Y * 1.2).length() < 1e-5);
        reset[9] = 1.;
        assert!(s.apply(&reset).is_err());
    }

    #[test]
    fn animator_wire_checks_headers_json_and_utf8_byte_limit_before_attach() {
        let mut scene = Scene::default();
        scene.apply(&model(1.)).unwrap();
        let valid = animator(36, 1., FLIGHT_MACHINE);
        for (index, value) in [
            (0, 52.), // Unsupported precision flag.
            (1, 0.),
            (2, 1.),
            (14, 1.),
            (15, 0.5),
            (15, valid[15] + 1.),
            (16, 123.25),
            (16, 255.),
        ] {
            let mut bad = valid.clone();
            bad[index] = value;
            assert!(scene.apply(&bad).is_err());
        }
        for bad in [
            "{",
            "{}",
            r#"["uç", {"uç":"Flight"}, []]"#,
            &FLIGHT_MACHINE.replace("\"to\":\"uç\"", "\"to\":\"eksik\""),
        ] {
            assert!(scene.apply(&animator(36, 1., bad)).is_err());
        }
        let limit = format!(
            "{}{}",
            FLIGHT_MACHINE,
            " ".repeat(65_536 - FLIGHT_MACHINE.len())
        );
        assert!(
            scene
                .apply(&animator(36, 1., &format!("{limit} ")))
                .is_err()
        );
        assert!(scene.playback(game::Id(1)).is_err());
        scene.apply(&animator(36, 1., &limit)).unwrap();
        for bad in [
            "{}",
            "[1,false]",
            r#"{"speed":-1}"#,
            r#"{"interacting":0}"#,
            r#"{"speed":1,"other":true}"#,
        ] {
            assert!(scene.apply(&animator(37, 1., bad)).is_err());
        }
        assert!(scene.apply(&animator(38, 1., "{}")).is_err());
    }

    #[test]
    fn animator_is_exclusive_and_owned_by_one_model_generation() {
        let mut scene = Scene::default();
        let attach = animator(36, 1., FLIGHT_MACHINE);
        let update = animator(37, 1., r#"{"speed":1}"#);
        let resume = animator(38, 1., "");
        let initial = animation(1., "Flight", [0., 1., 1.]);
        assert!(scene.apply(&attach).is_err());
        scene.apply(&wide(1, DVec3::ZERO, DVec3::ZERO)).unwrap();
        assert!(scene.apply(&attach).is_err());
        for prior in [initial.clone(), play(1., "Flight", 0.)] {
            scene.apply(&[model(1.), prior].concat()).unwrap();
            for command in [&attach, &update, &resume] {
                assert!(scene.apply(command).is_err());
            }
        }
        let mut delete = vec![0.; 16];
        delete[..2].copy_from_slice(&[8., 1.]);
        for end in [model(1.), delete, vec![0.; 16]] {
            scene.apply(&[model(1.), attach.clone()].concat()).unwrap();
            assert!(scene.apply(&initial).is_err());
            assert!(scene.apply(&attach).is_err());
            scene.apply(&update).unwrap();
            scene.apply(&end).unwrap();
            assert!(scene.apply(&update).is_err());
            assert!(scene.apply(&resume).is_err());
        }
    }

    #[test]
    fn animator_typed_and_wire_keep_deltas_during_manual_play_on_a_shared_rig() {
        let path = "assets/animation/crane.glb";
        let meshes = crate::mesh::load(&std::fs::read(path).unwrap(), |_| None).unwrap();
        let rig = meshes[0].skin.as_ref().unwrap().rig.as_ref();
        let mut typed = Scene::default();
        let mut wire = Scene::default();
        let mut c = Commands::default();
        let lead = c.spawn(game::Object::model(path));
        let other = c.spawn(game::Object::model(path));
        for id in [lead, other] {
            c.animator(id, serde_json::from_str(FLIGHT_MACHINE).unwrap());
            wire.apply(
                &[
                    model(id.get() as f32),
                    animator(36, id.get() as f32, FLIGHT_MACHINE),
                ]
                .concat(),
            )
            .unwrap();
        }
        let check = |typed: &mut Scene, wire: &Scene, commands: &mut Commands, expected: &str| {
            typed.apply_commands(commands).unwrap();
            for scene in [&*typed, wire] {
                for (id, name) in [(lead, expected), (other, "Flight")] {
                    let mut playback = scene.playback(id).unwrap();
                    playback.prepare([rig].into_iter()).unwrap();
                    assert_eq!(playback.target(), Some(name));
                    playback.advance(1. / 60.);
                }
            }
        };
        check(&mut typed, &wire, &mut c, "Flight");

        // Even a manual request for the current clip takes control.
        c.play(lead, "Flight", 0.);
        c.set_animation_inputs(
            lead,
            game::AnimationInputs {
                speed: Some(1.),
                interacting: None,
            },
        );
        wire.apply(&[play(1., "Flight", 0.), animator(37, 1., r#"{"speed":1}"#)].concat())
            .unwrap();
        check(&mut typed, &wire, &mut c, "Flight");
        c.resume_animation(lead);
        wire.apply(&animator(38, 1., "")).unwrap();
        check(&mut typed, &wire, &mut c, "Glide");
        c.set_animation_inputs(
            lead,
            game::AnimationInputs {
                speed: None,
                interacting: Some(true),
            },
        );
        wire.apply(&animator(37, 1., r#"{"interacting":true}"#))
            .unwrap();
        check(&mut typed, &wire, &mut c, "Flight");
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
