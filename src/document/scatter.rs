//! Deterministic editor recipes. Players load the ordinary child nodes in
//! the document, never a generator, script, asset loader or editor plug-in.
use super::{Deserialize, Mesh, Serialize, asset, valid_id};

pub const MAX_SAMPLES: usize = 4096;
pub const MAX_VARIANTS: usize = 16;
pub const MAX_ZONES: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pattern {
    #[default]
    Area,
    Line,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub mesh: Mesh,
    pub weight: u32,
    pub scale: f64,
    /// Explicit offset from the asset's lowest point in local metres.
    pub lift: f64,
}
impl Choice {
    pub fn new(mesh: Mesh) -> Self {
        Self {
            mesh,
            weight: 1,
            scale: 1.,
            lift: 0.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    /// XZ relative to the group origin.
    pub center: [f64; 2],
    pub radius: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Scatter {
    pub schema: u8,
    pub pattern: Pattern,
    pub seed: u32,
    /// XZ span of the rectangle or directed segment, in local metres.
    pub extent: [f64; 2],
    pub spacing: f64,
    pub jitter: f64,
    pub max_slope_deg: f64,
    pub scale: [f64; 2],
    pub yaw_deg: f64,
    pub random_yaw_deg: f64,
    pub avoid_existing: bool,
    pub padding: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
    pub choices: Vec<Choice>,
    pub zones: Vec<Zone>,
    /// Stable slot -> node binding. A point disappearing does not redirect
    /// handles on the remaining points. Revision protects manual edits.
    pub members: Vec<(u32, String)>,
    pub revision: String,
}
impl Default for Scatter {
    fn default() -> Self {
        Self {
            schema: 1,
            pattern: Pattern::Area,
            seed: 42,
            extent: [12., 8.],
            spacing: 2.,
            jitter: 0.6,
            max_slope_deg: 35.,
            scale: [0.85, 1.15],
            yaw_deg: 0.,
            random_yaw_deg: 180.,
            avoid_existing: true,
            padding: 0.3,
            surface: None,
            choices: vec![Choice::new(Mesh::Box)],
            zones: vec![],
            members: vec![],
            revision: String::new(),
        }
    }
}
impl Scatter {
    pub fn validate(&self) -> Result<(), String> {
        let coord = |x: f64| x.abs() <= 100000.;
        let scale = |x: f64| (0.001..=1000.).contains(&x);
        if self.schema != 1
            || !self.extent.into_iter().all(coord)
            || !(0.05..=10000.).contains(&self.spacing)
            || !(0.0..=1.).contains(&self.jitter)
            || !(0.0..=90.).contains(&self.max_slope_deg)
            || !self.scale.into_iter().all(scale)
            || self.scale[0] > self.scale[1]
            || !(-360.0..=360.).contains(&self.yaw_deg)
            || !(0.0..=180.).contains(&self.random_yaw_deg)
            || !(0.0..=10000.).contains(&self.padding)
            || self.surface.as_deref().is_some_and(|id| !valid_id(id))
            || self.choices.is_empty()
            || self.choices.len() > MAX_VARIANTS
            || self.zones.len() > MAX_ZONES
            || self.members.len() > MAX_SAMPLES
            || self.revision.len() > 64
        {
            return Err("Geçersiz dağıtım kuralı / Invalid scatter rule".into());
        }
        for choice in &self.choices {
            if !(1..=10000).contains(&choice.weight)
                || !scale(choice.scale)
                || choice.lift.abs() > 1000.
                || match &choice.mesh {
                    Mesh::Model(p) => !asset(p, &["glb", "gltf"]),
                    Mesh::Box | Mesh::Sphere => false,
                    Mesh::Ground => true,
                }
            {
                return Err("Dağıtım modeli / Invalid scatter model".into());
            }
        }
        for z in &self.zones {
            if !z.center.into_iter().all(coord) || !(0.01..=100000.).contains(&z.radius) {
                return Err("Engel / Invalid exclusion".into());
            }
        }
        let mut slots = std::collections::HashSet::new();
        let mut ids = std::collections::HashSet::new();
        for (slot, id) in &self.members {
            if !valid_id(id) || !slots.insert(*slot) || !ids.insert(id) {
                return Err("Dağıtım kimliği / Invalid scatter ID".into());
            }
        }
        Ok(())
    }
}
