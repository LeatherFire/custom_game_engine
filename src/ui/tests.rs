use super::*;
use crate::scene::Scene;

fn packet(s: &str) -> Vec<f32> {
    let mut data = vec![0.; 16];
    data[0] = 32.;
    data[15] = s.len() as f32;
    data.extend(s.bytes().map(f32::from));
    data
}

#[test]
fn bounded_wire_edits_and_typed_commands_share_ids() {
    let mut scene = Scene::default();
    let mount = packet(
        r#"{"op":"mount","node":{"kind":"panel","id":"kök","children":[{"kind":"button","id":"a","text":"Çıkış"}]}}"#,
    );
    scene.apply(&mount).unwrap();
    assert!(scene.apply(&mount).is_err());
    assert!(scene.apply(&mount[..mount.len() - 1]).is_err());
    let mut bad = mount.clone();
    bad[15] = 1_048_577.;
    assert!(scene.apply(&bad).is_err());
    bad[15] = mount[15];
    bad[16] = 256.;
    assert!(scene.apply(&bad).is_err());
    bad[0] = 48.;
    assert!(scene.apply(&bad).is_err());
    assert_eq!(scene.ui.node("a").unwrap().text, "Çıkış");
    let mut commands = Commands::default();
    commands.ui().text("a", "Devam");
    scene.apply_commands(&mut commands).unwrap();
    assert_eq!(scene.ui.node("a").unwrap().text, "Devam");
    for s in [
        r#"{"op":"set","id":"a","patch":{"value":2}}"#,
        r#"{"op":"set","id":"a","patch":{"text":"yeni","unknown":1}}"#,
        r#"{"op":"set","id":"a","patch":{}}"#,
        r#"{"op":"remove","id":"x"}"#,
        r#"{"op":"mount","node":{"kind":"panel","id":"b","children":[{"kind":"button","id":"a"}]}}"#,
    ] {
        assert!(scene.apply(&packet(s)).is_err(), "{s}");
    }
    assert!(scene.ui.node("b").is_none());
    assert_eq!(scene.ui.node("a").unwrap().text, "Devam");
    scene
        .apply(&packet(r#"{"op":"remove","id":"kök"}"#))
        .unwrap();
    assert!(scene.ui.node("a").is_none());
    scene.apply(&mount).unwrap();
    scene.apply(&[0.; 16]).unwrap();
    assert!(scene.ui.roots.is_empty());
}
