//! UI16 · Sahne, şablon dosyası olmasa da çalışır. Taban yalnızca editörde
//! son uygulanan sürüm, sahnedeki örnek ve güncel kaynak karşılaştırması içindir.
use super::{Document, MAX_NODES, Node, valid_id};
use serde::{Deserialize, Deserializer, Serialize, de};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabLink {
    pub schema: u32,
    /// Proje içindeki şablon anahtarı. Bir dosya yolu değildir.
    pub source: String,
    /// Kaynak kimliği → sahne kimliği. Yerelde silinenler de saklanır.
    #[serde(deserialize_with = "read_members")]
    pub members: BTreeMap<String, String>,
    pub base: Vec<Node>,
}

// BTreeMap varsayılan olarak yinelenen JSON anahtarını sessizce değiştirir.
fn read_members<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, String>, D::Error> {
    struct Members;
    impl<'de> de::Visitor<'de> for Members {
        type Value = BTreeMap<String, String>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Şablon kimlik eşlemesi")
        }
        fn visit_map<M: de::MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut result = BTreeMap::new();
            while let Some((key, id)) = map.next_entry()? {
                if result.len() >= MAX_NODES || result.insert(key, id).is_some() {
                    return Err(de::Error::custom("Fazla veya yinelenen şablon üyesi"));
                }
            }
            Ok(result)
        }
    }
    d.deserialize_map(Members)
}

impl PrefabLink {
    pub fn validate(&self, owner: &str) -> Result<(), String> {
        self.check(owner, &mut HashSet::new())
    }

    fn check<'a>(&'a self, owner: &str, claimed: &mut HashSet<&'a str>) -> Result<(), String> {
        if self.schema != 1 || !valid_id(&self.source) {
            return Err("Geçersiz şablon sürümü veya kaynak anahtarı".into());
        }
        if self.members.len() != self.base.len() || self.base.len() > MAX_NODES {
            return Err("Şablon üye listesi tabanla uyuşmuyor".into());
        }
        let mut root = None;
        for node in &self.base {
            if node.prefab.is_some()
                || node.scatter.is_some()
                || node.sun.is_some()
                || node.camera.is_some()
            {
                return Err(format!("Şablonda desteklenmeyen bileşen · {}", node.id));
            }
            let id = self
                .members
                .get(&node.id)
                .ok_or_else(|| format!("Eksik şablon üyesi · {}", node.id))?;
            if !valid_id(id) || !claimed.insert(id) {
                return Err(format!("Geçersiz veya ortak şablon üyesi · {id}"));
            }
            if node.parent.is_none() && root.replace(id.as_str()).is_some() {
                return Err("Şablon tek köklü olmalı".into());
            }
        }
        if root != Some(owner) {
            return Err("Şablon kökü bu örnekle uyuşmuyor".into());
        }
        Document::resolve_nodes(&self.base)?;
        Ok(())
    }
}

// Sahne dalını burada taban ile eşitleme. Yerel silme ve başka bir dalın
// altına taşıma geçerlidir. Bir kimlik iki örnek adına ayrılamaz.
pub(super) fn validate_links(nodes: &[Node]) -> Result<(), String> {
    let mut claimed = HashSet::new();
    for n in nodes {
        if let Some(link) = &n.prefab {
            link.check(&n.id, &mut claimed)
                .map_err(|e| format!("{} · {e}", n.id))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn fixture() -> Value {
        json!({"schema":1,"nodes":[
            {"id":"chair","parent":"outside","mesh":"box"},
            {"id":"outside"},
            {"id":"room","prefab":{
                "schema":1,"source":"sitting-area",
                "members":{"seat":"chair","light":"removed","root":"room"},
                "base":[{"id":"seat","mesh":"box","parent":"root"},
                        {"id":"light","parent":"root","light":{}},
                        {"id":"root"}]
            }}
        ]})
    }

    #[test]
    fn prefab_accepts_local_removal_and_reparenting_and_round_trips_in_scene() {
        let doc = Document::parse(&fixture().to_string()).unwrap();
        let link = doc.nodes[2].prefab.as_ref().unwrap();
        link.validate("room").unwrap();
        assert_eq!(link.members["light"], "removed");
        assert_eq!(doc.slots(), 3);
        let text = serde_json::to_string(&doc).unwrap();
        assert_eq!(Document::parse(&text).unwrap(), doc);
        let single = r#"{"schema":1,"nodes":[{"id":"body","mesh":"box",
            "prefab":{"schema":1,"source":"post","members":{"stop":"body"},
                      "base":[{"id":"stop","mesh":"box"}]}}]}"#;
        Document::parse(single).unwrap();
        let old = Document::parse(r#"{"schema":1,"nodes":[{"id":"body"}]}"#).unwrap();
        assert!(!serde_json::to_string(&old).unwrap().contains("prefab"));
    }

    #[test]
    fn prefab_rejects_partial_duplicate_or_misdirected_bindings() {
        let mut scene = fixture();
        for (field, bad) in [
            ("schema", json!(2)),
            ("source", json!("../bad")),
            ("unknown", json!(true)),
            ("members", json!({"root":"room","seat":"chair"})),
            ("members", json!({"root":"room","seat":"chair","extra":"e"})),
            (
                "members",
                json!({"root":"room","seat":"chair","light":"chair"}),
            ),
            (
                "members",
                json!({"root":"room","seat":"chair","light":"bad:id"}),
            ),
            (
                "members",
                json!({"root":"outside","seat":"chair","light":"removed"}),
            ),
        ] {
            scene["nodes"][2]["prefab"][field] = bad;
            assert!(Document::parse(&scene.to_string()).is_err(), "{scene}");
            scene = fixture();
        }
        let repeated = scene
            .to_string()
            .replace(r#""seat":"chair""#, r#""seat":"older","seat":"chair""#);
        assert!(Document::parse(&repeated).is_err());
        let mut other = scene["nodes"][2].clone();
        other["id"] = json!("room2");
        other["prefab"]["members"]["root"] = json!("room2");
        other["prefab"]["members"]["seat"] = json!("chair2");
        scene["nodes"].as_array_mut().unwrap().push(other);
        // İki örnekteki tek ortak kimlik, sahneden zaten silinmiş bir üye.
        assert!(Document::parse(&scene.to_string()).is_err());
    }

    #[test]
    fn prefab_rejects_nested_recipes_and_malformed_source_hierarchy() {
        for bad in [
            json!({"camera":{}}),
            json!({"sun":{"intensity":1.}}),
            json!({"scatter":crate::document::scatter::Scatter::default()}),
            json!({"prefab":fixture()["nodes"][2]["prefab"]}),
            json!({"parent":null}),
            json!({"parent":"missing"}),
            json!({"parent":"seat"}),
            json!({"transform":{"scale":[1,-1,1]}}),
        ] {
            let mut scene = fixture();
            scene["nodes"][2]["prefab"]["base"][0]
                .as_object_mut()
                .unwrap()
                .extend(bad.as_object().unwrap().clone());
            assert!(Document::parse(&scene.to_string()).is_err(), "{scene}");
        }
    }
}
