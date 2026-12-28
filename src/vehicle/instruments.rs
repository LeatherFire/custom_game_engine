//! Cosmetic controls rigidly attached to the cabin. The dial mesh is
//! authored at zero, in vehicle axes, with the GLB origin on its shaft.
use super::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VehicleDial {
    pub model: String,
    pub pivot: [f64; 3],
    pub axis: [f64; 3],
    /// From zero to right lock for steering, zero to full scale for speed.
    /// May include multiple turns. A negative value reverses rotation.
    pub angle_deg: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VehicleSelector {
    pub model: String,
    /// Marker centres in metres in the chassis frame. All positive
    /// ratios use the same drive slot on a column-shift indicator.
    pub reverse: [f64; 3],
    pub neutral: [f64; 3],
    pub drive: [f64; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct VehicleInstruments {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steering_wheel: Option<VehicleDial>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speedometer: Option<VehicleDial>,
    /// Longitudinal speed in metres per second at the final graduation.
    pub full_scale_mps: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<VehicleSelector>,
}
impl Default for VehicleInstruments {
    fn default() -> Self {
        Self {
            steering_wheel: None,
            speedometer: None,
            full_scale_mps: 200. / 3.6,
            selector: None,
        }
    }
}

impl VehicleInstruments {
    pub fn models(&self) -> impl Iterator<Item = &str> {
        self.steering_wheel
            .iter()
            .chain(&self.speedometer)
            .map(|d| d.model.as_str())
            .chain(self.selector.iter().map(|s| s.model.as_str()))
    }
    pub(super) fn check(&self) -> Result<(), String> {
        let position = |p: [f64; 3]| p.into_iter().all(|v| v.abs() <= 50.);
        for (name, dial) in [
            ("steeringWheel", &self.steering_wheel),
            ("speedometer", &self.speedometer),
        ] {
            if let Some(d) = dial
                && (!position(d.pivot)
                    || !d.axis.iter().all(|x| x.abs() <= 1e6)
                    || glam::DVec3::from_array(d.axis).length_squared() < 1e-12
                    || !(0.001..=3600.).contains(&d.angle_deg.abs()))
            {
                return Err(format!(
                    "Geçersiz gösterge ekseni veya açısı · instruments.{name}"
                ));
            }
        }
        if !(0.1..=1000.).contains(&self.full_scale_mps) {
            return Err(
                "Hız göstergesi ölçeği 0,1–1000 m/s olmalı · instruments.fullScaleMps".into(),
            );
        }
        if let Some(s) = &self.selector
            && ![s.reverse, s.neutral, s.drive].into_iter().all(position)
        {
            return Err("Geçersiz vites işareti konumu · instruments.selector".into());
        }
        Ok(())
    }
}
