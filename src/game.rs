//! Rust oyunlarının tipli kare komutları ve önceki adımın salt okunur verileri.
//! Konumlar metre, +Y yukarı, nesne açıları radyan. Renkler 8 bit sRGB.
mod documents;
mod style;
pub use style::{CameraStyle, Palette, StylePreset};
#[cfg(test)]
mod tests;
pub(crate) mod wire;
pub use crate::vehicle::{
    Breakaway, DamageState, DamageSystems, Drive, ImpactZone, LinkMount, MechanicalStrength,
    Telemetry, Vehicle, VehicleAudio, VehicleDamage, VehicleDial, VehicleId, VehicleInstruments,
    VehicleLamp, VehicleLamps, VehiclePanel, VehicleSelector, VehicleSpec, Wheel, WheelLink,
    WheelState,
};
pub use documents::LoadedScene;
pub(crate) use documents::Mount;

use crate::{
    Engine,
    scene::{self, Scene, Shape},
};

pub use crate::play::{FrameInput, Game};
pub use crate::scene::LightKind;
pub use crate::skin::{
    AnimationCondition, AnimationInputs, AnimationMachine, AnimationTransition, SpeedCondition,
};

/// Bir oyun oturumundaki nesne kimliği. Sahne veya oyun değişiminde saklamayın.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct Id(pub(crate) u32);

impl Id {
    pub fn get(self) -> u32 {
        self.0
    }
}

/// Bir oyun oturumundaki yerel ışık kimliği. Sahne veya oyun değişiminde saklamayın.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct LightId(pub(crate) u32);

impl LightId {
    pub fn get(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Light {
    pub kind: LightKind,
    pub position: [f64; 3],
    pub direction: [f32; 3],
    /// sRGB, her kanal 0 ile 1 arasında.
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
    /// Spot ışık dış yarı açısı (radyan).
    pub angle: f32,
    /// Spot ışık yumuşak kenar oranı [0, 1].
    pub penumbra: f32,
}

/// Gölge seçimini ışık değerinden ayrı tutarak eski Light yapılarını korur.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct LightSettings {
    pub light: Light,
    pub shadow: bool,
}

impl From<Light> for LightSettings {
    fn from(light: Light) -> Self {
        light.shadow(false)
    }
}

impl Light {
    /// Kurulumu bu çağrıyla bitirin. Nokta ışığı altı, spot bir yüz kullanır.
    pub fn shadow(self, shadow: bool) -> LightSettings {
        LightSettings {
            light: self,
            shadow,
        }
    }

    pub fn point() -> Self {
        Self {
            kind: LightKind::Point,
            position: [0., 2., 0.],
            direction: [0., -1., 0.],
            color: srgb([255, 241, 220]),
            intensity: 8.,
            range: 10.,
            angle: 0.,
            penumbra: 0.,
        }
    }
    pub fn spot() -> Self {
        Self {
            kind: LightKind::Spot,
            position: [0., 3., 0.],
            direction: [0., -1., 0.],
            color: srgb([255, 241, 220]),
            intensity: 14.,
            range: 14.,
            angle: 35_f32.to_radians(),
            penumbra: 0.35,
        }
    }
    pub fn at(mut self, position: [f64; 3]) -> Self {
        self.position = position;
        self
    }
    pub fn direction(mut self, direction: [f32; 3]) -> Self {
        self.direction = direction;
        self
    }
    /// Spot ışığı verilen dünya noktasına yöneltir (f64 hassasiyetle).
    pub fn aim_at(mut self, target: [f64; 3]) -> Self {
        let d = glam::DVec3::from_array(target) - glam::DVec3::from_array(self.position);
        if let Some(n) = d.try_normalize() {
            self.direction = n.as_vec3().to_array();
        }
        self
    }
    pub fn color(mut self, rgb: [u8; 3]) -> Self {
        self.color = srgb(rgb);
        self
    }
    pub fn intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity;
        self
    }
    pub fn range(mut self, range: f32) -> Self {
        self.range = range;
        self
    }
    pub fn angle_deg(mut self, degrees: f32) -> Self {
        self.angle = degrees.to_radians();
        self
    }
    pub fn penumbra(mut self, penumbra: f32) -> Self {
        self.penumbra = penumbra;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Body {
    Fixed,
    Dynamic,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: [f64; 3],
    /// Kutu için tam boyutlar, küre için çap, model için ölçek.
    pub size: [f32; 3],
    pub yaw: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: [0.; 3],
            size: [1.; 3],
            yaw: 0.,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// sRGB, her kanal 0 ile 1 arasında.
    pub color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
}

#[derive(Debug, Clone)]
#[must_use]
pub struct Object {
    pub(crate) shape: Shape,
    pub transform: Transform,
    pub material: Material,
    pub body: Option<Body>,
}

fn srgb(rgb: [u8; 3]) -> [f32; 3] {
    rgb.map(|v| f32::from(v) / 255.)
}

impl Object {
    fn new(shape: Shape, color: [u8; 3], metallic: f32, roughness: f32) -> Self {
        Self {
            shape,
            transform: Transform::default(),
            material: Material {
                color: srgb(color),
                metallic,
                roughness,
            },
            body: None,
        }
    }

    pub fn cube() -> Self {
        Self::new(Shape::Box, [228, 214, 188], 0., 0.39)
    }
    pub fn sphere() -> Self {
        Self::new(Shape::Sphere, [197, 120, 71], 0.83, 0.25)
    }
    pub fn ground() -> Self {
        Self::new(Shape::Ground, [153, 145, 135], 0., 0.72).size([200.; 3])
    }

    /// Projenin `assets/` dizinindeki glTF veya GLB dosyası.
    pub fn model(path: impl Into<String>) -> Self {
        let path = path.into();
        let shape = if path == "assets/sample.glb" {
            Shape::Lantern
        } else {
            Shape::Model(path)
        };
        Self::new(shape, [255; 3], 1., 1.)
    }

    pub fn at(mut self, position: [f64; 3]) -> Self {
        self.transform.position = position;
        self
    }
    pub fn size(mut self, size: [f32; 3]) -> Self {
        self.transform.size = size;
        self
    }
    pub fn yaw(mut self, yaw: f32) -> Self {
        self.transform.yaw = yaw;
        self
    }
    pub fn color(mut self, rgb: [u8; 3]) -> Self {
        self.material.color = srgb(rgb);
        self
    }
    pub fn surface(mut self, metallic: f32, roughness: f32) -> Self {
        self.material.metallic = metallic;
        self.material.roughness = roughness;
        self
    }
    pub fn body(mut self, body: Body) -> Self {
        self.body = Some(body);
        self
    }
}

#[derive(Clone, Debug)]
#[must_use]
pub struct Animation {
    pub clip: String,
    pub start: f32,
    pub speed: f32,
    pub looping: bool,
}

impl Animation {
    pub fn new(clip: impl Into<String>) -> Self {
        Self {
            clip: clip.into(),
            start: 0.,
            speed: 1.,
            looping: true,
        }
    }
}

#[derive(Clone, Debug)]
#[must_use]
pub struct Sound {
    pub(crate) path: String,
    pub(crate) follow: Option<Id>,
    pub(crate) looping: bool,
    pub(crate) clip: Option<String>,
}

impl Sound {
    /// Yalnız dosya adı verilirse `assets/audio/` kullanılır.
    pub fn new(path: impl Into<String>) -> Self {
        let path = path.into();
        let path = if path.contains('/') {
            path
        } else {
            format!("assets/audio/{path}")
        };
        Self {
            path,
            follow: None,
            looping: false,
            clip: None,
        }
    }
    pub fn follow(mut self, target: Id) -> Self {
        self.follow = Some(target);
        self
    }
    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }
    pub fn clip(mut self, clip: impl Into<String>) -> Self {
        self.clip = Some(clip.into());
        self
    }
}

/// Görünüm, renk ölçümünden ve alan derinliğinden bağımsızdır.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CameraLook {
    #[default]
    Standard,
    Natural,
    Styled {
        natural: bool,
        style: CameraStyle,
    },
}

/// Kamera komutu, o kareden sonraki kamera komutuna kadar bu ayarları taşır.
/// Odak veya diyaframdan biri verilirse alan derinliği etkinleşir.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CameraSettings {
    pub manual: bool,
    pub look: CameraLook,
    /// Otomatik pozlamaya eklenen durak sayısı, -8 ile 8 arası.
    pub exposure_ev: f32,
    /// Odak düzleminin metre cinsinden uzaklığı. Varsayılan kamera hedefi.
    pub focus_distance: Option<f32>,
    /// Diyafram oranı, 0,7 ile 64 arası. Varsayılan f/1,2.
    pub f_stop: Option<f32>,
}

impl CameraSettings {
    pub(crate) fn focus(self, target_distance: f32, viewer_dof: bool) -> Option<f32> {
        self.focus_distance
            .or_else(|| (viewer_dof || self.f_stop.is_some()).then_some(target_distance))
    }

    pub(crate) fn valid(self) -> bool {
        self.style().is_none_or(CameraStyle::valid)
            && (-8.0..=8.0).contains(&self.exposure_ev)
            && self
                .focus_distance
                .is_none_or(|d| (0.01..=1_000_000.0).contains(&d))
            && self.f_stop.is_none_or(|n| (0.7..=64.0).contains(&n))
    }
}

// TS ayrıştırıcısı her komutu doğrudan bu türe açıp çalıştırır. Rust oyununda
// dizi, metin kodlaması veya sayısal işlem kodları araya girmez.
pub(crate) enum Command {
    Vehicle(VehicleId, Box<Vehicle>),
    DriveVehicle(VehicleId, Drive),
    ResetVehicle(VehicleId, Option<crate::document::Local>),
    VehiclePanel(VehicleId, String, f64),
    RemoveVehicle(VehicleId),
    Load(Mount),
    Unload(u32),
    Local(u32, usize, crate::document::Local),
    Reset,
    Spawn(Id, Object),
    Set(Id, Transform),
    Remove(Id),
    Sun([f32; 3], f32),
    Camera(
        [f64; 3],
        [f64; 3],
        f32,
        CameraSettings,
        Option<(VehicleId, bool)>,
    ),
    Animate(Id, Animation),
    Play(Id, String, f32),
    Animator(Id, AnimationMachine),
    AnimationInputs(Id, AnimationInputs),
    ResumeAnimation(Id),
    Sound(Sound),
    Paint(Id, u32, Option<[f32; 3]>),
    ClaimMovement,
    Character([f64; 3]),
    ResetCharacter([f64; 3]),
    Checkpoint(String),
    Drive([f32; 2]),
    SpawnLight(LightId, LightSettings),
    SetLight(LightId, LightSettings),
    RemoveLight(LightId),
    Ui(Box<crate::ui::Edit>),
}

/// Aynı oyun boyunca yeniden kullanılan tek komut tamponu. Kimlikler
/// `spawn` anında ayrılır ve ilk komutla aynı karede kullanılabilir.
#[derive(Default)]
pub struct Commands {
    pub(crate) pending: Vec<Command>,
    documents: std::collections::BTreeMap<String, std::sync::Arc<crate::document::Document>>,
    pub(crate) setup_complete: bool,
    last_id: u32,
    last_light_id: u32,
}

impl Commands {
    pub fn len(&self) -> usize {
        self.pending.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
    /// Canlı dünyayı değiştirmeden gönderilmemiş komutları bırakır.
    pub fn clear(&mut self) {
        self.pending.clear();
    }
    /// Sıraya bir sahne sıfırlama ekler. Eski nesne kimlikleri yeniden kullanılmaz.
    pub fn reset(&mut self) {
        self.pending.push(Command::Reset);
    }
    /// Teker ve kaliperler gövdeyle birlikte ayrılır. Gelen kimlik oyun ömrünce sabittir.
    pub fn vehicle(&mut self, v: Vehicle) -> Result<VehicleId, String> {
        v.spec.validate()?;
        v.pose()?;
        let count = 1 + v.spec.parts();
        if self.last_id > 0xffffff - count {
            return Err("Araç kimlik sınırı".into());
        }
        let id = VehicleId(self.last_id + 1);
        self.last_id += count;
        self.pending.push(Command::Vehicle(id, Box::new(v)));
        Ok(id)
    }
    pub fn drive_vehicle(&mut self, id: VehicleId, input: Drive) {
        self.pending.push(Command::DriveVehicle(id, input));
    }
    /// Boş konum ilk pozuna döner. Hız, teker dönüşü ve vites de sıfırlanır.
    pub fn reset_vehicle(&mut self, id: VehicleId, pose: Option<([f64; 3], f64)>) {
        let local = pose.map(|(position, yaw)| crate::document::Local {
            position,
            rotation: [0., yaw, 0.],
            ..Default::default()
        });
        self.pending.push(Command::ResetVehicle(id, local));
    }
    /// Target an opening from 0 (closed) to 1 (fully open).
    pub fn panel(&mut self, id: VehicleId, panel: &str, opening: f64) {
        self.pending
            .push(Command::VehiclePanel(id, panel.to_owned(), opening));
    }
    pub fn remove_vehicle(&mut self, id: VehicleId) {
        self.pending.push(Command::RemoveVehicle(id));
    }
    pub fn spawn(&mut self, object: Object) -> Id {
        // Aşım, diğer komut hataları gibi uygulama sırasında bildirilir.
        self.last_id = self.last_id.saturating_add(1);
        let id = Id(self.last_id);
        self.pending.push(Command::Spawn(id, object));
        id
    }
    /// Boyutu ve yönü de içeren tam dönüşümü yazar.
    pub fn set(&mut self, id: Id, transform: Transform) {
        self.pending.push(Command::Set(id, transform));
    }
    pub fn remove(&mut self, id: Id) {
        self.pending.push(Command::Remove(id));
    }
    pub fn sun(&mut self, direction: [f32; 3], intensity: f32) {
        self.pending.push(Command::Sun(direction, intensity));
    }
    /// Dikey görüş açısı derece cinsindendir.
    pub fn camera(&mut self, eye: [f64; 3], target: [f64; 3], fov: f32) {
        self.camera_with(eye, target, fov, CameraSettings::default());
    }
    /// Use the game's pose without applying additional viewer orbit or zoom.
    /// Input remains available to the game. Call `camera` to restore orbit.
    pub fn manual_camera(&mut self, eye: [f64; 3], target: [f64; 3], fov: f32) {
        self.camera_with(
            eye,
            target,
            fov,
            CameraSettings {
                manual: true,
                ..Default::default()
            },
        );
    }
    /// Dikey görüş açısı derece, konum ve hedef dünya koordinatlarında metredir.
    pub fn camera_with(
        &mut self,
        eye: [f64; 3],
        target: [f64; 3],
        fov: f32,
        settings: CameraSettings,
    ) {
        self.pending
            .push(Command::Camera(eye, target, fov, settings, None));
    }

    /// Konum ve hedef şasiye göre metredir (+Y yukarı, -Z ileri). Bakış,
    /// gövdenin çizilen konumuna ve dönüşüne bağlıdır. Yörünge uygulanmaz.
    /// Yeniden dünya konumuna geçmek için `camera` veya `camera_with` çağır.
    pub fn vehicle_camera(
        &mut self,
        vehicle: VehicleId,
        eye: [f64; 3],
        target: [f64; 3],
        fov: f32,
        mut settings: CameraSettings,
    ) {
        settings.manual = true;
        self.pending.push(Command::Camera(
            eye,
            target,
            fov,
            settings,
            Some((vehicle, false)),
        ));
    }
    /// Dış çekim için aynı şasi konumunu ve yatay yönü izle. Süspansiyonun
    /// eğimi ve gövdenin yatışı kamerayı döndürmez.
    pub fn vehicle_camera_horizon(
        &mut self,
        vehicle: VehicleId,
        eye: [f64; 3],
        target: [f64; 3],
        fov: f32,
        mut settings: CameraSettings,
    ) {
        settings.manual = true;
        self.pending.push(Command::Camera(
            eye,
            target,
            fov,
            settings,
            Some((vehicle, true)),
        ));
    }
    pub fn animate(&mut self, id: Id, animation: Animation) {
        self.pending.push(Command::Animate(id, animation));
    }
    /// Bir durum makinesi varsa geçerli klip yüklenince elle denetimi devralır.
    pub fn play(&mut self, id: Id, clip: impl Into<String>, fade: f32) {
        self.pending.push(Command::Play(id, clip.into(), fade));
    }
    /// Model başına bir kez, `animate` veya `play` ile başlatmadan önce tanımlayın.
    pub fn animator(&mut self, id: Id, machine: AnimationMachine) {
        self.pending.push(Command::Animator(id, machine));
    }
    /// Yalnız değişen girdileri gönderin. Elle oynatmada da son değerler korunur.
    pub fn set_animation_inputs(&mut self, id: Id, inputs: AnimationInputs) {
        self.pending.push(Command::AnimationInputs(id, inputs));
    }
    /// Son girdilerle denetimi modelin durum makinesine geri verir.
    pub fn resume_animation(&mut self, id: Id) {
        self.pending.push(Command::ResumeAnimation(id));
    }
    pub fn sound(&mut self, sound: Sound) {
        self.pending.push(Command::Sound(sound));
    }
    pub fn paint(&mut self, id: Id, node: u32, color: Option<[u8; 3]>) {
        self.pending.push(Command::Paint(id, node, color.map(srgb)));
    }
    pub fn claim_movement(&mut self) {
        self.pending.push(Command::ClaimMovement);
    }
    /// Kinematik oyuncu ve takip kamerası. Sahnenin katı zeminini ayrıca tanımlayın.
    pub fn character(&mut self, feet: [f64; 3]) {
        self.pending.push(Command::Character(feet));
    }
    /// Sopa veya WASD girdisi. Uzunluk en fazla 1 olmalıdır.
    pub fn drive(&mut self, movement: [f32; 2]) {
        self.pending.push(Command::Drive(movement));
    }
    pub fn spawn_light(&mut self, light: impl Into<LightSettings>) -> LightId {
        self.last_light_id = self.last_light_id.saturating_add(1);
        let id = LightId(self.last_light_id);
        self.pending.push(Command::SpawnLight(id, light.into()));
        id
    }
    pub fn set_light(&mut self, id: LightId, light: impl Into<LightSettings>) {
        self.pending.push(Command::SetLight(id, light.into()));
    }
    pub fn remove_light(&mut self, id: LightId) {
        self.pending.push(Command::RemoveLight(id));
    }
}

/// Önceki oyun adımı. Bu karede kuyruğa eklenen düzenlemeler henüz görünmez.
#[derive(Clone, Copy)]
pub struct World<'a>(pub(crate) &'a Scene);

impl World<'_> {
    pub fn vehicle(&self, id: VehicleId) -> Option<&Telemetry> {
        self.0.vehicle(id.get())
    }
    pub fn len(&self) -> usize {
        self.0.object_count()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn position(&self, id: Id) -> Option<[f64; 3]> {
        self.0.object(id.0).map(|object| object.position.to_array())
    }
    pub fn light_count(&self) -> usize {
        self.0.lights.len()
    }
    pub fn light_position(&self, id: LightId) -> Option<[f64; 3]> {
        self.0.light(id.0).map(|l| l.position.to_array())
    }
    /// Kimlik sırası garanti edilmez. İç karakter modeli dışarı açılmaz.
    pub fn for_each(&self, mut visit: impl FnMut(Id, [f64; 3])) {
        for (_, object) in self.0.world.query::<&scene::Object>().iter() {
            if object.id != u32::MAX {
                visit(Id(object.id), object.position.to_array());
            }
        }
    }
    /// Bu sahne kurulduğundan beri verilen ses komutlarının toplamı.
    /// Çıkış kilitliyken düşen tek seferlik efektleri de içerir.
    pub fn sound_events(&self) -> u32 {
        self.0.last_sound_id
    }
    /// Sahnedeki kaynak sayısı. Ses aygıtında çalan kanal sayısından bağımsızdır.
    pub fn sound_count(&self) -> usize {
        self.0.sounds.len()
    }
}

impl Engine {
    pub fn world(&self) -> World<'_> {
        World(&self.game)
    }

    /// Komutları sırayla işler ve tampon kapasitesini korur. Bir hata olursa
    /// önceki başarılı komutlar geçerlidir. Kalan komutlar atılır.
    pub fn apply_commands(&mut self, commands: &mut Commands) -> Result<(), String> {
        self.game.apply_commands(commands)
    }
}
