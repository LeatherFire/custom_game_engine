//! UI14 · Kayıtlı seçimlerin gerçek panel, disk ve D1 sahnesiyle birlikte deneyi.
use super::*;
use crate::editor::{
    EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, dock::Tab, gizmo::Tool, theme::Lang,
};
use egui::{Event, Id, Key, Modifiers, PointerButton, Pos2, Rect, vec2};
use std::{hash::Hash, path::PathBuf};

pub(super) struct Harness {
    pub(super) t: Capture,
    pub(super) p: Preview,
    pub(super) root: PathBuf,
}

const RECALL: (&str, usize) = ("sets-recall", 0);
const MORE: (&str, usize) = ("sets-more", 0);
const ADD: (&str, usize) = ("sets-add", 0);

impl Harness {
    pub(super) fn level(&mut self) -> &mut Level {
        self.p.gui.panel.level.as_deref_mut().unwrap()
    }

    pub(super) fn frame(&mut self, events: Vec<Event>) -> crate::editor::Result<()> {
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 854.))),
            events,
            predicted_dt: 1. / 30.,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(2.);
        // A previous scene's first row must never count as a current hit target.
        self.p.gui.ctx.data_mut(|d| {
            d.remove::<Rect>(Id::new(RECALL));
            d.remove::<Rect>(Id::new("sets-name"));
        });
        self.p.gui.drawn = None;
        self.t.engine.render(&self.t.view, &[], [0.; 4], 0.)?;
        self.p
            .gui
            .paint(&self.t.engine, &self.t.view, 0, input, None)?;
        self.p.gui.panel.process_area(&mut self.t.engine);
        let panel = &mut self.p.gui.panel;
        if let Some(l) = &mut panel.level {
            if l.prefab_pending() {
                l.process_prefab(&mut self.t.engine);
            } else if let Some((kind @ PlaceKind::Prefab(_), at)) = panel.tools.spawn.take() {
                l.place(&mut self.t.engine, kind, at)?;
            }
        }
        Ok(())
    }

    pub(super) fn target(&self, key: impl Hash) -> Option<Rect> {
        self.p.gui.ctx.data(|d| d.get_temp::<Rect>(Id::new(key)))
    }

    pub(super) fn click(&mut self, key: impl Hash + std::fmt::Debug) -> crate::editor::Result<()> {
        // A popup can resize after a list change. Let its layout settle first.
        for _ in 0..3 {
            self.frame(vec![])?;
        }
        let rect = self
            .target(&key)
            .unwrap_or_else(|| panic!("Düğme görünmüyor · {key:?}"));
        assert!(rect.is_positive(), "Kırpılmış düğme · {key:?}");
        let pos = rect.center();
        self.frame(vec![Event::PointerMoved(pos)])?;
        for pressed in [true, false] {
            self.frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ])?;
        }
        self.frame(vec![Event::PointerGone])?;
        self.frame(vec![])
    }

    pub(super) fn open(
        &mut self,
        project: &str,
        scene: &str,
        lang: Lang,
        saved: bool,
    ) -> crate::editor::Result<()> {
        self.p
            .document(&mut self.t.engine, &self.root.join(project), scene)?;
        self.p.gui.panel.layout.lang = lang;
        self.p.gui.panel.tools.tool = Tool::Select;
        for tab in [Tab::Content, Tab::Tree, Tab::World, Tab::Details] {
            self.p.gui.panel.tab(tab);
        }
        self.select(&[]);
        self.frame(vec![])?;
        assert!(self.target("sets-name").is_none());
        self.click("sets-open")?;
        assert!(self.target("sets-name").is_some());
        assert_eq!(self.target(RECALL).is_some(), saved, "{project} / {scene}");
        Ok(())
    }

    pub(super) fn select(&mut self, ids: &[&str]) {
        let l = self.level();
        assert!(
            ids.iter()
                .all(|id| l.current.doc.index(id).is_ok_and(|i| l.selectable(i)))
        );
        l.current
            .set_selection(ids.iter().copied().map(String::from).collect());
    }

    fn save(&mut self, name: &str) -> crate::editor::Result<()> {
        self.click("sets-name")?;
        self.frame(vec![Event::Text(name.into())])?;
        self.click("sets-save")?;
        assert!(self.target(RECALL).is_some());
        assert!(!self.level().dirty() && !self.level().can_undo());
        Ok(())
    }

    pub(super) fn capture(&mut self, name: &str) -> crate::editor::Result<()> {
        for _ in 0..16 {
            self.frame(vec![])?;
        }
        screenshot(&self.t, self.root.join("proof").join(format!("{name}.png")))
    }
}

#[test]
#[ignore = "requires Metal and disposable UI14 projects"]
fn project_sets_with_metal() -> crate::editor::Result<()> {
    let root = PathBuf::from(std::env::var("LUMA_SETS_TEST")?).canonicalize()?;
    let layout = PathBuf::from(std::env::var("LUMA_EDITOR_LAYOUT")?).canonicalize()?;
    assert!(layout.starts_with(&root) && layout != root);
    let mut t = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    t.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let p = Preview::new(&t.engine, 0, false, false)?;
    let mut h = Harness { t, p, root };

    h.open("regent", "main", Lang::Tr, false)?;
    h.select(&["camera", "regent"]);
    h.save("Sürüş kontrolü")?;
    h.capture("saved")?;
    h.select(&["sun"]);
    h.click(ADD)?;
    assert_eq!(
        h.level().current.selected_ids(),
        ["sun", "camera", "regent"]
    );
    h.click(RECALL)?;
    assert_eq!(h.level().current.selected_ids(), ["camera", "regent"]);

    h.click(MORE)?;
    h.click("sets-rename")?;
    let select_all = [true, false].map(|pressed| Event::Key {
        key: Key::A,
        physical_key: Some(Key::A),
        pressed,
        repeat: false,
        modifiers: Modifiers::COMMAND | Modifiers::MAC_CMD,
    });
    h.frame(select_all.to_vec())?;
    h.frame(vec![Event::Text("Güneş ve araç".into())])?;
    h.click("sets-rename-save")?;
    h.select(&["sun"]);
    h.click("sets-include")?;
    h.select(&["camera"]);
    h.click("sets-exclude")?;
    assert!(!h.level().dirty() && !h.level().can_undo());
    h.open("regent", "impact", Lang::Tr, false)?;
    h.open("regent", "main", Lang::Tr, true)?;
    h.click(RECALL)?;
    assert_eq!(h.level().current.selected_ids(), ["regent", "sun"]);
    h.click(MORE)?;
    h.capture("recall")?;

    // Aynı "main" adı farklı bir projeye ait. İki koltuğun üstü, masa
    // ve aksesuarların konumları tüm liste işlemlerinde korunmalı.
    h.open("room", "main", Lang::En, false)?;
    let ids = [
        "chair-east",
        "cup",
        "chair-west",
        "stone-table",
        "field-vase",
    ];
    h.select(&ids);
    h.save("Reading corner")?;
    h.select(&["cup"]);
    {
        let l = h.p.gui.panel.level.as_deref_mut().unwrap();
        l.act(&mut h.t.engine, Action::Delete)?;
        let east = l.current.doc.index("chair-east")?;
        let west = l.current.doc.index("chair-west")?;
        l.change_filter(FilterAction::Hide(east));
        l.change_filter(FilterAction::Lock(west));
        l.visibility.sync(&mut h.t.engine);
        assert_eq!(l.filter_counts(), (1, 1));
        assert!(l.current.doc.index("cup").is_err());
    }
    h.click(RECALL)?;
    assert_eq!(
        h.level().current.selected_ids(),
        ["stone-table", "field-vase"]
    );
    assert_eq!(h.level().filter_counts(), (1, 1));
    h.click(MORE)?;
    h.capture("members")?;
    {
        let l = h.p.gui.panel.level.as_deref_mut().unwrap();
        l.step(&mut h.t.engine, false)?;
        l.change_filter(FilterAction::Reset);
        l.visibility.sync(&mut h.t.engine);
        assert!(!l.dirty() && !l.can_undo());
    }
    h.open("room", "main", Lang::En, true)?;
    h.click(RECALL)?;
    assert_eq!(h.level().current.selected_ids(), ids);
    h.capture("restored")?;
    h.click(MORE)?;
    h.click("sets-delete")?;
    assert!(h.target(RECALL).is_some());
    h.click("sets-cancel")?;
    h.click(("sets-remove", 0usize, 1usize))?;
    h.click(RECALL)?;
    assert_eq!(
        h.level().current.selected_ids(),
        ["chair-east", "chair-west", "stone-table", "field-vase"]
    );
    h.select(&["cup"]);
    h.click("sets-include")?;
    h.select(&ids);
    h.click("sets-delete")?;
    h.click("sets-confirm")?;
    assert!(h.target(RECALL).is_none());
    assert_eq!(h.level().current.selected_ids(), ids);
    assert!(!h.level().dirty() && !h.level().can_undo());
    h.open("room", "main", Lang::En, false)?;
    h.open("regent", "main", Lang::Tr, true)?;
    h.click(RECALL)?;
    assert_eq!(h.level().current.selected_ids(), ["regent", "sun"]);
    Ok(())
}
