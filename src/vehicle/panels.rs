//! An independently authored piece of bodywork. Local origin at the pivot,
//! vertices in the closed orientation. No second rigid body or collider.
use super::{Deserialize, Serialize, VehicleSpec};

pub const MAX_PANELS: usize = 32;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct VehiclePanel {
    pub id: String,
    pub model: String,
    /// Optional sash sharing this pivot. Hidden in a studio cutaway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upper_model: Option<String>,
    /// Metres in the chassis coordinate system.
    #[serde(default)]
    pub pivot: [f64; 3],
    #[serde(default = "up")]
    pub axis: [f64; 3],
    /// Signed local rotation at full travel. Zero means fixed bodywork.
    #[serde(default)]
    pub angle_deg: f64,
    /// Duration in seconds for a whole stroke.
    #[serde(default = "stroke")]
    pub seconds: f64,
    /// Hide the whole piece in the editor's section view.
    #[serde(default)]
    pub cutaway: bool,
}

fn up() -> [f64; 3] {
    [0., 1., 0.]
}
fn stroke() -> f64 {
    0.7
}

impl VehiclePanel {
    pub fn new(id: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            model: model.into(),
            upper_model: None,
            pivot: [0.; 3],
            axis: up(),
            angle_deg: 0.,
            seconds: stroke(),
            cutaway: false,
        }
    }
    pub fn hinge(mut self, pivot: [f64; 3], axis: [f64; 3], angle_deg: f64, seconds: f64) -> Self {
        self.pivot = pivot;
        self.axis = axis;
        self.angle_deg = angle_deg;
        self.seconds = seconds;
        self
    }
    pub fn models(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.model.as_str()).chain(self.upper_model.as_deref())
    }
}

impl VehicleSpec {
    pub fn body_models(&self) -> impl Iterator<Item = &str> {
        self.chassis
            .iter()
            .map(String::as_str)
            .chain(self.panels.iter().flat_map(VehiclePanel::models))
    }

    pub(super) fn check_panels(&self) -> Result<(), String> {
        if self.panels.len() > MAX_PANELS {
            return Err(format!("Araç en fazla {MAX_PANELS} panel alır"));
        }
        for (i, panel) in self.panels.iter().enumerate() {
            if !crate::document::valid_id(&panel.id)
                || self.panels[..i].iter().any(|p| p.id == panel.id)
                || !panel.pivot.iter().all(|x| x.abs() <= 50.)
                || !panel.axis.iter().all(|x| x.abs() <= 1e6)
                || glam::DVec3::from_array(panel.axis).length_squared() < 1e-12
                || !(0.0..=180.).contains(&panel.angle_deg.abs())
                || !(0.01..=60.).contains(&panel.seconds)
            {
                return Err(format!("Geçersiz araç paneli · panels[{i}]"));
            }
        }
        Ok(())
    }
}
