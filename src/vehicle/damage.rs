//! R08 · Optional impact tuning. Coefficients refer to the *vehicle's* delta-v,
//! not world speed, frame length or a particular demonstration track.
use super::{Deserialize, Serialize, VehicleSpec};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Breakaway {
    pub id: String,
    /// Collision box in chassis coordinates, when closed. One proxy shared
    /// by the whole panel, including any attached sash.
    pub center: [f64; 3],
    pub size: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct VehicleDamage {
    /// Ignore impulses below this velocity change, in metres per second.
    pub threshold_mps: f64,
    /// Velocity change producing 100% damage in a single hit.
    pub destroy_mps: f64,
    pub smoke_at: f64,
    pub detach_at: f64,
    pub disable_at: f64,
    pub explode: bool,
    pub wheels: bool,
    /// Omit for the original threshold-only drivetrain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanics: Option<MechanicalStrength>,
    pub origin: [f64; 3],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub panels: Vec<Breakaway>,
}
impl Default for VehicleDamage {
    fn default() -> Self {
        Self {
            threshold_mps: 3.5,
            destroy_mps: 23.,
            smoke_at: 0.32,
            detach_at: 0.4,
            disable_at: 0.78,
            explode: true,
            wheels: true,
            mechanics: None,
            origin: [0., 0.38, -1.28],
            panels: Vec::new(),
        }
    }
}

/// Relative impact resistance. Larger numbers protect the component.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct MechanicalStrength {
    pub cooling: f64,
    pub engine: f64,
    pub oil: f64,
    pub transmission: f64,
    pub suspension: f64,
    pub brakes: f64,
    pub exhaust: f64,
    pub hinges: f64,
}
impl Default for MechanicalStrength {
    fn default() -> Self {
        Self {
            cooling: 1.,
            engine: 1.,
            oil: 1.,
            transmission: 1.,
            suspension: 1.,
            brakes: 1.,
            exhaust: 1.,
            hinges: 1.,
        }
    }
}

/// Loss fractions run from 0 (intact) to 1 (failed). Power is remaining
/// output. Wheel and panel vectors follow the authored arrays, including
/// disconnected parts, so stored indices remain valid.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageSystems {
    pub temperature_c: f64,
    pub power: f64,
    pub cooling: f64,
    pub engine: f64,
    pub oil: f64,
    pub transmission: f64,
    pub exhaust: f64,
    pub suspension: Vec<f64>,
    pub brakes: Vec<f64>,
    pub latches: Vec<f64>,
    pub hinges: Vec<f64>,
}
impl DamageState {
    pub(crate) fn new(spec: &VehicleSpec) -> Option<Self> {
        let config = spec.damage.as_ref()?;
        Some(Self {
            systems: config.mechanics.as_ref().map(|_| DamageSystems {
                temperature_c: 88.,
                power: 1.,
                suspension: vec![0.; spec.wheels.len()],
                brakes: vec![0.; spec.wheels.len()],
                hinges: vec![0.; spec.panels.len()],
                latches: vec![0.; spec.panels.len()],
                ..Default::default()
            }),
            ..Default::default()
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ImpactZone {
    Front,
    Rear,
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageState {
    /// Accumulated loss of integrity, normalized to 0–1.
    pub amount: f64,
    pub hits: u32,
    pub last_impact_mps: f64,
    pub point: [f64; 3],
    pub zone: Option<ImpactZone>,
    pub detached_panels: Vec<String>,
    pub detached_wheels: Vec<usize>,
    pub smoking: bool,
    pub disabled: bool,
    pub exploded: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub systems: Option<DamageSystems>,
}

impl VehicleDamage {
    pub(super) fn validate(&self, spec: &VehicleSpec) -> Result<(), String> {
        if let Some(m) = &self.mechanics
            && ![
                m.cooling,
                m.engine,
                m.oil,
                m.transmission,
                m.suspension,
                m.brakes,
                m.exhaust,
                m.hinges,
            ]
            .into_iter()
            .all(|v| (0.1..=5.).contains(&v))
        {
            return Err("vehicle.damage.mechanics · dayanım 0,1 ile 5 arasında olmalı".into());
        }
        if !(0.5..=100.).contains(&self.threshold_mps)
            || !(self.threshold_mps + 0.5..=200.).contains(&self.destroy_mps)
            || ![self.smoke_at, self.detach_at, self.disable_at]
                .into_iter()
                .all(|v| (0.01..=1.).contains(&v))
            || !self.origin.iter().all(|v| v.abs() <= 50.)
            || self.panels.len() > spec.panels.len()
        {
            return Err("vehicle.damage · geçersiz eşik veya kaynak konumu".into());
        }
        for (i, p) in self.panels.iter().enumerate() {
            if !spec.panels.iter().any(|s| s.id == p.id)
                || self.panels[..i].iter().any(|s| s.id == p.id)
                || !p.center.iter().all(|v| v.abs() <= 50.)
                || !p.size.iter().all(|v| (0.025..=50.).contains(v))
            {
                return Err(
                    "vehicle.damage.panels · benzersiz panel kimliği, merkez ve boyut gerekiyor"
                        .into(),
                );
            }
        }
        Ok(())
    }
}
