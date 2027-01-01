//! R03 · Ortak araç tanımı. SI birimleri, gövde merkezinden yerel ofsetler,
//! +Y yukarı, +X sağ ve -Z ileri. Dışa açık direksiyon sınırı derecedir.
mod damage;
mod effects;
pub use damage::{
    Breakaway, DamageState, DamageSystems, ImpactZone, MechanicalStrength, VehicleDamage,
};
mod instruments;
mod panels;
use crate::document::asset;
pub(crate) use effects::VoiceKind;
pub use effects::{VehicleAudio, VehicleLamp, VehicleLamps};
pub use instruments::{VehicleDial, VehicleInstruments, VehicleSelector};
pub use panels::{MAX_PANELS, VehiclePanel};
use serde::{Deserialize, Serialize};

pub const MAX_WHEELS: usize = 16;
pub const MAX_LINKS: usize = 16;
/// Maximum number of permanent dent and scrape records per rigid part.
pub const MAX_BODY_MARKS: usize = 12;

/// A link points along its local +Y. Span stretches between the pivots.
/// Rigid ends keep their authored size, facing the opposite pivot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkMount {
    #[default]
    Span,
    Chassis,
    Hub,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct WheelLink {
    pub model: String,
    /// Hard point relative to the chassis origin, in metres.
    pub chassis: [f64; 3],
    /// Moving hard point relative to the wheel centre, before steering.
    pub hub: [f64; 3],
    #[serde(default)]
    pub mount: LinkMount,
    #[serde(default = "unit_length")]
    pub length: f64,
    #[serde(default)]
    pub roll_deg: f64,
    /// Use for the end of a steering link on the knuckle.
    #[serde(default)]
    pub steer: bool,
}
fn unit_length() -> f64 {
    1.
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Contact {
    Ray,
    #[default]
    Sphere,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Differential {
    Open,
    #[default]
    LimitedSlip,
    Locked,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Steering {
    Parallel,
    #[default]
    Ackermann,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Wheel {
    /// Hub centre at the loaded design height (metres).
    pub center: [f64; 3],
    pub radius: f64,
    pub width: f64,
    pub mass: f64,
    pub axle: u8,
    pub steer: f64,
    pub driven: bool,
    pub brake_torque: f64,
    pub handbrake_torque: f64,
    pub spring: f64,
    pub compression_damping: f64,
    pub rebound_damping: f64,
    pub raise: f64,
    pub drop: f64,
    pub grip: f64,
    pub slip_peak: f64,
    pub corner_peak_deg: f64,
    pub contact: Contact,
    pub model: Option<String>,
    /// A caliper or upright turns and travels with the hub without spinning.
    pub upright: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<WheelLink>,
    pub flip: bool,
}
impl Default for Wheel {
    fn default() -> Self {
        Self {
            center: [0., -0.25, 0.],
            radius: 0.35,
            width: 0.245,
            mass: 21.,
            axle: 0,
            steer: 1.,
            driven: true,
            brake_torque: 1900.,
            handbrake_torque: 0.,
            spring: 35500.,
            compression_damping: 3000.,
            rebound_damping: 4400.,
            raise: 0.115,
            drop: 0.14,
            grip: 1.,
            slip_peak: 0.115,
            corner_peak_deg: 7.5,
            contact: Contact::Sphere,
            model: None,
            upright: None,
            links: Vec::new(),
            flip: false,
        }
    }
}
impl Wheel {
    pub fn at(x: f64, y: f64, z: f64, axle: u8) -> Self {
        Self {
            center: [x, y, z],
            axle,
            steer: if axle == 0 { 1. } else { 0. },
            brake_torque: if axle == 0 { 1900. } else { 1350. },
            handbrake_torque: if axle == 0 { 0. } else { 2350. },
            ..Default::default()
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Engine {
    pub idle_rpm: f64,
    pub max_rpm: f64,
    /// Piecewise linear [rpm, N·m] samples, strictly ascending rpm.
    pub torque_curve: Vec<[f64; 2]>,
    pub inertia: f64,
    pub braking: f64,
}
impl Default for Engine {
    fn default() -> Self {
        Self {
            idle_rpm: 900.,
            max_rpm: 7400.,
            inertia: 0.30,
            braking: 65.,
            torque_curve: vec![
                [0., 155.],
                [1000., 248.],
                [3200., 408.],
                [5000., 430.],
                [6400., 392.],
                [7400., 301.],
            ],
        }
    }
}
impl Engine {
    pub fn torque(&self, rpm: f64) -> f64 {
        for pair in self.torque_curve.windows(2) {
            let [[a, low], [b, high]] = [pair[0], pair[1]];
            if rpm <= b {
                return low + (high - low) * ((rpm - a) / (b - a)).clamp(0., 1.);
            }
        }
        self.torque_curve.last().map_or(0., |p| p[1])
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Transmission {
    pub automatic: bool,
    pub ratios: Vec<f64>,
    pub reverse: f64,
    pub final_drive: f64,
    pub efficiency: f64,
    pub up_rpm: f64,
    pub down_rpm: f64,
    pub shift_time: f64,
    pub clutch_torque: f64,
    pub front_split: f64,
    pub differential: Differential,
    pub bias: f64,
}
impl Default for Transmission {
    fn default() -> Self {
        Self {
            automatic: true,
            ratios: vec![3.42, 2.23, 1.61, 1.23, 0.98, 0.81],
            reverse: 3.14,
            final_drive: 3.73,
            efficiency: 0.91,
            up_rpm: 6810.,
            down_rpm: 2700.,
            shift_time: 0.16,
            clutch_torque: 650.,
            front_split: 0.35,
            differential: Differential::LimitedSlip,
            bias: 0.35,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct VehicleSpec {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage: Option<VehicleDamage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<VehicleAudio>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lamps: Option<VehicleLamps>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub panels: Vec<VehiclePanel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruments: Option<VehicleInstruments>,
    pub chassis: Option<String>,
    pub wheel_model: Option<String>,
    pub size: [f64; 3],
    pub mass: f64,
    pub center_of_mass: [f64; 3],
    pub drag_area: f64,
    pub downforce_area: f64,
    pub rolling: f64,
    pub anti_roll: f64,
    pub steering: Steering,
    pub max_steer_deg: f64,
    pub steer_rate: f64,
    pub speed_sensitivity: f64,
    pub abs: bool,
    pub traction_control: bool,
    pub engine: Engine,
    pub transmission: Transmission,
    pub wheels: Vec<Wheel>,
}
impl Default for VehicleSpec {
    fn default() -> Self {
        Self {
            damage: None,
            audio: None,
            lamps: None,
            panels: Vec::new(),
            instruments: None,
            chassis: None,
            wheel_model: None,
            size: [1.84, 0.86, 4.32],
            mass: 1450.,
            center_of_mass: [0., -0.12, 0.02],
            drag_area: 0.68,
            downforce_area: 0.32,
            rolling: 0.014,
            anti_roll: 9500.,
            steering: Steering::Ackermann,
            max_steer_deg: 36.,
            steer_rate: 3.4,
            speed_sensitivity: 0.003,
            abs: true,
            traction_control: true,
            engine: Engine::default(),
            transmission: Transmission::default(),
            wheels: vec![
                Wheel::at(-0.825, -0.25, -1.32, 0),
                Wheel::at(0.825, -0.25, -1.32, 0),
                Wheel::at(-0.825, -0.25, 1.32, 1),
                Wheel::at(0.825, -0.25, 1.32, 1),
            ],
        }
    }
}
impl VehicleSpec {
    pub fn assets(&self) -> impl Iterator<Item = &str> {
        self.models().chain(
            self.audio
                .iter()
                .flat_map(|a| a.sources().map(|(_, path)| path)),
        )
    }
    fn models(&self) -> impl Iterator<Item = &str> {
        self.wheel_model
            .iter()
            .chain(self.wheels.iter().flat_map(|w| {
                w.model
                    .iter()
                    .chain(&w.upright)
                    .chain(w.links.iter().map(|l| &l.model))
            }))
            .map(String::as_str)
            .chain(self.body_models())
            .chain(self.instrument_models())
    }
    pub fn instrument_models(&self) -> impl Iterator<Item = &str> {
        self.instruments.iter().flat_map(VehicleInstruments::models)
    }
    pub(crate) fn parts(&self) -> u32 {
        self.wheels
            .iter()
            .map(|w| 2 + w.links.len() as u32)
            .sum::<u32>()
            + self
                .panels
                .iter()
                .map(|panel| 1 + u32::from(panel.upper_model.is_some()))
                .sum::<u32>()
            + self.instrument_models().count() as u32
    }
    pub fn validate(&self) -> Result<(), String> {
        let check = |ok: bool, key: &str| {
            if ok {
                Ok(())
            } else {
                Err(format!("Geçersiz araç ayarı · {key}"))
            }
        };
        let in_range = |v: f64, min: f64, max: f64| v >= min && v <= max;
        self.check_panels()?;
        if let Some(d) = &self.damage {
            d.validate(self)?;
        }
        if let Some(instruments) = &self.instruments {
            instruments.check()?;
        }
        self.check_effects()?;
        check(self.models().all(|p| asset(p, &["glb", "gltf"])), "model")?;
        check(
            in_range(self.mass, 20., 80000.)
                && self.size.iter().all(|&v| in_range(v, 0.1, 50.))
                && self
                    .center_of_mass
                    .iter()
                    .zip(self.size)
                    .all(|(c, s)| c.abs() <= s),
            "mass / size / centerOfMass",
        )?;
        check(
            in_range(self.drag_area, 0., 50.)
                && in_range(self.downforce_area, 0., 50.)
                && in_range(self.rolling, 0., 0.5)
                && in_range(self.anti_roll, 0., 1e6),
            "aero / antiRoll",
        )?;
        check(
            in_range(self.max_steer_deg, 0., 80.)
                && in_range(self.steer_rate, 0.1, 50.)
                && in_range(self.speed_sensitivity, 0., 1.),
            "steering",
        )?;
        let e = &self.engine;
        check(
            in_range(e.idle_rpm, 100., 10000.)
                && in_range(e.max_rpm, e.idle_rpm + 10., 60000.)
                && in_range(e.inertia, 0.01, 100.)
                && in_range(e.braking, 0., 1e5),
            "engine",
        )?;
        check(
            (2..=64).contains(&e.torque_curve.len())
                && e.torque_curve
                    .iter()
                    .all(|p| in_range(p[0], 0., 100000.) && in_range(p[1], 0., 1e5))
                && e.torque_curve.windows(2).all(|p| p[1][0] > p[0][0]),
            "torqueCurve",
        )?;
        let t = &self.transmission;
        check(
            (1..=16).contains(&t.ratios.len())
                && t.ratios.iter().all(|&v| in_range(v, 0.01, 30.))
                && in_range(t.reverse, 0.01, 30.)
                && in_range(t.final_drive, 0.1, 30.)
                && in_range(t.efficiency, 0.01, 1.)
                && in_range(t.front_split, 0., 1.)
                && in_range(t.bias, 0., 1.)
                && in_range(t.clutch_torque, 1., 1e5)
                && in_range(t.shift_time, 0., 5.)
                && ((!t.automatic && t.down_rpm.is_finite() && t.up_rpm.is_finite())
                    || (t.down_rpm > e.idle_rpm && t.down_rpm < t.up_rpm && t.up_rpm <= e.max_rpm)),
            "transmission",
        )?;
        check(
            (2..=MAX_WHEELS).contains(&self.wheels.len()) && self.wheels.iter().any(|w| w.driven),
            "wheels",
        )?;
        let mut span = [f64::MAX, f64::MIN];
        for (i, w) in self.wheels.iter().enumerate() {
            check(
                w.center.iter().all(|v| v.abs() < 50.)
                    && in_range(w.radius, 0.05, 4.)
                    && in_range(w.width, 0.02, 5.)
                    && in_range(w.mass, 0.5, 5000.)
                    && in_range(w.steer, -1., 1.)
                    && in_range(w.brake_torque, 0., 1e6)
                    && in_range(w.handbrake_torque, 0., 1e6)
                    && in_range(w.spring, 100., 1e7)
                    && in_range(w.compression_damping, 0., 5e5)
                    && in_range(w.rebound_damping, 0., 5e5)
                    && in_range(w.raise, 0.001, 4.)
                    && in_range(w.drop, 0.001, 4.)
                    && in_range(w.grip, 0., 5.)
                    && in_range(w.slip_peak, 0.01, 2.)
                    && in_range(w.corner_peak_deg, 0.5, 60.),
                &format!("wheels[{i}]"),
            )?;
            check(w.links.len() <= MAX_LINKS, &format!("wheels[{i}].links"))?;
            for (j, link) in w.links.iter().enumerate() {
                let a = glam::DVec3::from_array(link.chassis);
                let b = glam::DVec3::from_array(w.center) + glam::DVec3::from_array(link.hub);
                check(
                    link.chassis.iter().chain(&link.hub).all(|v| v.abs() < 50.)
                        && in_range(link.length, 0.001, 100.)
                        && link.roll_deg.abs() <= 3600.
                        && a.distance_squared(b) > 1e-8,
                    &format!("wheels[{i}].links[{j}]"),
                )?;
            }
            span[0] = span[0].min(w.center[2]);
            span[1] = span[1].max(w.center[2]);
            check(
                !self.wheels[..i].iter().any(|o| o.center == w.center),
                "coincident hubs",
            )?;
        }
        check(span[1] - span[0] > 0.05, "wheelbase")
    }
}

/// Analog inputs. Signed throttle requests reverse in automatic mode.
/// A gear request (-1, 0, 1..) selects reverse, neutral or forward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Drive {
    pub throttle: f64,
    pub steer: f64,
    pub brake: f64,
    pub handbrake: f64,
    pub clutch: f64,
    pub gear: Option<i8>,
}
impl Drive {
    pub(crate) fn valid(self, n: usize) -> bool {
        self.throttle.abs() <= 1.
            && self.steer.abs() <= 1.
            && [self.brake, self.handbrake, self.clutch]
                .iter()
                .all(|x| (0.0..=1.).contains(x))
            && self.gear.is_none_or(|g| (-1..=n as i8).contains(&g))
    }
}
/// Contact data reflects the last completed fixed step. Positions are absolute.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelState {
    /// Remaining inflation, 1 for a sound tyre, 0 after a blowout.
    pub pressure: f64,
    /// Permanent distortion as a fraction of the maximum deformation.
    pub rim_damage: f64,
    /// Signed alignment error in radians, already included in steer.
    pub toe_offset: f64,
    pub contact: bool,
    pub point: [f64; 3],
    pub normal: [f64; 3],
    pub center: [f64; 3],
    pub compression: f64,
    pub steer: f64,
    pub angle: f64,
    pub angular_speed: f64,
    pub load: f64,
    pub slip: f64,
    pub slip_angle: f64,
    pub grip: f64,
    pub longitudinal: f64,
    pub lateral: f64,
    pub drive_torque: f64,
    pub brake_torque: f64,
    pub abs: bool,
    pub traction_control: bool,
}
impl Default for WheelState {
    fn default() -> Self {
        Self {
            pressure: 1.,
            rim_damage: 0.,
            toe_offset: 0.,
            contact: false,
            point: [0.; 3],
            normal: [0.; 3],
            center: [0.; 3],
            compression: 0.,
            steer: 0.,
            angle: 0.,
            angular_speed: 0.,
            load: 0.,
            slip: 0.,
            slip_angle: 0.,
            grip: 0.,
            longitudinal: 0.,
            lateral: 0.,
            drive_torque: 0.,
            brake_torque: 0.,
            abs: false,
            traction_control: false,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Telemetry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage: Option<DamageState>,
    pub position: [f64; 3],
    /// Unit quaternion, xyzw.
    pub rotation: [f64; 4],
    pub velocity: [f64; 3],
    pub forward: [f64; 3],
    pub speed: f64,
    pub rpm: f64,
    pub gear: i8,
    pub shifting: bool,
    pub wheels: Vec<WheelState>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VehicleId(pub(crate) u32);
impl VehicleId {
    pub fn get(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Vehicle {
    pub spec: VehicleSpec,
    pub position: [f64; 3],
    pub rotation: [f64; 3],
}
impl Default for Vehicle {
    fn default() -> Self {
        Self {
            spec: VehicleSpec::default(),
            position: [0., 0.6, 0.],
            rotation: [0.; 3],
        }
    }
}
impl Vehicle {
    pub fn new(spec: VehicleSpec) -> Self {
        Self {
            spec,
            ..Default::default()
        }
    }
    pub fn at(mut self, position: [f64; 3]) -> Self {
        self.position = position;
        self
    }
    pub fn yaw(mut self, angle: f64) -> Self {
        self.rotation[1] = angle;
        self
    }
    pub(crate) fn pose(&self) -> Result<crate::document::Pose, String> {
        let local = crate::document::Local {
            position: self.position,
            rotation: self.rotation,
            ..Default::default()
        };
        crate::document::Pose::decompose(local.matrix()?)
    }
}
