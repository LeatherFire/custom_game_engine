use super::*;
use crate::editor::level::tests::sandbox;
use serde_json::json;
use std::fs;

fn scene() -> Version {
    Version {
        doc: Document::parse(r#"{"schema":1,"nodes":[{"id":"floor","mesh":"box"}]}"#).unwrap(),
        selected: None,
        others: vec![],
        serials: Default::default(),
    }
}

fn chairs() -> Rule {
    Rule {
        text: "chair".into(),
        ..Default::default()
    }
}

fn load(path: &Path, v: &Version) -> Rules {
    Rules::load(LocalFile::at(Some(path.to_owned())), v)
}

#[test]
fn names_are_unique_within_rules_and_do_not_affect_manual_lists() {
    let root = sandbox("ui15-rules-edit");
    let path = root.join("rules.json");
    let v = scene();
    let list_path = root.join("sets.json");
    let mut lists = Sets::load(LocalFile::at(Some(list_path.clone())), &v);
    lists
        .change(
            Command::Create("İç ışık".into()),
            vec!["floor".into()],
            Lang::Tr,
        )
        .unwrap();
    let before = fs::read(&list_path).unwrap();

    let mut rules = load(&path, &v);
    let rule = chairs();
    rules.save(None, "  İç ışık  ", &rule, Lang::Tr).unwrap();
    assert_eq!(rules.entries[0].name, "İç ışık");
    for bad in ["iç IŞIK", " ", "a\nb", &"ü".repeat(65)] {
        assert!(rules.save(None, bad, &rule, Lang::En).is_err());
    }
    assert!(rules.save(None, "A", &Rule::default(), Lang::Tr).is_err());
    assert!(rules.save(Some(1), "A", &rule, Lang::Tr).is_err());
    assert!(rules.delete(1).is_err());
    rules.save(None, "A", &rule, Lang::En).unwrap();
    assert!(rules.save(Some(0), "a", &rule, Lang::Tr).is_err());
    let changed = Rule {
        text: "desk".into(),
        ..rule
    };
    rules.save(Some(0), "İÇ IŞIK", &changed, Lang::En).unwrap();
    let mut reopened = load(&path, &v);
    assert_eq!(reopened.entries, rules.entries);
    assert_eq!(reopened.entries[0].rule, changed);
    reopened.delete(0).unwrap();
    assert_eq!(load(&path, &v).entries[0].name, "A");
    reopened.delete(0).unwrap();
    assert!(!path.exists());
    assert_eq!(fs::read(list_path).unwrap(), before);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_parent_id_is_reserved_and_can_be_replaced() {
    let root = sandbox("ui15-rules-parent");
    let path = root.join("rules.json");
    let mut v = scene();
    v.add("group", Node::default());
    let rule = Rule {
        parent: v.selected.clone(),
        ..chairs()
    };
    load(&path, &v).save(None, "Dal", &rule, Lang::Tr).unwrap();

    let mut v = scene();
    let mut reopened = load(&path, &v);
    assert_eq!(reopened.entries[0].rule, rule);
    v.add("group", Node::default());
    assert_ne!(v.selected, rule.parent);
    assert_eq!(reopened.entries[0].rule.matches(&v.doc), None);
    let fixed = Rule {
        parent: v.selected.clone(),
        ..rule
    };
    reopened.save(Some(0), "Dal", &fixed, Lang::Tr).unwrap();
    assert_eq!(load(&path, &v).entries[0].rule, fixed);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_and_unreadable_rules_are_never_overwritten() {
    let root = sandbox("ui15-rules-invalid");
    let path = root.join("rules.json");
    let v = scene();
    let rule = chairs();
    let mut unreadable = load(&root, &v);
    assert!(unreadable.error.is_some());
    assert!(unreadable.save(None, "A", &rule, Lang::Tr).is_err());
    let entry = json!({"name":"A","rule":rule});
    for data in [
        json!({"schema":2,"rules":[]}),
        json!({"schema":1,"rules":[],"sets":[]}),
        json!({"schema":1,"rules":[entry, {"name":"a","rule":rule}]}),
        json!({"schema":1,"rules":[{"name":" ","rule":rule}]}),
        json!({"schema":1,"rules":[{"name":"A","rule":rule,"members":[]}]}),
        json!({"schema":1,"rules":[{"name":"A","rule":Rule::default()}]}),
        json!({"schema":1,"rules":[{"name":"A","rule":Rule { parent: Some("../floor".into()), ..chairs() }}]}),
    ] {
        let bytes = serde_json::to_vec(&data).unwrap();
        fs::write(&path, &bytes).unwrap();
        let mut rules = load(&path, &v);
        assert!(rules.error.is_some() && rules.entries.is_empty());
        assert!(rules.save(None, "B", &rule, Lang::Tr).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn conflicts_preserve_both_windows_and_failed_writes_can_be_retried() {
    let root = sandbox("ui15-rules-write");
    let path = root.join("rules.json");
    let v = scene();
    let mut rules = load(&path, &v);
    let rule = chairs();
    fs::create_dir(&path).unwrap();
    assert!(rules.save(None, "A", &rule, Lang::Tr).is_err());
    assert!(rules.entries.is_empty() && rules.error.is_none());
    fs::remove_dir(&path).unwrap();
    rules.save(None, "A", &rule, Lang::Tr).unwrap();

    let mut second = load(&path, &v);
    let before = second.entries.clone();
    rules.save(Some(0), "B", &rule, Lang::Tr).unwrap();
    assert!(second.save(Some(0), "C", &rule, Lang::Tr).is_err());
    assert!(second.delete(0).is_err());
    assert_eq!(second.entries, before);
    assert_eq!(load(&path, &v).entries, rules.entries);
    fs::remove_dir_all(root).unwrap();
}
