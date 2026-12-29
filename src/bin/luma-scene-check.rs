//! J01 için salt veri denetimi. Proje kodunu yüklemez.
use luma_engine::document::{Document, valid_id};
use std::collections::{BTreeMap, BTreeSet};

fn check() -> Result<(), String> {
    let mut request: serde_json::Value =
        serde_json::from_reader(std::io::stdin().lock()).map_err(|e| e.to_string())?;
    if let Some(map) = request.as_object_mut().and_then(|m| m.remove("$input")) {
        let bindings =
            serde_json::from_value(map).map_err(|e| format!("Game.json · input · {e}"))?;
        luma_engine::actions::validate(&bindings)?;
    }
    let input: BTreeMap<String, String> =
        serde_json::from_value(request).map_err(|e| e.to_string())?;
    let mut report = BTreeMap::new();
    for (name, source) in input {
        if !valid_id(&name) {
            return Err("Geçersiz sahne adı".into());
        }
        let doc =
            Document::parse(&source).map_err(|e| format!("scenes/{name}.luma.scene.json · {e}"))?;
        let assets: BTreeSet<_> = doc.nodes.iter().flat_map(|n| n.assets()).collect();
        report.insert(
            name,
            serde_json::json!({"nodes":doc.nodes.len(),"assets":assets}),
        );
    }
    println!("{}", serde_json::to_string(&report).unwrap());
    Ok(())
}
fn main() {
    if let Err(e) = check() {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
