//! Sürümlü proje sahnesi. Dosya kimliği, oyun kimliği ve ECS kuşağı ayrıdır.
//! Dönüşler radyan ve YXZ sırasındadır. Birim metredir, ileri yön -Z'dir.
pub mod prefab;
pub mod scatter;
use crate::{game, scene::LightKind};
use glam::{DMat4, DQuat, DVec3, EulerRot};
pub use prefab::PrefabLink;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_NODES: usize = 8192;
const MAX_DEPTH: usize = 64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub schema: u32,
    /// None leaves the previous scene's air setting in place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fog: Option<bool>,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Node {
    pub id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub transform: Local,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh: Option<Mesh>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<Material>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<Light>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sun: Option<Sun>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<Sound>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vehicle: Option<crate::vehicle::VehicleSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scatter: Option<Box<scatter::Scatter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefab: Option<Box<PrefabLink>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Local {
    pub position: [f64; 3],
    pub rotation: [f64; 3],
    pub scale: [f64; 3],
}
impl Default for Local {
    fn default() -> Self {
        Self {
            position: [0.; 3],
            rotation: [0.; 3],
            scale: [1.; 3],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mesh {
    Box,
    Ground,
    Sphere,
    Model(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Material {
    pub color: String,
    pub metallic: f32,
    pub roughness: f32,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            color: "#ffffff".into(),
            metallic: 0.,
            roughness: 0.5,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Body {
    pub dynamic: bool,
    /// Lastiğin kuru zemin sürtünmesi için çarpan.
    pub grip: f32,
    /// Katı glTF için merkezinde, ölçek öncesi tam kutu boyutları.
    #[serde(rename = "boxSize", skip_serializing_if = "Option::is_none")]
    pub box_size: Option<[f64; 3]>,
}
impl Body {
    pub(crate) fn shape(
        self,
        mesh: &crate::scene::Shape,
        scale: DVec3,
    ) -> Result<crate::physics::BodySpec, String> {
        use crate::{physics::BodySpec, scene::Shape};
        let mut body = if let Some(size) = self.box_size {
            if self.dynamic || !matches!(mesh, Shape::Model(_)) {
                return Err("boxSize yalnız sabit modeller içindir".into());
            }
            BodySpec::new(
                false,
                &Shape::Box,
                (DVec3::from_array(size) * scale).as_vec3(),
            )?
        } else {
            BodySpec::new(self.dynamic, mesh, scale.as_vec3())?
        };
        body.grip = self.grip;
        Ok(body)
    }
}
impl Default for Body {
    fn default() -> Self {
        Self {
            dynamic: false,
            grip: 1.,
            box_size: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Light {
    pub kind: LightKind,
    pub color: String,
    pub intensity: f32,
    pub range: f32,
    pub angle_deg: f32,
    pub penumbra: f32,
    pub shadow: bool,
}
impl Default for Light {
    fn default() -> Self {
        Self {
            kind: LightKind::Point,
            color: "#ffe3bc".into(),
            intensity: 18.,
            range: 6.,
            angle_deg: 38.,
            penumbra: 0.35,
            shadow: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Camera {
    pub fov: f32,
    pub distance: f64,
    pub manual: bool,
    pub natural: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<game::CameraStyle>,
    #[serde(rename = "exposureEV")]
    pub exposure_ev: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus_distance: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub f_stop: Option<f32>,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            fov: 45.,
            distance: 5.,
            manual: false,
            natural: false,
            style: None,
            exposure_ev: 0.,
            focus_distance: None,
            f_stop: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sun {
    pub intensity: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    pub path: String,
    #[serde(default, rename = "loop")]
    pub looping: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub clip: String,
    #[serde(default = "normal_speed")]
    pub speed: f32,
    #[serde(default = "repeat", rename = "loop")]
    pub looping: bool,
}
fn repeat() -> bool {
    true
}
fn normal_speed() -> f32 {
    1.
}

pub fn valid_id(id: &str) -> bool {
    (1..=80).contains(&id.len())
        && id.as_bytes()[0].is_ascii_alphanumeric()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}
pub(crate) fn asset(path: &str, extensions: &[&str]) -> bool {
    path.starts_with("assets/")
        && path.len() <= 512
        && !path.contains(['\\', ':', '%', '#', '?'])
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|p| !matches!(p, "" | "." | "..") && p.trim() == p)
        && path
            .rsplit_once('.')
            .is_some_and(|(_, e)| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}
pub(crate) fn color(c: &str) -> Result<[u8; 3], String> {
    if c.len() != 7 || !c.starts_with('#') || !c[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("Renk #rrggbb biçiminde olmalı · {c}"));
    }
    Ok([1, 3, 5].map(|i| u8::from_str_radix(&c[i..i + 2], 16).unwrap()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: DVec3,
    pub rotation: DQuat,
    pub scale: DVec3,
}
impl Pose {
    pub fn matrix(self) -> DMat4 {
        DMat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
    pub fn local(self) -> Local {
        let (y, x, z) = self.rotation.to_euler(EulerRot::YXZ);
        Local {
            position: self.position.to_array(),
            rotation: [x, y, z],
            scale: self.scale.to_array(),
        }
    }
    pub fn decompose(m: DMat4) -> Result<Self, String> {
        if !m.is_finite() || m.determinant() <= 0. {
            return Err("Dönüşüm tekil veya sonlu değil".into());
        }
        let (scale, rotation, position) = m.to_scale_rotation_translation();
        let pose = Self {
            position,
            rotation: rotation.normalize(),
            scale,
        };
        // Bir eksende farklı ölçekli üst nesneyle dönen bir alt nesne kayabilir.
        // Fizik gövdesi bu tür bir kesmeyi temsil edemediği için sessizce bozma.
        if !pose.rotation.is_finite()
            || !position.as_vec3().is_finite()
            || scale.min_element() < 1e-6
            || scale.max_element() > 1e6
            || !pose
                .matrix()
                .abs_diff_eq(m, 1e-8 * scale.max_element().max(1.))
        {
            return Err(
                "Geçersiz ölçek veya eksen kayması. Üst nesnede eşit ölçek kullanın".into(),
            );
        }
        Ok(pose)
    }
}
impl Local {
    pub fn matrix(self) -> Result<DMat4, String> {
        let [x, y, z] = self.rotation;
        let scale = DVec3::from_array(self.scale);
        if scale.min_element() <= 0.
            || !self
                .position
                .iter()
                .chain(&self.rotation)
                .chain(&self.scale)
                .all(|v| v.is_finite())
        {
            return Err("Sonlu dönüşüm ve pozitif ölçek gerekiyor".into());
        }
        // Match Rapier's deterministic trigonometry for initial poses too.
        // In particular, a road collider on a slope must be identical on WASM.
        let axis = |v: DVec3, angle: f64| {
            let (s, c) = rapier3d_f64::na::ComplexField::sin_cos(angle * 0.5);
            DQuat::from_xyzw(v.x * s, v.y * s, v.z * s, c)
        };
        let rotation = axis(DVec3::Y, y) * axis(DVec3::X, x) * axis(DVec3::Z, z);
        Ok(DMat4::from_scale_rotation_translation(
            scale,
            rotation,
            self.position.into(),
        ))
    }
}
impl Camera {
    pub(crate) fn settings(&self) -> game::CameraSettings {
        game::CameraSettings {
            manual: self.manual,
            look: if self.natural {
                game::CameraLook::Natural
            } else {
                game::CameraLook::Standard
            },
            exposure_ev: self.exposure_ev,
            focus_distance: self.focus_distance,
            f_stop: self.f_stop,
        }
        .with_style(self.style)
    }
}
impl Light {
    pub(crate) fn settings(&self, p: Pose) -> Result<game::LightSettings, String> {
        let mut light = match self.kind {
            LightKind::Point => game::Light::point(),
            LightKind::Spot => game::Light::spot(),
        };
        light = light
            .at(p.position.into())
            .direction((p.rotation * DVec3::NEG_Z).as_vec3().into())
            .color(color(&self.color)?)
            .intensity(self.intensity)
            .range(self.range)
            .angle_deg(self.angle_deg)
            .penumbra(self.penumbra);
        Ok(light.shadow(self.shadow))
    }
}

impl Node {
    pub fn assets(&self) -> impl Iterator<Item = &str> {
        let model = match &self.mesh {
            Some(Mesh::Model(path)) => Some(path.as_str()),
            _ => None,
        };
        model
            .into_iter()
            .chain(self.sound.iter().map(|s| s.path.as_str()))
            .chain(self.vehicle.iter().flat_map(|v| v.assets()))
    }
    pub(crate) fn object(&self, p: Pose) -> Result<Option<game::Object>, String> {
        let mut object = match &self.mesh {
            None => return Ok(None),
            Some(Mesh::Model(path)) => {
                if !asset(path, &["glb", "gltf"]) {
                    return Err(format!("Geçersiz model · {path}"));
                }
                game::Object::model(path)
            }
            Some(Mesh::Sphere) => game::Object::sphere(),
            Some(Mesh::Box) => game::Object::cube(),
            Some(Mesh::Ground) => game::Object::ground(),
        };
        if let Some(m) = &self.material {
            if !(0.0..=1.).contains(&m.metallic) || !(0.0..=1.).contains(&m.roughness) {
                return Err("Malzeme katsayıları 0–1 aralığında olmalı".into());
            }
            object = object
                .color(color(&m.color)?)
                .surface(m.metallic, m.roughness);
        }
        Ok(Some(
            object.at(p.position.into()).size(p.scale.as_vec3().into()),
        ))
    }
    fn validate(&self, p: Pose) -> Result<(), String> {
        if let Some(recipe) = &self.scatter {
            recipe.validate()?;
            if self.mesh.is_some()
                || self.vehicle.is_some()
                || self.camera.is_some()
                || self.light.is_some()
                || self.sun.is_some()
            {
                return Err(
                    "Dağıtım kuralı boş bir grup gerektirir / Scatter needs a group".into(),
                );
            }
        }
        if self.name.len() > 256 || self.name.chars().any(char::is_control) {
            return Err("Geçersiz nesne adı".into());
        }
        if let Some(spec) = &self.vehicle {
            if self.mesh.is_some()
                || self.light.is_some()
                || self.camera.is_some()
                || self.sun.is_some()
                || (p.scale - DVec3::ONE).abs().max_element() > 1e-7
            {
                return Err("Araç, birim ölçekte bağımsız bir gövde olmalı".into());
            }
            spec.validate()?;
        }
        let object = self.object(p)?;
        if object.is_none()
            && (self.material.is_some() || self.sound.is_some() || self.body.is_some())
        {
            return Err("Malzeme, ses ve gövde bir şekil veya model gerektirir".into());
        }
        if let Some(b) = self.body {
            if !(0.0..=4.).contains(&b.grip) {
                return Err("Geçersiz zemin tutuşu".into());
            }
            let shape = &object.as_ref().unwrap().shape;
            b.shape(shape, p.scale)?;
            if b.dynamic && (self.light.is_some() || self.camera.is_some() || self.sun.is_some()) {
                return Err("Dinamik gövdede sabit ışık veya kamera kullanılamaz".into());
            }
        }
        if let Some(a) = &self.animation
            && (!matches!(self.mesh, Some(Mesh::Model(_)))
                || a.clip.trim().is_empty()
                || a.clip.len() > 1024
                || !a.speed.is_finite()
                || a.speed < 0.)
        {
            return Err("Geçersiz animasyon veya eksik model".into());
        }
        if let Some(s) = &self.sound
            && !asset(&s.path, &["wav"])
        {
            return Err("Geçersiz WAV yolu".into());
        }
        if let Some(c) = &self.camera
            && (!(5.0..=120.).contains(&c.fov)
                || !(0.01..=1e6).contains(&c.distance)
                || !c.settings().valid())
        {
            return Err("Geçersiz kamera veya odak".into());
        }
        if let Some(s) = &self.sun
            && !(0.0..=1e6).contains(&s.intensity)
        {
            return Err("Geçersiz güneş".into());
        }
        if let Some(l) = &self.light {
            color(&l.color)?;
            if !(0.0..=1e8).contains(&l.intensity)
                || !(0.001..=1e6).contains(&l.range)
                || !(0.6..=89.4).contains(&l.angle_deg)
                || !(0.0..=1.).contains(&l.penumbra)
            {
                return Err("Geçersiz ışık yoğunluğu, menzili veya konisi".into());
            }
        }
        Ok(())
    }
}
impl Document {
    pub(crate) fn slots(&self) -> u32 {
        self.nodes.len().max(1) as u32
            + self
                .nodes
                .iter()
                .filter_map(|n| n.vehicle.as_ref())
                .map(|v| v.parts())
                .sum::<u32>()
    }
    pub(crate) fn wheel_offset(&self, index: usize) -> u32 {
        self.nodes.len() as u32
            + self.nodes[..index]
                .iter()
                .filter_map(|n| n.vehicle.as_ref())
                .map(|v| v.parts())
                .sum::<u32>()
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > MAX_BYTES {
            return Err("Sahne 4 MiB sınırını aşıyor".into());
        }
        let doc: Self = serde_json::from_str(text).map_err(|e| format!("Sahne JSON · {e}"))?;
        doc.resolve()?;
        prefab::validate_links(&doc.nodes)?;
        Ok(doc)
    }
    pub fn index(&self, id: &str) -> Result<usize, String> {
        self.nodes
            .iter()
            .position(|n| n.id == id)
            .ok_or_else(|| format!("Nesne bulunamadı · {id}"))
    }
    pub fn resolve(&self) -> Result<Vec<Pose>, String> {
        if self.schema != 1 {
            return Err(format!("Desteklenmeyen sahne sürümü · {}", self.schema));
        }
        Self::resolve_nodes(&self.nodes)
    }
    // Şablonun önceki sürümünü yüklerken aynı D1 kurallarını kopyasız uygula.
    fn resolve_nodes(nodes: &[Node]) -> Result<Vec<Pose>, String> {
        if nodes.len() > MAX_NODES {
            return Err("Sahne nesne sınırını aşıyor".into());
        }
        let mut ids = HashMap::new();
        let mut camera = false;
        let mut sun = false;
        for (i, n) in nodes.iter().enumerate() {
            if !valid_id(&n.id) || ids.insert(n.id.as_str(), i).is_some() {
                return Err(format!("Geçersiz veya yinelenen kimlik · {}", n.id));
            }
            if n.camera.is_some() && std::mem::replace(&mut camera, true) {
                return Err("Belgede yalnız bir etkin kamera olabilir".into());
            }
            if n.sun.is_some() && std::mem::replace(&mut sun, true) {
                return Err("Belgede yalnız bir güneş olabilir".into());
            }
        }
        // Yığından bağımsız, sıra fark etmez. Daha önceki dalları tekrar dolaşma.
        let mut poses = vec![None::<(Pose, usize)>; nodes.len()];
        for start in 0..nodes.len() {
            let mut chain = Vec::new();
            let mut at = start;
            let (mut matrix, mut depth) = loop {
                if let Some((pose, d)) = poses[at] {
                    break (pose.matrix(), d);
                }
                if chain.contains(&at) {
                    return Err(format!("Üst nesne döngüsü · {}", nodes[at].id));
                }
                if chain.len() >= MAX_DEPTH {
                    return Err("En fazla 64 düzey kullanılabilir".into());
                }
                chain.push(at);
                let Some(parent) = nodes[at].parent.as_deref() else {
                    break (DMat4::IDENTITY, 0);
                };
                at = *ids
                    .get(parent)
                    .ok_or_else(|| format!("Üst nesne bulunamadı · {parent}"))?;
                if nodes[at].vehicle.is_some() || nodes[at].body.is_some_and(|b| b.dynamic) {
                    return Err(format!("Dinamik gövde bir yaprak olmalı · {parent}"));
                }
            };
            for i in chain.into_iter().rev() {
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err("En fazla 64 düzey kullanılabilir".into());
                }
                let n = &nodes[i];
                let err = |e: String| format!("{} · {e}", n.id);
                matrix *= n.transform.matrix().map_err(err)?;
                let p = Pose::decompose(matrix).map_err(err)?;
                n.validate(p).map_err(err)?;
                poses[i] = Some((p, depth));
            }
        }
        Ok(poses.into_iter().map(|x| x.unwrap().0).collect())
    }

    /// Dallar arasında taşınırken dünya pozunu koru. Hata halinde belgeye dokunma.
    pub fn reparent(&mut self, id: &str, parent: Option<&str>) -> Result<(), String> {
        let i = self.index(id)?;
        let world = self.resolve()?;
        let relative = if let Some(key) = parent {
            world[self.index(key)?].matrix().inverse() * world[i].matrix()
        } else {
            world[i].matrix()
        };
        let mut next = self.clone();
        next.nodes[i].parent = parent.map(str::to_owned);
        next.nodes[i].transform = Pose::decompose(relative)?.local();
        next.resolve()?;
        *self = next;
        Ok(())
    }
}
