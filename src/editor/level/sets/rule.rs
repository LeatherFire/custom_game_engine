//! UI15 · Kurallar D1 belgesinin o anki halini tarar. Görünürlük ve
//! seçim kilitleri, elle oluşturulan listelerle aynı aşamada uygulanır.
use super::*;
use crate::editor::content::fold;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Rule {
    pub kind: Kind,
    pub text: String,
    pub parent: Option<String>,
    pub collision: Collision,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(super) enum Kind {
    #[default]
    Any,
    Light,
    Sun,
    Point,
    Spot,
    Vehicle,
    Camera,
    Model,
    Ground,
    Box,
    Sphere,
    Group,
}

impl Kind {
    pub const ALL: &'static [Self] = &[
        Self::Any,
        Self::Light,
        Self::Sun,
        Self::Point,
        Self::Spot,
        Self::Vehicle,
        Self::Camera,
        Self::Model,
        Self::Ground,
        Self::Box,
        Self::Sphere,
        Self::Group,
    ];

    pub fn label(self, l: Lang) -> &'static str {
        match self {
            Self::Any => l.t("Tümü", "Any"),
            Self::Light => l.t("Tüm ışıklar", "All lights"),
            Self::Sun => l.t("Güneş", "Sun"),
            Self::Point => l.t("Nokta ışık", "Point light"),
            Self::Spot => l.t("Spot ışık", "Spot light"),
            Self::Vehicle => l.t("Araç", "Vehicle"),
            Self::Camera => l.t("Kamera", "Camera"),
            Self::Model => "glTF",
            Self::Ground => l.t("Zemin", "Ground"),
            Self::Box => l.t("Küp", "Cube"),
            Self::Sphere => l.t("Küre", "Sphere"),
            Self::Group => l.t("Grup", "Group"),
        }
    }

    // Tek bir düğüm hem model hem ışık taşıyabilir. Ağacın gösterdiği
    // simge, aynı düğümdeki diğer bileşenleri aramadan çıkarmamalı.
    pub(super) fn matches(self, n: &Node) -> bool {
        match self {
            Self::Any => true,
            Self::Light => n.light.is_some() || n.sun.is_some(),
            Self::Sun => n.sun.is_some(),
            Self::Point => n.light.as_ref().is_some_and(|l| l.kind == LightKind::Point),
            Self::Spot => n.light.as_ref().is_some_and(|l| l.kind == LightKind::Spot),
            Self::Vehicle => n.vehicle.is_some(),
            Self::Camera => n.camera.is_some(),
            Self::Model => matches!(n.mesh, Some(Mesh::Model(_))),
            Self::Ground => matches!(n.mesh, Some(Mesh::Ground)),
            Self::Box => matches!(n.mesh, Some(Mesh::Box)),
            Self::Sphere => matches!(n.mesh, Some(Mesh::Sphere)),
            Self::Group => {
                n.mesh.is_none()
                    && n.vehicle.is_none()
                    && n.camera.is_none()
                    && n.sun.is_none()
                    && n.light.is_none()
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(super) enum Collision {
    #[default]
    Any,
    Enabled,
    Fixed,
    Dynamic,
    Off,
    Chassis,
}

impl Collision {
    pub const ALL: &'static [Self] = &[
        Self::Any,
        Self::Enabled,
        Self::Fixed,
        Self::Dynamic,
        Self::Off,
        Self::Chassis,
    ];

    pub fn label(self, l: Lang) -> &'static str {
        match self {
            Self::Any => l.t("Tümü", "Any"),
            Self::Enabled => l.t("Açık", "Enabled"),
            Self::Fixed => l.t("Sabit", "Fixed"),
            Self::Dynamic => l.t("Dinamik", "Dynamic"),
            Self::Off => l.t("Kapalı", "Off"),
            Self::Chassis => l.t("Şasi", "Chassis"),
        }
    }

    fn matches(self, n: &Node) -> bool {
        match self {
            Self::Any => true,
            Self::Enabled => n.body.is_some() || n.vehicle.is_some(),
            Self::Fixed => n.body.is_some_and(|b| !b.dynamic),
            Self::Dynamic => n.body.is_some_and(|b| b.dynamic),
            Self::Off => n.mesh.is_some() && n.body.is_none(),
            Self::Chassis => n.vehicle.is_some(),
        }
    }
}

impl Rule {
    pub fn is_empty(&self) -> bool {
        self.kind == Kind::Any
            && self.collision == Collision::Any
            && self.parent.is_none()
            && self.text.trim().is_empty()
    }

    pub fn valid(&self) -> bool {
        !self.is_empty()
            && self.text.chars().count() <= 96
            && !self.text.chars().any(char::is_control)
            && self.parent.as_deref().is_none_or(valid_id)
    }

    /// Eksik üst kimliğinde None, mevcut ama boş dalda Some([]).
    /// Eşleşme sırası ağacın katlanmasından ve dilinden bağımsızdır.
    pub fn matches(&self, doc: &Document) -> Option<Vec<usize>> {
        if !self.valid() {
            return Some(vec![]);
        }
        let scope = match self.parent.as_deref() {
            Some(id) => Some(descendants(doc, id)?),
            None => None,
        };
        let text = fold(self.text.trim());
        let mut found = Vec::new();
        for (i, n) in doc.nodes.iter().enumerate() {
            if scope.as_ref().is_some_and(|mask| !mask[i])
                || !self.kind.matches(n)
                || !self.collision.matches(n)
            {
                continue;
            }
            if text.is_empty() || fold(&n.name).contains(&text) || fold(&n.id).contains(&text) {
                found.push(i);
            }
        }
        Some(found)
    }
}

// Çocuk üstten önce kaydedilmiş olabilir. Önce ilişkileri kur, sonra
// her dalı en fazla bir kez dolaş. Üst nesnenin kendisi kapsama girmez.
fn descendants(doc: &Document, parent: &str) -> Option<Vec<bool>> {
    let root = doc.index(parent).ok()?;
    let mut children = HashMap::<&str, Vec<usize>>::new();
    for (i, node) in doc.nodes.iter().enumerate() {
        if let Some(id) = node.parent.as_deref() {
            children.entry(id).or_default().push(i);
        }
    }
    let mut included = vec![false; doc.nodes.len()];
    let mut pending = vec![root];
    while let Some(i) = pending.pop() {
        if !std::mem::replace(&mut included[i], true)
            && let Some(branch) = children.get(doc.nodes[i].id.as_str())
        {
            pending.extend_from_slice(branch);
        }
    }
    included[root] = false;
    Some(included)
}
