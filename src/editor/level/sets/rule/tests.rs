use super::*;

#[test]
fn empty_and_invalid_rules_never_select_the_whole_scene() {
    let doc = Document::parse(r#"{"schema":1,"nodes":[{"id":"root"}]}"#).unwrap();
    let mut rule = Rule::default();
    for text in ["", "  "] {
        rule.text = text.into();
        assert!(rule.is_empty() && !rule.valid());
        assert_eq!(rule.matches(&doc), Some(vec![]));
    }
    rule.kind = Kind::Group;
    assert!(rule.valid());
    assert_eq!(rule.matches(&doc), Some(vec![0]));
    rule.text = "İ".repeat(96);
    assert!(rule.valid());
    rule.text.push('x');
    assert!(!rule.valid());
    rule.text = "root\t".into();
    assert!(!rule.valid());
    rule.text = "  root ".into();
    assert!(rule.valid());
    for id in ["", "../root", "two words"] {
        rule.parent = Some(id.into());
        assert!(!rule.valid());
    }
}

#[test]
fn persisted_filters_are_language_independent_and_strict() {
    let data = serde_json::json!({
        "kind":"spot", "collision":"fixed", "text":"tünel", "parent":"road-1"
    });
    let rule: Rule = serde_json::from_value(data.clone()).unwrap();
    assert_eq!(rule.kind, Kind::Spot);
    assert_eq!(rule.collision, Collision::Fixed);
    assert_eq!(serde_json::to_value(rule).unwrap(), data);
    for (key, value) in [("kind", "unknown"), ("collision", "bad"), ("other", "x")] {
        let mut invalid = data.clone();
        invalid[key] = value.into();
        assert!(serde_json::from_value::<Rule>(invalid).is_err());
    }
    for lang in [Lang::Tr, Lang::En] {
        let kinds: HashSet<_> = Kind::ALL.iter().map(|kind| kind.label(lang)).collect();
        let states: HashSet<_> = Collision::ALL.iter().map(|c| c.label(lang)).collect();
        assert_eq!(kinds.len(), 12);
        assert_eq!(states.len(), 6);
    }
}

#[test]
fn components_and_collisions_match_independently() {
    let mut doc = Document::parse(
        r#"{"schema":1,"nodes":[
            {"id":"sun","sun":{"intensity":1}},
            {"id":"lamp","light":{"kind":"point"}},
            {"id":"post","mesh":{"model":"assets/post.glb"},"body":{"boxSize":[1,2,1]},
                "camera":{},"light":{"kind":"spot"}},
            {"id":"glass","mesh":"box"},
            {"id":"ball","mesh":"sphere","body":{"dynamic":true}},
            {"id":"floor","mesh":"ground","body":{}},
            {"id":"regent","vehicle":{}},
            {"id":"root"},
            {"id":"scatter"}
        ]}"#,
    )
    .unwrap();
    doc.nodes[8].scatter = Some(Default::default());
    doc.resolve().unwrap();
    for (kind, expected) in [
        (Kind::Light, vec![0, 1, 2]),
        (Kind::Sun, vec![0]),
        (Kind::Point, vec![1]),
        (Kind::Spot, vec![2]),
        (Kind::Model, vec![2]),
        (Kind::Camera, vec![2]),
        (Kind::Box, vec![3]),
        (Kind::Sphere, vec![4]),
        (Kind::Ground, vec![5]),
        (Kind::Vehicle, vec![6]),
        (Kind::Group, vec![7, 8]),
    ] {
        let rule = Rule {
            kind,
            ..Rule::default()
        };
        assert_eq!(rule.matches(&doc), Some(expected), "{kind:?}");
    }
    for (collision, expected) in [
        (Collision::Enabled, vec![2, 4, 5, 6]),
        (Collision::Fixed, vec![2, 5]),
        (Collision::Dynamic, vec![4]),
        (Collision::Off, vec![3]),
        (Collision::Chassis, vec![6]),
    ] {
        let rule = Rule {
            collision,
            ..Rule::default()
        };
        assert_eq!(rule.matches(&doc), Some(expected), "{collision:?}");
    }
}

#[test]
fn nested_scope_combines_all_filters_and_tracks_live_edits_in_document_order() {
    let mut doc = Document::parse(
        r#"{"schema":1,"nodes":[
            {"id":"a","name":"Çıkış · Işık","parent":"east","mesh":"box","body":{}},
            {"id":"ISIK-2","parent":"road","mesh":"box","body":{}},
            {"id":"b","name":"Işık","parent":"road","mesh":"box"},
            {"id":"c","name":"Işık","parent":"road","mesh":"sphere","body":{}},
            {"id":"d","name":"Işık","parent":"other","mesh":"box","body":{}},
            {"id":"e","name":"Levha","parent":"road","mesh":"box","body":{}},
            {"id":"east","parent":"road"},
            {"id":"road","name":"Yol"},
            {"id":"other","name":"Yol"}
        ]}"#,
    )
    .unwrap();
    let rule = Rule {
        kind: Kind::Box,
        text: "  isik  ".into(),
        parent: Some("road".into()),
        collision: Collision::Fixed,
    };
    let before = doc.clone();
    assert_eq!(rule.matches(&doc), Some(vec![0, 1]));
    assert_eq!(doc, before);
    // Turkish folding does not infer stems or suffixes.
    doc.nodes[0].name = "Çıkış Işığı".into();
    assert_eq!(rule.matches(&doc), Some(vec![1]));
    doc.nodes[0].name = "Çıkış · Işık".into();
    doc.nodes[7].name = "Yeni yol".into();
    doc.reparent("east", Some("other")).unwrap();
    doc.reparent("d", Some("road")).unwrap();
    assert_eq!(rule.matches(&doc), Some(vec![1, 4]));
    let mut new = doc.nodes[4].clone();
    new.id = "lamp".into();
    doc.nodes.push(new);
    assert_eq!(rule.matches(&doc), Some(vec![1, 4, 9]));
    doc.nodes[9].name = "Levha".into();
    doc.nodes[1].body = None;
    assert_eq!(rule.matches(&doc), Some(vec![4]));
}

#[test]
fn missing_parent_and_empty_branch_are_distinct_and_cycles_are_bounded() {
    let mut doc = Document::parse(
        r#"{"schema":1,"nodes":[{"id":"road","name":"Yol"},{"id":"other","name":"Yol"}]}"#,
    )
    .unwrap();
    let rule = Rule {
        parent: Some("road".into()),
        ..Rule::default()
    };
    let root = doc.nodes.remove(0);
    assert_eq!(rule.matches(&doc), None);
    doc.nodes.push(root);
    assert_eq!(rule.matches(&doc), Some(vec![]));
    doc.reparent("other", Some("road")).unwrap();
    assert_eq!(rule.matches(&doc), Some(vec![0]));
    // D1 döngüleri reddeder. Geçici bir bozuk dalda da tarama sonlanmalı
    // ve üst nesne, kendi alt üyesi olarak seçilmemeli.
    doc.nodes[1].parent = Some("other".into());
    assert!(doc.resolve().is_err());
    assert_eq!(rule.matches(&doc), Some(vec![0]));
}

#[test]
fn deepest_valid_branch_can_be_stored_child_first() {
    let doc = Document {
        schema: 1,
        fog: None,
        nodes: (0..64)
            .rev()
            .map(|i| Node {
                id: format!("g{i}"),
                parent: (i > 0).then(|| format!("g{}", i - 1)),
                ..Node::default()
            })
            .collect(),
    };
    doc.resolve().unwrap();
    let rule = Rule {
        parent: Some("g0".into()),
        ..Rule::default()
    };
    assert_eq!(rule.matches(&doc), Some((0..63).collect()));
}
