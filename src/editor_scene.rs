//! Native editörün sahne görünümü ve doğrulanan nesne dönüşümleri.
//! Oyunun kimliği sahneye aittir. Aynı kimliğin yeniden kullanımını hecs nesli ayırır.
mod project;
pub use crate::assets::project_inputs;
use crate::{
    Engine,
    assets::{Assets, Geometry},
    scene::{LightKind, LocalLight, Object, Playback, Scene, Shape},
};
use glam::{EulerRot, Mat4};
use hecs::Entity;
pub use project::{BodyMark, WheelMeasure, project_file};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ground,
    Box,
    Sphere,
    Model,
    Character,
}

pub struct Instance {
    entity: Entity,
    pub id: u32,
    pub kind: Kind,
    pub path: Option<String>,
    pub position: [f64; 3],
    transform: Mat4,
    pub color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub lod: usize,
    /// Original asset costs per instance (not the current visibility count).
    pub batches: usize,
    pub triangles: u64,
    pub dynamic: bool,
    pub fixed: bool,
    pub animated: bool,
    pub loaded: bool,
    rigid_model: bool,
}

// Su ve arazi etiketleri tek bir parçada, iskelet de sadece bazı
// parçalarda bulunabilir. Kararı modelin tamamına göre ver.
fn rigid_model(meshes: &[Geometry]) -> bool {
    !meshes.is_empty()
        && meshes.iter().all(|part| {
            part.skin.is_none()
                && part.lake.is_none()
                && part.river.is_none()
                && part.sea.is_none()
                && part.terrain.is_none()
                && part.regions.is_none()
        })
}

impl Instance {
    pub fn key(&self) -> u64 {
        self.entity.to_bits().get()
    }

    /// Y-X-Z bileşimi. Saf Y dönüşü 90 dereceyi geçse de X ve Z sıfır kalır.
    pub fn rotation_and_scale(&self) -> ([f32; 3], [f32; 3]) {
        let (scale, rotation, _) = self.transform.to_scale_rotation_translation();
        let (y, x, z) = rotation.to_euler(EulerRot::YXZ);
        // Rapier küresinin çapı tektir. İlk Y dönüşündeki yuvarlamadan
        // gelen X/Z farkları geri almada elipsoit olarak yorumlanmamalı.
        let size = if self.fixed && self.kind == Kind::Sphere {
            [scale.y; 3]
        } else {
            scale.to_array()
        };
        ([x, y, z].map(f32::to_degrees), size)
    }

    fn new(scene: &Scene, entity: Entity, obj: &Object) -> Self {
        let (kind, path) = match &obj.shape {
            Shape::Ground => (Kind::Ground, None),
            Shape::Box => (Kind::Box, None),
            Shape::Sphere => (Kind::Sphere, None),
            Shape::Model(path) => (Kind::Model, Some(path.clone())),
            Shape::Lantern => (Kind::Model, Some("assets/sample.glb".into())),
        };
        Self {
            entity,
            id: obj.id,
            kind: if Some(entity) == scene.controlled_avatar() {
                Kind::Character
            } else {
                kind
            },
            path,
            position: obj.position.to_array(),
            transform: obj.transform,
            color: obj.color.to_array(),
            metallic: obj.metallic,
            roughness: obj.roughness,
            lod: obj.lod,
            batches: 0,
            triangles: 0,
            dynamic: scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity)),
            fixed: scene
                .physics
                .as_ref()
                .is_some_and(|p| p.editor_fixed(entity)),
            animated: false,
            loaded: false,
            rigid_model: false,
        }
    }
}

pub struct Sound {
    pub id: u32,
    pub path: String,
    pub follow: Option<u32>,
    pub clip: Option<String>,
    pub looping: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightSpec {
    pub kind: LightKind,
    pub position: [f64; 3],
    pub direction: [f32; 3],
    /// Linear RGB color in [0, 1].
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
    /// Spot outer half-angle in radians.
    pub angle: f32,
    /// Spot soft edge ratio in [0, 1].
    pub penumbra: f32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shadow: bool,
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

impl LightSpec {
    pub fn default_point(position: [f64; 3]) -> Self {
        Self {
            kind: LightKind::Point,
            position,
            direction: [0., -1., 0.],
            color: [1., 232. / 255., 196. / 255.].map(srgb_to_linear),
            intensity: 10.,
            range: 12.,
            angle: 0.,
            penumbra: 0.,
            shadow: false,
        }
    }
    pub fn default_spot(position: [f64; 3]) -> Self {
        Self {
            kind: LightKind::Spot,
            position,
            direction: [0., -1., 0.],
            color: [1., 240. / 255., 214. / 255.].map(srgb_to_linear),
            intensity: 18.,
            range: 16.,
            angle: 35_f32.to_radians(),
            penumbra: 0.35,
            shadow: false,
        }
    }
    pub fn from_local(l: &LocalLight) -> Self {
        Self {
            kind: l.kind,
            position: l.position.to_array(),
            direction: l.direction.to_array(),
            color: l.color.to_array(),
            intensity: l.intensity,
            range: l.range,
            angle: l.outer_angle,
            penumbra: l.penumbra,
            shadow: l.shadow,
        }
    }
    pub fn valid(&self) -> bool {
        if !self
            .position
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 1e10)
            || !self
                .color
                .iter()
                .all(|c| c.is_finite() && (0.0..=1.0).contains(c))
            || !self.intensity.is_finite()
            || !(0.0..=10_000.).contains(&self.intensity)
            || !self.range.is_finite()
            || !(0.01..=10_000.).contains(&self.range)
        {
            return false;
        }
        match self.kind {
            LightKind::Point => true,
            LightKind::Spot => {
                let dir = glam::Vec3::from_array(self.direction);
                let max_angle = std::f32::consts::FRAC_PI_2 - 0.01;
                dir.is_finite()
                    && dir.length_squared() > 1e-8
                    && dir.try_normalize().is_some()
                    && self.angle.is_finite()
                    && (0.01..=max_angle).contains(&self.angle)
                    && self.penumbra.is_finite()
                    && (0.0..=1.0).contains(&self.penumbra)
            }
        }
    }
    pub fn to_local(&self, id: u32) -> Result<LocalLight, String> {
        if !self.valid() {
            return Err("Invalid light parameters".into());
        }
        let (direction, outer_angle, penumbra) = match self.kind {
            LightKind::Point => (glam::Vec3::NEG_Y, 0., 0.),
            LightKind::Spot => (
                glam::Vec3::from_array(self.direction)
                    .try_normalize()
                    .ok_or("Spot light direction must be nonzero")?,
                self.angle,
                self.penumbra,
            ),
        };
        Ok(LocalLight {
            id,
            kind: self.kind,
            position: glam::DVec3::from_array(self.position),
            direction,
            color: glam::Vec3::from_array(self.color),
            intensity: self.intensity,
            range: self.range,
            outer_angle,
            penumbra,
            shadow: self.shadow,
        })
    }
    pub fn fingerprint(&self) -> String {
        revision(
            format!(
                // Old non-shadowed lights keep the exact stored fingerprint.
                "{:?}|{:?}|{:?}|{:?}|{}|{}|{}|{}{}",
                self.kind,
                self.position,
                self.direction,
                self.color,
                self.intensity,
                self.range,
                self.angle,
                self.penumbra,
                if self.shadow { "|shadow" } else { "" }
            )
            .as_bytes(),
        )
    }
}

pub const SHADOW_FACE_LIMIT: usize = crate::renderer::SHADOW_FACES;
#[derive(Clone, Copy, Debug)]
pub struct LightInstance {
    pub id: u32,
    pub spec: LightSpec,
    pub active: bool,
    pub shadow_faces: u32,
    pub shadow_faces_updated: u32,
}

#[derive(Default)]
pub struct Snapshot {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub fov: f32,
    pub sun: [f32; 3],
    pub intensity: f32,
    pub objects: Vec<Instance>,
    pub lights: Vec<LightInstance>,
    pub sounds: Vec<Sound>,
    generation: Option<(bool, u64)>,
}

impl Engine {
    /// Sahne açılırken, ilk görüntü ve kayıtlı dönüşümlerden önce çağrılır.
    pub fn editor_reset_sample(&mut self) {
        let generation = self.sample.audio_generation.wrapping_add(1);
        self.sample = Scene::sample();
        self.sample.audio_generation = generation;
    }

    pub fn editor_prepare(&mut self) -> Result<(), String> {
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        self.renderer
            .editor_prepare(&self.device, &self.queue, scene, &mut self.assets)
    }

    pub(crate) fn editor_source(&self) -> &Scene {
        if self.show_sample {
            &self.sample
        } else {
            &self.game
        }
    }

    /// Kameranın geçmişi yenilendiğinde sahne kimliği korunur.
    pub fn editor_scene_key(&self) -> (bool, u64, u32) {
        let s = self.editor_source();
        (self.show_sample, s.audio_generation, s.world.len())
    }
}

impl Engine {
    /// Called only for authenticated reads. Share AI02's model, light and sound
    /// records, with the same world transforms that drive the inspector.
    pub fn editor_inventory(&self, scene: &Snapshot) -> serde_json::Value {
        let mut data = self.diagnostic_data();
        if let Some(rows) = data["objects"].as_array_mut() {
            for (row, obj) in rows.iter_mut().zip(&scene.objects) {
                debug_assert_eq!(row["id"], obj.id);
                let (rotation, scale) = obj.rotation_and_scale();
                row["rotationDegrees"] = rotation.into();
                row["scale"] = scale.into();
                row["linearColor"] = obj.color.into();
                row["metallic"] = obj.metallic.into();
                row["roughness"] = obj.roughness.into();
                row["fixed"] = obj.fixed.into();
                row["dynamic"] = obj.dynamic.into();
                row["editable"] = obj.editable().into();
                row["animated"] = obj.animated.into();
            }
        }
        data
    }
}

/// Editor-only, absolute positions, independent from a scene's authored camera.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Viewpoint {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub fov: f32,
}
impl Viewpoint {
    pub fn valid(self) -> bool {
        let d = glam::DVec3::from_array(self.eye) - glam::DVec3::from_array(self.target);
        self.eye
            .into_iter()
            .chain(self.target)
            .all(|v| v.is_finite() && v.abs() <= 1e10)
            && (0.05..=100000.).contains(&d.length())
            && (5.0..=120.).contains(&self.fov)
    }
}
impl Engine {
    pub fn editor_viewpoint(&self) -> Viewpoint {
        let scene = self.editor_source();
        Viewpoint {
            eye: (scene.origin + scene.camera.eye.as_dvec3()).to_array(),
            target: (scene.origin + scene.camera.focus.as_dvec3()).to_array(),
            fov: scene.camera.fov,
        }
    }
    pub fn editor_set_viewpoint(&mut self, view: Viewpoint, cut: bool) -> Result<(), String> {
        if !view.valid() {
            return Err("Invalid editor camera".into());
        }
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        scene.inspect_from(view.eye.into(), view.target.into(), view.fov, cut);
        if cut {
            self.renderer.reset_frame_gen();
        }
        Ok(())
    }
}

impl Snapshot {
    /// Yeni sahneye geçildiyse eski seçimi bırakmak için true döner.
    pub fn sync(&mut self, engine: &Engine) -> bool {
        let changed = self.read(engine.editor_source(), engine.show_sample, &engine.assets);
        for l in &mut self.lights {
            l.active = engine.renderer.last_lights.contains(&l.id);
            if l.spec.shadow {
                (l.shadow_faces, l.shadow_faces_updated) = engine.renderer.shadow_usage(l.id);
            }
        }
        changed
    }

    fn read(&mut self, scene: &Scene, sample: bool, assets: &Assets) -> bool {
        let generation = (sample, scene.audio_generation);
        let changed = self.generation != Some(generation);
        self.generation = Some(generation);
        self.eye = (scene.origin + scene.camera.eye.as_dvec3()).to_array();
        self.target = (scene.origin + scene.camera.focus.as_dvec3()).to_array();
        self.fov = scene.camera.fov;
        self.sun = scene.sun.to_array();
        self.intensity = scene.power;

        // Salt kamera hareketinde binlerce model yolunu yeniden kopyalama.
        // Örnek fener sahnesinin ids dizini boş, asıl kaynak hecs dünyası.
        if changed
            || self.objects.len() != scene.world.len() as usize
            || self
                .objects
                .iter()
                .any(|item| !scene.world.contains(item.entity))
        {
            self.objects.clear();
            for (entity, obj) in scene.world.query::<&Object>().iter() {
                self.objects.push(Instance::new(scene, entity, obj));
            }
            self.objects.sort_unstable_by_key(|i| i.id);
        }
        for item in &mut self.objects {
            let obj = scene
                .world
                .get::<&Object>(item.entity)
                .expect("live scene object");
            item.position = obj.position.to_array();
            item.transform = obj.transform;
            item.lod = obj.lod;
            item.color = obj.color.to_array();
            item.metallic = obj.metallic;
            item.roughness = obj.roughness;
            let meshes = assets.meshes.get(&obj.shape);
            item.batches = meshes.map_or(0, Vec::len);
            item.triangles = meshes.map_or(0, |parts| {
                parts.iter().map(|p| u64::from(p.count / 3)).sum()
            });
            if item.path.is_some() {
                item.animated = scene
                    .world
                    .satisfies::<&Playback>(item.entity)
                    .unwrap_or(false);
                item.loaded = meshes.is_some_and(|parts| !parts.is_empty());
                item.rigid_model = meshes.is_some_and(|parts| rigid_model(parts));
            }
        }
        self.lights.clear();
        self.lights
            .extend(scene.lights.iter().map(|l| LightInstance {
                id: l.id,
                spec: LightSpec::from_local(l),
                active: false,
                shadow_faces: 0,
                shadow_faces_updated: 0,
            }));
        self.lights.sort_unstable_by_key(|l| l.id);
        self.sounds.clear();
        self.sounds.extend(scene.sounds.iter().map(|s| {
            Sound {
                id: s.id,
                path: s.path.clone(),
                clip: s.clip.clone(),
                looping: s.looping,
                follow: s
                    .follow
                    .and_then(|e| scene.world.get::<&Object>(e).ok().map(|o| o.id)),
            }
        }));
        changed
    }
}

// CommonCrypto is part of macOS. Hash the actual bundle accepted by JSC,
// including hot reloads, independently of modification times.
pub fn revision(bytes: &[u8]) -> String {
    unsafe extern "C" {
        fn CC_SHA256(input: *const u8, len: u32, output: *mut u8) -> *mut u8;
    }
    let mut digest = [0u8; 32];
    let len = u32::try_from(bytes.len()).expect("editor revision input exceeds 4 GiB");
    // SAFETY: both slices live for the call, with len input and 32 output bytes.
    unsafe {
        CC_SHA256(bytes.as_ptr(), len, digest.as_mut_ptr());
    }
    digest.iter().map(|v| format!("{v:02x}")).collect()
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SpawnKind {
    Box,
    Sphere,
    Model { path: String },
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnSpec {
    pub kind: SpawnKind,
    pub pose: Pose,
    pub color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    #[serde(default)]
    pub fixed: bool,
}

/// Linear, per-instance material factors. glTF texture and material data
/// remain immutable. A mesh shared with another instance stays untouched.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    pub color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
}
impl Surface {
    pub fn valid(self) -> bool {
        self.color
            .into_iter()
            .chain([self.metallic, self.roughness])
            .all(|v| (0.0..=1.).contains(&v))
    }
    pub fn apply_to(self, spec: &mut SpawnSpec) {
        spec.color = self.color;
        spec.metallic = self.metallic;
        spec.roughness = self.roughness;
    }
}
impl SpawnSpec {
    pub fn surface(&self) -> Surface {
        Surface {
            color: self.color,
            metallic: self.metallic,
            roughness: self.roughness,
        }
    }
    pub fn default_box(position: [f64; 3]) -> Self {
        Self {
            kind: SpawnKind::Box,
            pose: Pose {
                position,
                rotation: [0.; 3],
                scale: [1.; 3],
            },
            color: [228. / 255., 214. / 255., 188. / 255.].map(srgb_to_linear),
            metallic: 0.,
            roughness: 0.39,
            fixed: false,
        }
    }
    pub fn default_sphere(position: [f64; 3]) -> Self {
        Self {
            kind: SpawnKind::Sphere,
            pose: Pose {
                position,
                rotation: [0.; 3],
                scale: [1.; 3],
            },
            color: [197. / 255., 120. / 255., 71. / 255.].map(srgb_to_linear),
            metallic: 0.83,
            roughness: 0.25,
            fixed: false,
        }
    }
    pub fn default_model(path: String, position: [f64; 3]) -> Self {
        Self {
            kind: SpawnKind::Model { path },
            pose: Pose {
                position,
                rotation: [0.; 3],
                scale: [1.; 3],
            },
            color: [1.; 3],
            metallic: 1.,
            roughness: 1.,
            fixed: false,
        }
    }
    pub fn valid(&self) -> bool {
        if !self.pose.valid() || !self.surface().valid() {
            return false;
        }
        match &self.kind {
            SpawnKind::Box => true,
            SpawnKind::Sphere => {
                !self.fixed
                    || (self.pose.scale[0] == self.pose.scale[1]
                        && self.pose.scale[1] == self.pose.scale[2])
            }
            SpawnKind::Model { path } => {
                !self.fixed
                    && path.starts_with("assets/")
                    && !path.contains(['\\', '\0'])
                    && !path
                        .split('/')
                        .any(|p| p.is_empty() || p == "." || p == "..")
                    && (path.ends_with(".glb") || path.ends_with(".gltf"))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pose {
    pub position: [f64; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}
impl Instance {
    pub fn surface(&self) -> Surface {
        Surface {
            color: self.color,
            metallic: self.metallic,
            roughness: self.roughness,
        }
    }
    pub fn spawn_spec(&self, pose: Pose) -> Option<SpawnSpec> {
        if !self.editable() {
            return None;
        }
        let kind = match self.kind {
            Kind::Box => SpawnKind::Box,
            Kind::Sphere => SpawnKind::Sphere,
            Kind::Model => SpawnKind::Model {
                path: self.path.clone()?,
            },
            Kind::Ground | Kind::Character => return None,
        };
        Some(SpawnSpec {
            kind,
            pose,
            color: self.color,
            metallic: self.metallic,
            roughness: self.roughness,
            fixed: self.fixed,
        })
    }
    pub fn pose(&self) -> Pose {
        let (rotation, scale) = self.rotation_and_scale();
        Pose {
            position: self.position,
            rotation,
            scale,
        }
    }
    pub fn editable(&self) -> bool {
        !self.dynamic
            && !self.animated
            && match self.kind {
                Kind::Box | Kind::Sphere => true,
                Kind::Model => self.loaded && self.rigid_model,
                Kind::Ground | Kind::Character => false,
            }
    }
    pub fn accepts(&self, pose: Pose) -> bool {
        self.editable()
            && pose.valid()
            && (!self.fixed
                || self.kind != Kind::Sphere
                || (pose.scale[0] == pose.scale[1] && pose.scale[1] == pose.scale[2]))
    }
    pub fn fingerprint(&self) -> String {
        revision(
            format!(
                "{:?}|{:?}|{:?}|{:?}|{}|{}|{}",
                self.kind,
                self.path,
                self.pose(),
                self.color,
                self.metallic,
                self.roughness,
                self.fixed
            )
            .as_bytes(),
        )
    }
}
impl Pose {
    pub fn valid(self) -> bool {
        self.position
            .into_iter()
            .all(|v| v.is_finite() && v.abs() <= 1e10)
            && self
                .rotation
                .into_iter()
                .all(|v| v.is_finite() && v.abs() <= 1e6)
            && self.scale.into_iter().all(|v| (0.00001..=1e6).contains(&v))
    }
}

impl Engine {
    // Apply the delta before the *first* physics and rendering step. Never
    // draw an unedited frame or apply an old edit to a new entity generation.
    /// A panel edit can invalidate the scene between rendering and presenting.
    /// Never idle on pending uploads, a cut or a stale lighting/material state.
    pub fn editor_settled(&self) -> bool {
        let s = self.editor_source();
        let pending = self.stream_stats()[1];
        !(s.reset
            || s.dirty
            || s.models_changed
            || s.repainted
            || s.lights_dirty
            || self.has_pending_generated_frame())
            && pending == 0
    }
    pub fn editor_redisplay(&mut self, output: &wgpu::TextureView) -> Result<bool, String> {
        if !self.editor_settled()
            || !self.renderer.screen.redisplay(
                &self.device,
                &self.queue,
                output,
                self.renderer.editor_origin,
            )
        {
            return Ok(false);
        }
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        self.ui.draw(
            &self.device,
            &self.queue,
            self.format,
            output,
            self.size,
            scene,
        )?;
        Ok(true)
    }

    pub fn editor_render(
        &mut self,
        output: &wgpu::TextureView,
        packet: &[f32],
        input: [f32; 4],
        dt: f32,
        bind: impl FnOnce(&mut Self),
    ) -> Result<(), String> {
        self.game.apply(packet)?;
        bind(self);
        if dt == 0. && !self.show_sample {
            self.game.inspect_manual_camera();
        }
        self.render_applied(output, input, dt)
    }
    pub fn editor_transform(
        &mut self,
        generation: (bool, u64),
        key: u64,
        id: u32,
        pose: Pose,
    ) -> Result<(), String> {
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        if generation != (self.show_sample, scene.audio_generation) || !pose.valid() {
            return Err("Invalid revision or transform".into());
        }
        apply_pose(scene, &self.assets, key, id, pose)
    }

    pub fn editor_surface(
        &mut self,
        generation: (bool, u64),
        key: u64,
        id: u32,
        surface: Surface,
    ) -> Result<(), String> {
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        if generation != (self.show_sample, scene.audio_generation) || !surface.valid() {
            return Err("Invalid revision or material".into());
        }
        let entity = editable_entity(scene, &self.assets, key, id)?;
        let mut o = scene
            .world
            .get::<&mut Object>(entity)
            .map_err(|_| "Stale entity")?;
        o.color = glam::Vec3::from_array(surface.color);
        o.metallic = surface.metallic;
        o.roughness = surface.roughness;
        scene.dirty = true;
        scene.models_changed = true;
        Ok(())
    }

    /// Check an entire sidecar's model inputs before removing or moving
    /// existing entities. Asset preparation does not insert objects.
    #[doc(hidden)]
    pub fn editor_prepare_spawn(&mut self, spec: &SpawnSpec) -> Result<(), String> {
        self.editor_spawn_shape(spec).map(|_| ())
    }

    pub(crate) fn editor_spawn_shape(&mut self, spec: &SpawnSpec) -> Result<Shape, String> {
        if !spec.valid() {
            return Err("Invalid object specification".into());
        }
        let shape = match &spec.kind {
            SpawnKind::Box => Shape::Box,
            SpawnKind::Sphere => Shape::Sphere,
            SpawnKind::Model { path } if path == "assets/sample.glb" => Shape::Lantern,
            SpawnKind::Model { path } => Shape::Model(path.clone()),
        };
        // Prepare asset before mutating the scene so broken, skinned, water or
        // terrain models are rejected cleanly without touching scene state.
        self.assets.retry_failed();
        self.assets.prepare(
            &shape,
            &self.device,
            &self.queue,
            self.renderer.pipes(),
            true,
        )?;
        if matches!(shape, Shape::Model(_) | Shape::Lantern) {
            let valid = self
                .assets
                .meshes
                .get(&shape)
                .is_some_and(|parts| rigid_model(parts));
            if !valid {
                return Err("Su, arazi veya iskeletli model editörde eklenemez".into());
            }
        }
        Ok(shape)
    }

    pub fn editor_spawn(
        &mut self,
        generation: (bool, u64),
        id: u32,
        spec: &SpawnSpec,
    ) -> Result<u64, String> {
        let shape = self.editor_spawn_shape(spec)?;
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        if generation != (self.show_sample, scene.audio_generation) {
            return Err("Invalid scene revision".into());
        }
        let pos = glam::DVec3::from_array(spec.pose.position);
        let size = glam::Vec3::from_array(spec.pose.scale);
        let [x, y, z] = spec.pose.rotation.map(f32::to_radians);
        let rotation = glam::Quat::from_euler(EulerRot::YXZ, y, x, z).normalize();
        let entity = scene.editor_spawn_object(
            id,
            shape,
            pos,
            size,
            rotation,
            glam::Vec3::from_array(spec.color),
            spec.metallic,
            spec.roughness,
            spec.fixed,
        )?;
        Ok(entity.to_bits().get())
    }

    pub fn editor_remove(
        &mut self,
        generation: (bool, u64),
        key: u64,
        id: u32,
    ) -> Result<(), String> {
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        if generation != (self.show_sample, scene.audio_generation) {
            return Err("Invalid scene revision".into());
        }
        let entity = Entity::from_bits(key).ok_or("Stale entity")?;
        if scene.controlled_avatar() == Some(entity)
            || scene.world.satisfies::<&Playback>(entity).unwrap_or(false)
            || scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity))
        {
            return Err("Object controlled by simulation".into());
        }
        let shape = {
            let o = scene
                .world
                .get::<&Object>(entity)
                .map_err(|_| "Stale entity")?;
            if o.id != id || matches!(o.shape, Shape::Ground) {
                return Err("Invalid object".into());
            }
            o.shape.clone()
        };
        if matches!(shape, Shape::Model(_) | Shape::Lantern)
            && !self
                .assets
                .meshes
                .get(&shape)
                .is_some_and(|parts| rigid_model(parts))
        {
            return Err("Model cannot be removed in editor".into());
        }
        scene.editor_despawn_object(entity, id)
    }

    pub fn editor_spawn_light(
        &mut self,
        generation: (bool, u64),
        id: u32,
        spec: &LightSpec,
    ) -> Result<(), String> {
        let light = spec.to_local(id)?;
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        if generation != (self.show_sample, scene.audio_generation) {
            return Err("Invalid scene revision".into());
        }
        scene.editor_upsert_light(light, true)
    }

    pub fn editor_update_light(
        &mut self,
        generation: (bool, u64),
        id: u32,
        spec: &LightSpec,
    ) -> Result<(), String> {
        let light = spec.to_local(id)?;
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        if generation != (self.show_sample, scene.audio_generation) {
            return Err("Invalid scene revision".into());
        }
        scene.editor_upsert_light(light, false)
    }

    pub fn editor_remove_light(&mut self, generation: (bool, u64), id: u32) -> Result<(), String> {
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        if generation != (self.show_sample, scene.audio_generation) {
            return Err("Invalid scene revision".into());
        }
        scene.editor_remove_light(id)
    }
}
fn editable_entity(scene: &Scene, assets: &Assets, key: u64, id: u32) -> Result<Entity, String> {
    let entity = Entity::from_bits(key).ok_or("Stale entity")?;
    if scene.controlled_avatar() == Some(entity)
        || scene.world.satisfies::<&Playback>(entity).unwrap_or(false)
        || scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity))
    {
        return Err("Object controlled by simulation".into());
    }
    let o = scene
        .world
        .get::<&Object>(entity)
        .map_err(|_| "Stale entity")?;
    if o.id != id || matches!(o.shape, Shape::Ground) {
        return Err("Invalid object".into());
    }
    if matches!(o.shape, Shape::Model(_) | Shape::Lantern)
        && !assets
            .meshes
            .get(&o.shape)
            .is_some_and(|parts| rigid_model(parts))
    {
        return Err("Model is unavailable or requires a specialized transform".into());
    }
    Ok(entity)
}

fn apply_pose(
    scene: &mut Scene,
    assets: &Assets,
    key: u64,
    id: u32,
    pose: Pose,
) -> Result<(), String> {
    let entity = editable_entity(scene, assets, key, id)?;
    let mut o = scene
        .world
        .get::<&mut Object>(entity)
        .map_err(|_| "Stale entity")?;
    let pos = glam::DVec3::from_array(pose.position);
    let size = glam::Vec3::from_array(pose.scale);
    let [x, y, z] = pose.rotation.map(f32::to_radians);
    let rotation = glam::Quat::from_euler(EulerRot::YXZ, y, x, z).normalize();
    if let Some(physics) = &mut scene.physics {
        physics.edit_fixed(entity, &o.shape, pos, size, rotation)?;
    }
    o.position = pos;
    o.transform =
        Mat4::from_scale_rotation_translation(size, rotation, (pos - scene.origin).as_vec3());
    scene.dirty = true;
    scene.models_changed = true;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Commands, Object as GameObject, Sound as GameSound, Transform};

    #[test]
    fn unloaded_models_reject_edits_in_snapshot_and_scene() {
        let mut scene = Scene::default();
        let assets = Assets::default();
        let mut commands = Commands::default();
        commands.spawn(GameObject::model("assets/missing.glb"));
        scene.apply_commands(&mut commands).unwrap();
        let mut snapshot = Snapshot::default();
        snapshot.read(&scene, false, &assets);
        let model = &snapshot.objects[0];
        assert!(!model.loaded && !model.editable());
        let mut pose = model.pose();
        pose.position[1] = 10.;
        assert!(apply_pose(&mut scene, &assets, model.key(), model.id, pose).is_err());
        snapshot.read(&scene, false, &assets);
        assert_eq!(snapshot.objects[0].position[1], 0.);
    }

    #[test]
    fn inspection_tracks_absolute_coordinates_and_scene_identity() {
        let mut scene = Scene::default();
        let mut snapshot = Snapshot::default();
        let assets = Assets::default();
        let mut commands = Commands::default();
        let id = commands.spawn(
            GameObject::cube()
                .at([100_000.125, 0., 0.])
                .size([1., 2., 3.])
                .yaw(2.),
        );
        commands.camera([100_000., 2., 7.], [100_000., 1., 0.], 40.);
        commands.sound(GameSound::new("wings.wav").follow(id));
        scene.apply_commands(&mut commands).unwrap();
        assert!(snapshot.read(&scene, false, &assets));
        assert_eq!(snapshot.eye, [100_000., 2., 7.]);
        assert_eq!(snapshot.target, [100_000., 1., 0.]);
        assert_eq!(snapshot.sounds[0].follow, Some(id.get()));
        let object = &snapshot.objects[0];
        assert_eq!(object.position[0], 100_000.125);
        let (rotation, scale) = object.rotation_and_scale();
        assert!((rotation[1] - 2_f32.to_degrees()).abs() < 0.001);
        assert!((scale[2] - 3.).abs() < 0.001);
        let key = object.key();
        commands.set(
            id,
            Transform {
                position: [4., 5., 6.],
                ..Default::default()
            },
        );
        scene.apply_commands(&mut commands).unwrap();
        assert!(!snapshot.read(&scene, false, &assets));
        assert_eq!(snapshot.objects[0].position, [4., 5., 6.]);
        assert_eq!(snapshot.objects[0].key(), key);
        commands.remove(id);
        commands.spawn(GameObject::sphere());
        scene.apply_commands(&mut commands).unwrap();
        assert!(!snapshot.read(&scene, false, &assets));
        assert_ne!(snapshot.objects[0].key(), key);
        assert_eq!(snapshot.objects[0].kind, Kind::Sphere);
        assert!(snapshot.sounds.is_empty());
        commands.reset();
        commands.spawn(GameObject::ground());
        scene.apply_commands(&mut commands).unwrap();
        assert!(snapshot.read(&scene, false, &assets));
        assert_eq!(snapshot.objects[0].kind, Kind::Ground);
        assert!(snapshot.read(&Scene::sample(), true, &assets));
        assert_eq!(snapshot.objects.len(), 2);
        assert_eq!(
            snapshot.objects[1].path.as_deref(),
            Some("assets/sample.glb")
        );
    }
}
