use super::*;
use crate::editor::level::tests::sandbox;
use std::fs;

fn open(root: &Path) -> Level {
    let mut level = Level::open(root, "main").unwrap();
    level.sets = Sets::load(LocalFile::at(Some(root.join("sets.json"))), &level.current);
    level
}

fn fixture(label: &str, run: impl FnOnce(&Path, Level)) {
    let root = sandbox(label);
    files::create(&root, "main").unwrap();
    run(&root, open(&root));
    fs::remove_dir_all(root).unwrap();
}

fn change(level: &mut Level, command: Command, ids: &[&str]) -> Result<(), String> {
    let ids = ids.iter().map(|s| s.to_string()).collect();
    level.sets.change(command, ids, Lang::Tr)
}

#[test]
fn unreadable_and_malformed_sets_cannot_be_overwritten() {
    fixture("sets-malformed", |root, mut level| {
        level.sets = Sets::load(LocalFile::at(Some(root.to_owned())), &level.current);
        assert!(level.sets.error.is_some());
        assert!(change(&mut level, Command::Create("Yeni".into()), &["floor"]).is_err());

        let path = root.join("sets.json");
        for data in [
            "{",
            r#"{"schema":2,"sets":[]}"#,
            r#"{"schema":1,"sets":[{"name":" ","members":["sun"]}]}"#,
            r#"{"schema":1,"sets":[{"name":"A","members":["sun"]},{"name":"a","members":["floor"]}]}"#,
            r#"{"schema":1,"sets":[{"name":"A","members":[]}]}"#,
            r#"{"schema":1,"sets":[{"name":"A","members":["../sun"]}]}"#,
            r#"{"schema":1,"sets":[{"name":"A","members":["sun","sun"]}]}"#,
        ] {
            fs::write(&path, data).unwrap();
            let mut reopened = open(root);
            assert!(reopened.sets.error.is_some() && reopened.sets.entries.is_empty());
            assert!(change(&mut reopened, Command::Create("Yeni".into()), &["floor"]).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), data);
        }
    });
}

#[test]
fn a_stale_window_keeps_its_list_when_a_write_conflicts() {
    fixture("sets-conflict", |root, mut first| {
        change(&mut first, Command::Create("A".into()), &["sun"]).unwrap();
        let mut second = open(root);
        let before = second.sets.entries.clone();
        change(&mut first, Command::Rename(0, "B".into()), &[]).unwrap();
        assert!(change(&mut second, Command::Delete(0), &[]).is_err());
        assert_eq!(second.sets.entries, before);
        assert_eq!(open(root).sets.entries, first.sets.entries);
    });
}

#[test]
fn unsaved_placements_persist_only_after_the_scene_is_saved() {
    fixture("sets-draft", |root, mut level| {
        level.current.add("group", Node::default());
        let id = level.current.selected.clone().unwrap();
        change(&mut level, Command::Create("Yeni".into()), &[&id]).unwrap();
        assert!(level.sets.pending && !root.join("sets.json").exists());
        change(&mut level, Command::Create("Karışık".into()), &["sun", &id]).unwrap();
        let saved = open(root);
        assert_eq!(saved.sets.entries.len(), 1);
        assert_eq!(saved.sets.entries[0].members, ["sun"]);

        level.save().unwrap();
        assert!(!level.sets.pending);
        assert_eq!(open(root).sets.entries, level.sets.entries);

        level.current.select_only(None);
        level.current.doc.nodes.retain(|n| n.id != id);
        level.save().unwrap();
        let mut reopened = open(root);
        reopened.current.add("group", Node::default());
        let placed = reopened.current.selected.clone();
        assert_ne!(placed.as_ref(), Some(&id));
        assert_eq!(reopened.recall_set(0, false).unwrap().missing, 1);
        assert_eq!(reopened.current.selected, placed);
    });
}

#[test]
fn set_names_and_members_are_checked_before_committing() {
    fixture("sets-edit", |root, mut level| {
        for name in [" ".to_owned(), "a\nb".into(), "ş".repeat(65)] {
            assert!(change(&mut level, Command::Create(name), &["floor"]).is_err());
        }
        assert!(change(&mut level, Command::Create("Boş".into()), &[]).is_err());
        change(&mut level, Command::Create("  Sahne  ".into()), &["sun"]).unwrap();
        assert_eq!(level.sets.entries[0].name, "Sahne");
        assert!(change(&mut level, Command::Create("SAHNE".into()), &["floor"]).is_err());
        change(&mut level, Command::Include(0), &["camera", "sun", "floor"]).unwrap();
        assert_eq!(level.sets.entries[0].members, ["sun", "camera", "floor"]);
        change(&mut level, Command::Exclude(0), &["camera"]).unwrap();
        change(&mut level, Command::Remove(0, 0), &[]).unwrap();
        assert!(change(&mut level, Command::Remove(0, 0), &[]).is_err());
        assert_eq!(open(root).sets.entries[0].members, ["floor"]);
        change(&mut level, Command::Delete(0), &[]).unwrap();
        assert!(!root.join("sets.json").exists());
        assert!(!level.dirty() && !level.can_undo());
    });
}

#[test]
fn recall_keeps_primary_and_adds_only_new_ids_in_saved_order() {
    fixture("sets-order", |root, mut level| {
        change(
            &mut level,
            Command::Create("Plan".into()),
            &["sun", "floor"],
        )
        .unwrap();
        let mut level = open(root);
        level.query = "camera".into();
        level.tree_filter = Some(true);
        level
            .current
            .set_selection(vec!["sun".into(), "camera".into()]);
        level.range_anchor = Some("camera".into());
        assert_eq!(level.recall_set(0, true).unwrap().available, 2);
        assert_eq!(level.current.selected_ids(), ["sun", "camera", "floor"]);
        assert!(
            level.range_anchor.is_none() && level.query.is_empty() && level.tree_filter.is_none()
        );
        level.recall_set(0, true).unwrap();
        assert_eq!(level.current.selected_ids(), ["sun", "camera", "floor"]);
        level.recall_set(0, false).unwrap();
        assert_eq!(level.current.selected_ids(), ["sun", "floor"]);
        assert_eq!(level.current.selected.as_deref(), Some("floor"));
        assert!(!level.dirty() && !level.can_undo());
    });
}

#[test]
fn unavailable_set_reports_each_reason_and_preserves_selection() {
    fixture("sets-status", |_, mut level| {
        level.current.add("group", Node::default());
        let removed = level.current.selected.clone().unwrap();
        change(
            &mut level,
            Command::Create("Plan".into()),
            &["floor", "sun", "camera", &removed],
        )
        .unwrap();
        level.current.doc.nodes.pop();
        level.current.add("group", Node::default());
        let selected = level.current.selected.clone();
        let floor = level.current.doc.index("floor").unwrap();
        let sun = level.current.doc.index("sun").unwrap();
        let camera = level.current.doc.index("camera").unwrap();
        level.change_filter(FilterAction::Hide(floor));
        level.change_filter(FilterAction::Lock(sun));
        let mut scope = isolation::Isolation::default();
        scope.visible = vec![true; level.current.doc.nodes.len()];
        scope.visible[camera] = false;
        level.isolation = Some(scope);
        level.rebuild_filters();
        let report = level.recall_set(0, false).unwrap();
        assert_eq!(
            report,
            Status {
                available: 0,
                hidden: 1,
                locked: 1,
                outside: 1,
                missing: 1
            }
        );
        assert_eq!(level.current.selected, selected);
        level.change_filter(FilterAction::Hide(floor));
        assert_eq!(level.recall_set(0, false).unwrap().available, 1);
        assert_eq!(level.current.selected_ids(), ["floor"]);
        assert!(level.isolated() && level.row_flags(sun).locked);
        assert_eq!(level.sets.entries[0].members.len(), 4);
    });
}

#[test]
fn pending_write_can_be_retried_separately_from_the_document() {
    fixture("sets-retry", |root, mut level| {
        level.current.add("group", Node::default());
        let id = level.current.selected.clone().unwrap();
        change(&mut level, Command::Create("İç ışık".into()), &[&id]).unwrap();
        assert!(change(&mut level, Command::Create("iç IŞIK".into()), &["sun"]).is_err());
        let file = root.join("sets.json");
        fs::write(&file, b"external").unwrap();
        level.reviewing = true;
        assert!(level.save().unwrap_err().contains("Scene saved"));
        assert!(!level.dirty() && !level.reviewing);
        assert!(level.sets.pending && level.sets.write_error.is_some());
        assert_eq!(fs::read(&file).unwrap(), b"external");
        fs::remove_file(file).unwrap();
        change(&mut level, Command::Retry, &[]).unwrap();
        assert!(!level.sets.pending && level.sets.write_error.is_none());
        assert_eq!(open(root).sets.entries, level.sets.entries);
    });
}

#[test]
fn live_rules_respect_isolation_and_do_not_replace_saved_lists_or_the_current_selection() {
    use rule::{Kind, Rule};
    fixture("rule-isolation", |root, mut level| {
        change(
            &mut level,
            Command::Create("Kadraj".into()),
            &["camera", "sun"],
        )
        .unwrap();
        let bytes = fs::read(root.join("sets.json")).unwrap();
        let original = level.current.doc.clone();
        let mut scope = isolation::Isolation::default();
        scope.visible = vec![true; level.current.doc.nodes.len()];
        scope.visible[level.current.doc.index("camera").unwrap()] = false;
        level.isolation = Some(scope);
        level.rebuild_filters();
        level.current.select_only(Some("floor".into()));
        let camera = Rule {
            kind: Kind::Camera,
            ..Default::default()
        };
        let report = level.apply_rule(&camera, false).unwrap();
        assert_eq!((report.status.outside, report.status.available), (1, 0));
        assert_eq!(level.current.selected_ids(), ["floor"]);
        let missing = Rule {
            parent: Some("missing-group".into()),
            ..Default::default()
        };
        assert!(level.apply_rule(&missing, false).unwrap().missing_parent);
        assert_eq!(level.current.selected_ids(), ["floor"]);
        let sun = Rule {
            kind: Kind::Light,
            ..Default::default()
        };
        assert_eq!(level.rule_preview(&sun).status.available, 1);
        assert_eq!(level.current.selected_ids(), ["floor"]);
        for _ in 0..2 {
            level.apply_rule(&sun, true).unwrap();
        }
        assert_eq!(level.current.selected_ids(), ["floor", "sun"]);
        assert!(level.isolated() && !level.can_undo() && !level.dirty());
        assert_eq!(level.current.doc, original);
        assert_eq!(fs::read(root.join("sets.json")).unwrap(), bytes);
        assert_eq!(level.sets.entries[0].members, ["camera", "sun"]);
    });
}
