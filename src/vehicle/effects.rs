//! Optional vehicle bindings. They describe content, not a second mixer or
//! renderer. Absent entries leave scene audio and glTF emission unchanged.
use super::VehicleSpec;
use serde::{Deserialize, Serialize};

/// Paths are project-relative WAV files. An omitted layer stays silent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct VehicleAudio {
    /// One complete loop at engine.idleRpm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle: Option<String>,
    /// A loaded engine at throttleRpm, pitched from the crankshaft.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub throttle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub throttle_rpm: Option<f64>,
    /// One loop of tyre scrub. Requires a loaded, slipping tyre.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skid: Option<String>,
    /// One suspension impact. Not a body collision or a continuous loop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<String>,
    /// Linear trim before distance attenuation and master gain.
    pub volume: f32,
}

impl Default for VehicleAudio {
    fn default() -> Self {
        Self {
            idle: None,
            throttle: None,
            throttle_rpm: None,
            skid: None,
            impact: None,
            volume: 1.,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum VoiceKind {
    Idle,
    Throttle,
    Skid,
    Impact,
}

impl VehicleAudio {
    pub(crate) fn sources(&self) -> impl Iterator<Item = (VoiceKind, &str)> {
        use VoiceKind::*;
        [
            (Idle, &self.idle),
            (Throttle, &self.throttle),
            (Skid, &self.skid),
            (Impact, &self.impact),
        ]
        .into_iter()
        .filter_map(|(key, path)| path.as_deref().map(|p| (key, p)))
    }
}

/// Exact, case-sensitive glTF material names on the chassis and body panels. Intensities
/// multiply the authored emission, including any emissive texture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VehicleLamp {
    pub materials: Vec<String>,
    pub on: f32,
    pub off: f32,
}
impl Default for VehicleLamp {
    fn default() -> Self {
        Self {
            materials: Vec::new(),
            on: 12.,
            off: 0.,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VehicleLamps {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brake: Option<VehicleLamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverse: Option<VehicleLamp>,
}
impl VehicleLamps {
    pub fn materials(&self) -> impl Iterator<Item = &str> {
        self.brake
            .iter()
            .chain(&self.reverse)
            .flat_map(|lamp| lamp.materials.iter().map(String::as_str))
    }

    pub(crate) fn factor(&self, name: &str, braking: bool, reverse: bool) -> Option<f32> {
        for (item, active) in [(&self.brake, braking), (&self.reverse, reverse)] {
            if let Some(lamp) = item
                && lamp.materials.iter().any(|s| s == name)
            {
                return Some(if active { lamp.on } else { lamp.off });
            }
        }
        None
    }
}
impl VehicleSpec {
    pub(super) fn check_effects(&self) -> Result<(), String> {
        if let Some(a) = &self.audio {
            if !(0.0..=1.).contains(&a.volume)
                || a.throttle_rpm
                    .is_some_and(|r| !(100.0..=100_000.).contains(&r))
            {
                return Err("Geçersiz araç sesi · volume / throttleRpm".into());
            }
            for (_, file) in a.sources() {
                if !crate::document::asset(file, &["wav"]) || !crate::scene::valid_sound_path(file)
                {
                    return Err(format!(
                        "Araç sesi için assets/ altında WAV gerekli · {file}"
                    ));
                }
            }
        }
        if let Some(l) = &self.lamps {
            if self.body_models().next().is_none() && l.materials().next().is_some() {
                return Err("Lamba için bir şasi modeli gerekli".into());
            }
            let mut names = std::collections::BTreeSet::new();
            for lamp in l.brake.iter().chain(&l.reverse) {
                if !(1..=16).contains(&lamp.materials.len())
                    || ![lamp.on, lamp.off].iter().all(|n| (0.0..=256.).contains(n))
                {
                    return Err("Geçersiz araç lambası · materials / on / off".into());
                }
                for key in &lamp.materials {
                    if key.trim().is_empty()
                        || key.len() > 192
                        || key.chars().any(char::is_control)
                        || !names.insert(key)
                    {
                        return Err(format!("Geçersiz veya yinelenen lamba malzemesi · {key}"));
                    }
                }
            }
        }
        Ok(())
    }
}
