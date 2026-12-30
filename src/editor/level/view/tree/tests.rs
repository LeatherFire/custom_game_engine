use super::*;
use crate::editor::level::{files, tests::sandbox};
use egui::{Event, Modifiers, PointerButton, RawInput, pos2};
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

struct TreePanel {
    ctx: egui::Context,
    size: egui::Vec2,
    lang: Lang,
    time: f64,
}

impl TreePanel {
    fn new(lang: Lang, width: f32, height: f32) -> Self {
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        Self {
            ctx,
            size: vec2(width, height),
            lang,
            time: 0.,
        }
    }

    fn frame(&mut self, level: &mut Level, events: Vec<Event>, modifiers: Modifiers) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events,
            time: Some(self.time),
            modifiers,
            ..Default::default()
        };
        let _ = self.ctx.run(input, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    level.tree(ui, self.lang, true, &mut None);
                });
        });
        self.time += 0.02;
    }

    fn gesture(
        &mut self,
        level: &mut Level,
        start: Pos2,
        end: Pos2,
        button: PointerButton,
        modifiers: Modifiers,
    ) {
        let at = |pos, pressed| {
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers,
                },
            ]
        };
        self.frame(level, vec![], modifiers);
        self.frame(level, at(start, true), modifiers);
        if start != end {
            self.frame(level, vec![Event::PointerMoved(end)], modifiers);
        }
        self.frame(level, at(end, false), modifiers);
        self.time += 0.5;
    }

    fn click(&mut self, level: &mut Level, pos: Pos2, modifiers: Modifiers) {
        self.gesture(level, pos, pos, PointerButton::Primary, modifiers);
    }

    fn target(&self, id: impl std::hash::Hash) -> Pos2 {
        let r = self
            .ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::new(id)))
            .unwrap();
        assert!(
            Rect::from_min_size(Pos2::ZERO, self.size).contains_rect(r),
            "{r:?}"
        );
        r.center()
    }
}

#[test]
fn tree_reopens_details_even_when_selection_is_unchanged() {
    let root = sandbox("tree-click");
    files::create(&root, "main").unwrap();
    for (l, width, height) in [(Lang::En, 194., 96.), (Lang::Tr, 320., 270.)] {
        let mut level = Level::open(&root, "main").unwrap();
        let id = level.current.doc.nodes[0].id.clone();
        level.current.selected = Some(id.clone());
        TreePanel::new(l, width, height).click(&mut level, pos2(66., ROW * 2.5), Modifiers::NONE);
        assert!(level.show_details);
        assert_eq!(level.current.selected, Some(id));
        assert!(level.next.is_none());
        assert!(level.diff().is_empty());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn tree_clicks_follow_visible_order_and_keep_anchor_without_editing() {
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
    let mut panel = TreePanel::new(Lang::Tr, 320., 310.);
    let mut click = |level: &mut Level, row, modifiers: Modifiers, expect: &[&str]| {
        panel.click(level, pos2(66., ROW * (2.5 + row as f32)), modifiers);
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

#[test]
fn tree_controls_exclude_filtered_rows_from_clicks_ranges_drag_and_visible_selection() {
    let root = sandbox("tree-filters");
    files::create(&root, "main").unwrap();
    for (lang, width) in [(Lang::Tr, 194.), (Lang::En, 358.)] {
        let mut level = Level::open(&root, "main").unwrap();
        let doc = Document::parse(
            r#"{"schema":1,"nodes":[
            {"id":"start"},{"id":"parent"},{"id":"child","parent":"parent"},
            {"id":"locked"},{"id":"end"}]}"#,
        )
        .unwrap();
        level.current.doc = doc.clone();
        level.source.baseline = doc;
        level.current.select_only(None);
        let mut panel = TreePanel::new(lang, width, 410.);
        panel.frame(&mut level, vec![], Modifiers::NONE);
        let center = |row: usize| pos2(66., ROW * (2.5 + row as f32));
        for (id, key, action) in [
            ("parent", "eye", FilterAction::Hide(1)),
            ("locked", "lock", FilterAction::Lock(3)),
        ] {
            let pos = panel.target(("tree-filter", id, key));
            panel.click(&mut level, pos, Modifiers::NONE);
            assert_eq!(level.filter_action.take(), Some(action));
            level.change_filter(action);
        }
        assert!(level.row_flags(2).inherited_hidden);
        assert_eq!(level.filter_counts(), (2, 1));
        let child = panel.target(("tree-filter", "child", "eye"));
        panel.click(&mut level, child, Modifiers::NONE);
        assert!(level.filter_action.is_none() && level.current.selected.is_none());

        panel.click(&mut level, center(0), Modifiers::NONE);
        for i in 1..=3 {
            panel.click(&mut level, center(i), Modifiers::NONE);
            panel.gesture(
                &mut level,
                center(i),
                center(i),
                PointerButton::Secondary,
                Modifiers::NONE,
            );
            panel.gesture(
                &mut level,
                center(i),
                center(4),
                PointerButton::Primary,
                Modifiers::NONE,
            );
            assert_eq!(level.current.selected_ids(), ["start"]);
            assert!(level.next.is_none());
        }
        panel.click(&mut level, center(4), Modifiers::SHIFT);
        assert_eq!(level.current.selected_ids(), ["start", "end"]);

        level.current.select_only(None);
        let header = Rect::from_min_size(pos2(0., ROW), vec2(width, ROW));
        let menu = pos2(
            Columns::new(header, true).status.left() - 11.,
            header.center().y,
        );
        panel.click(&mut level, menu, Modifiers::NONE);
        panel.frame(&mut level, vec![], Modifiers::NONE);
        let visible = panel.target("tree-select-visible");
        panel.click(&mut level, visible, Modifiers::NONE);
        assert_eq!(level.current.selected_ids(), ["start", "end"]);

        let reset = panel.target("tree-filter-reset");
        panel.click(&mut level, reset, Modifiers::NONE);
        assert_eq!(level.filter_action.take(), Some(FilterAction::Reset));
        level.change_filter(FilterAction::Reset);
        assert_eq!(level.filter_counts(), (0, 0));
        panel.click(&mut level, center(2), Modifiers::NONE);
        assert_eq!(level.current.selected_ids(), ["child"]);
        assert!(!level.dirty() && !level.can_undo());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn saved_selection_button_opens_in_both_tree_widths_without_editing() {
    let root = sandbox("sets-button");
    files::create(&root, "main").unwrap();
    for (lang, width, height) in [(Lang::En, 194., 96.), (Lang::Tr, 320., 410.)] {
        let mut level = Level::open(&root, "main").unwrap();
        let mut panel = TreePanel::new(lang, width, height);
        panel.frame(&mut level, vec![], Modifiers::NONE);
        let pos = panel.target("sets-open");
        panel.click(&mut level, pos, Modifiers::NONE);
        panel.frame(&mut level, vec![], Modifiers::NONE);
        assert!(egui::Popup::is_any_open(&panel.ctx));
        panel.frame(
            &mut level,
            vec![Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            Modifiers::NONE,
        );
        assert!(!egui::Popup::is_any_open(&panel.ctx));
        assert!(level.next.is_none() && !level.dirty());
    }
    std::fs::remove_dir_all(root).unwrap();
}
