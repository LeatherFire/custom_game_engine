use super::*;
use crate::editor::level::{files, tests::sandbox};
use luma_engine::document::Body;

#[test]
fn tree_finds_closed_branches_without_changing_the_scene() {
    let mut doc = Document::parse(
        r#"{"schema":1,"nodes":[
        {"id":"road"},{"id":"lamps","parent":"road"},{"id":"canal"}]}"#,
    )
    .unwrap();
    for i in 0..4096 {
        doc.nodes.push(Node {
            id: format!("pole-{i}"),
            name: format!("Işık / {i}"),
            parent: Some("lamps".into()),
            ..Default::default()
        });
    }
    let mut closed = HashSet::from(["road".to_string(), "lamps".to_string()]);
    assert_eq!(
        tree_order(&doc, &closed, "", None, false, None),
        [(0, 0, true), (2, 0, false)]
    );
    assert_eq!(
        tree_order(&doc, &closed, "isik / 3001", None, false, None),
        [(3004, 0, false)]
    );
    let mut mask = vec![false; doc.nodes.len()];
    mask[1] = true;
    mask[3004] = true;
    assert_eq!(
        tree_order(&doc, &closed, "", None, false, Some(&mask)),
        [(1, 0, true)]
    );
    assert_eq!(
        tree_order(&doc, &closed, "isik", None, false, Some(&mask)),
        [(3004, 0, false)]
    );
    assert_eq!(closed.len(), 2);
    reveal(&doc, "pole-3888", &mut closed);
    let rows = tree_order(&doc, &closed, "", None, false, None);
    assert!(closed.is_empty());
    assert_eq!(rows.len(), 4099);
    assert_eq!(rows[3890], (3891, 2, false));
    assert_eq!(rows[4098], (2, 0, false));
}

#[test]
fn tree_filters_physical_and_visual_geometry_across_languages() {
    let mut doc = Document::parse(r#"{"schema":1,"nodes":[{"id":"props"}]}"#).unwrap();
    for (id, body) in [
        ("base", Some(Body::default())),
        (
            "crate",
            Some(Body {
                dynamic: true,
                ..Body::default()
            }),
        ),
        ("trim", None),
    ] {
        doc.nodes.push(Node {
            id: id.into(),
            mesh: Some(Mesh::Box),
            body,
            parent: Some("props".into()),
            ..Default::default()
        });
    }
    let closed = HashSet::from(["props".to_string()]);
    let rows = |q, mode| tree_order(&doc, &closed, &fold(q), mode, false, None);
    assert_eq!(rows("", None), [(0, 0, true)]);
    assert_eq!(rows("", Some(false)), [(3, 0, false)]);
    assert_eq!(rows("", Some(true)), [(1, 0, false), (2, 0, false)]);
    for q in ["Küp Sabit", "fixed box"] {
        assert_eq!(rows(q, Some(true)), [(1, 0, false)]);
    }
    for q in ["DİNAMİK kutu", "cube dynamic"] {
        assert_eq!(rows(q, None), [(2, 0, false)]);
    }
    for q in ["Kapalı", "off"] {
        assert_eq!(rows(q, None), [(3, 0, false)]);
        assert!(rows(q, Some(true)).is_empty());
    }
    assert!(tree_order(&doc, &closed, "", None, true, None).is_empty());
}

#[test]
fn tree_reopens_details_even_when_selection_is_unchanged() {
    use egui::{Event, Modifiers, PointerButton, RawInput, pos2};
    let root = sandbox("tree-click");
    files::create(&root, "main").unwrap();
    for (l, width, height) in [(Lang::En, 194., 96.), (Lang::Tr, 320., 270.)] {
        let mut level = Level::open(&root, "main").unwrap();
        let id = level.current.doc.nodes[0].id.clone();
        level.current.selected = Some(id.clone());
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        let pos = pos2(66., ROW * 2.5);
        for click in [None, Some(true), Some(false)] {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height))),
                ..Default::default()
            };
            if let Some(pressed) = click {
                input.events = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ];
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        level.tree(ui, l, true, &mut None);
                    });
            });
        }
        assert!(level.show_details);
        assert_eq!(level.current.selected, Some(id));
        assert!(level.next.is_none());
        assert!(level.diff().is_empty());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn tree_clicks_follow_visible_order_and_keep_anchor_without_editing() {
    use egui::{Event, Modifiers, PointerButton, RawInput, pos2};
    let root = sandbox("selection-range");
    files::create(&root, "main").unwrap();
    let mut level = Level::open(&root, "main").unwrap();
    let doc = Document::parse(
        r#"{"schema":1,"nodes":[
      {"id":"a"},{"id":"row-b"},{"id":"child","parent":"a"},
      {"id":"row-c"},{"id":"d"},{"id":"row-e"}]}"#,
    )
    .unwrap();
    level.current.doc = doc.clone();
    level.source.baseline = doc;
    level.current.select_only(None);
    let ctx = egui::Context::default();
    crate::editor::theme::setup(&ctx);
    let mut time = 0.;
    let mut click = |level: &mut Level, row, modifiers: Modifiers, expect: &[&str]| {
        let pos = pos2(66., ROW * (2.5 + row as f32));
        for press in [None, Some(true), Some(false)] {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320., 310.))),
                time: Some(time),
                modifiers,
                ..Default::default()
            };
            if let Some(pressed) = press {
                input.events = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers,
                    },
                ];
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        level.tree(ui, Lang::Tr, true, &mut None);
                    });
            });
            time += 0.02;
        }
        time += 0.5;
        assert_eq!(level.current.selected_ids(), expect);
        assert!(!level.dirty() && !level.can_undo());
    };
    click(&mut level, 0, Modifiers::NONE, &["a"]);
    click(&mut level, 2, Modifiers::SHIFT, &["a", "child", "row-b"]);
    click(&mut level, 1, Modifiers::SHIFT, &["a", "child"]);
    click(&mut level, 0, Modifiers::COMMAND, &["child"]);
    click(&mut level, 1, Modifiers::COMMAND, &[]);
    level.folded.insert("a".into());
    click(&mut level, 0, Modifiers::NONE, &["a"]);
    click(&mut level, 2, Modifiers::SHIFT, &["a", "row-b", "row-c"]);
    level.query = "row".into();
    click(&mut level, 2, Modifiers::NONE, &["row-e"]);
    click(
        &mut level,
        0,
        Modifiers::SHIFT,
        &["row-c", "row-e", "row-b"],
    );
    click(&mut level, 0, Modifiers::NONE, &["row-b"]);
    click(&mut level, 2, Modifiers::COMMAND, &["row-b", "row-e"]);
    click(
        &mut level,
        1,
        Modifiers::COMMAND | Modifiers::SHIFT,
        &["row-b", "row-e", "row-c"],
    );
    std::fs::remove_dir_all(root).unwrap();
}
