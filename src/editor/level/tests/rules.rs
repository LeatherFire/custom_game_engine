//! UI15 · Metal üzerinde kural düzenleme, güncel belge ve kişisel kayıt.
use super::{sets::Harness, *};
use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, Result, VIEW_Y, theme::Lang};
use egui::{Event, Id, Rect};
use std::path::PathBuf;

const RECALL: (&str, usize) = ("rule-recall", 0);
const EDIT: (&str, usize) = ("rule-edit", 0);

// Aynı egui bağlamındaki önceki bir belgenin düğmesini kabul etme.
fn check_list(h: &mut Harness, saved: bool) -> Result<()> {
    h.p.gui.ctx.data_mut(|d| {
        d.remove::<Rect>(Id::new(RECALL));
        d.remove::<Rect>(Id::new("rules-new"));
    });
    h.frame(vec![])?;
    assert!(h.target("rules-new").is_some());
    assert_eq!(h.target(RECALL).is_some(), saved);
    Ok(())
}

fn open(h: &mut Harness, project: &str, scene: &str, lang: Lang, saved: bool) -> Result<()> {
    h.open(project, scene, lang, false)?;
    h.click("rules-tab")?;
    check_list(h, saved)
}

fn create(h: &mut Harness, name: &str) -> Result<()> {
    h.click("rules-new")?;
    h.click("rule-name")?;
    h.frame(vec![Event::Text(name.into())])
}

fn barriers(h: &mut Harness) -> Result<()> {
    const STOPS: [&str; 3] = ["run-stop", "short-stop", "offset-stop"];
    open(h, "regent", "impact", Lang::Tr, false)?;
    h.select(&["regent"]);
    create(h, "Sabit bariyerler")?;
    h.click("rule-kind")?;
    h.click(("rule-kind", "Box"))?;
    h.click("rule-collision")?;
    h.click(("rule-collision", "Fixed"))?;
    h.capture("barriers")?;
    assert_eq!(h.level().current.selected_ids(), ["regent"]);
    h.click("rule-select")?;
    assert_eq!(h.level().current.selected_ids(), STOPS);
    h.click("rule-save")?;
    check_list(h, true)?;
    assert!(!h.level().dirty() && !h.level().can_undo());

    open(h, "regent", "main", Lang::Tr, false)?;
    open(h, "regent", "impact", Lang::Tr, true)?;
    h.click(RECALL)?;
    assert_eq!(h.level().current.selected_ids(), STOPS);

    // Kopyanın kimliği farklı. Kural, kaydetmeden önce bile onu bulmalı.
    h.select(&["offset-stop"]);
    let copy = {
        let level = h.p.gui.panel.level.as_deref_mut().unwrap();
        level.act(&mut h.t.engine, Action::Duplicate)?;
        assert!(level.dirty() && level.can_undo());
        level.current.selected.clone().unwrap()
    };
    h.click(RECALL)?;
    let mut expected = STOPS.to_vec();
    expected.push(&copy);
    assert_eq!(h.level().current.selected_ids(), expected);
    h.click(EDIT)?;
    h.t.engine.editor_set_viewpoint(
        Viewpoint {
            eye: [16.5, 2.8, -61.],
            target: [12.4, 0.81, -67.],
            fov: 31.,
        },
        true,
    )?;
    h.capture("updated")?;
    h.click("rule-back")?;
    h.p.gui
        .panel
        .level
        .as_deref_mut()
        .unwrap()
        .step(&mut h.t.engine, false)?;
    h.click(RECALL)?;
    assert_eq!(h.level().current.selected_ids(), STOPS);
    assert!(!h.level().dirty() && !h.level().can_undo());
    Ok(())
}

fn branch(h: &mut Harness) -> Result<()> {
    const CHAIRS: [&str; 2] = ["chair-east", "chair-west"];
    open(h, "room", "main", Lang::En, false)?;
    h.select(&["cup"]);
    create(h, "Reading corner")?;
    h.click("rule-parent")?;
    h.click(("rule-parent", "seating"))?;
    // Opening the scene toolbar or another panel must not discard a draft.
    egui::Popup::close_all(&h.p.gui.ctx);
    h.frame(vec![])?;
    h.p.gui
        .ctx
        .data_mut(|d| d.remove::<Rect>(Id::new("rule-name")));
    h.frame(vec![])?;
    assert!(h.target("rule-name").is_none());
    h.click("sets-open")?;
    assert!(h.target("rule-name").is_some());
    h.capture("branch")?;
    assert_eq!(h.level().current.selected_ids(), ["cup"]);
    h.click("rule-select")?;
    assert_eq!(h.level().current.selected_ids(), CHAIRS);
    h.click("rule-save")?;
    check_list(h, true)?;

    h.click(EDIT)?;
    h.select(&["cup"]);
    {
        let level = h.p.gui.panel.level.as_deref_mut().unwrap();
        let east = level.current.doc.index("chair-east")?;
        level.change_filter(FilterAction::Lock(east));
        level.visibility.sync(&mut h.t.engine);
    }
    h.click("rule-add")?;
    assert_eq!(h.level().current.selected_ids(), ["cup", "chair-west"]);
    // Biri gizli, diğeri kilitliyken bardak seçili kalmalı.
    {
        let level = h.p.gui.panel.level.as_deref_mut().unwrap();
        let west = level.current.doc.index("chair-west")?;
        level.change_filter(FilterAction::Hide(west));
        level.visibility.sync(&mut h.t.engine);
    }
    h.capture("blocked")?;
    h.click("rule-select")?;
    assert_eq!(h.level().current.selected_ids(), ["cup"]);
    assert_eq!(h.level().filter_counts(), (1, 1));
    {
        let level = h.p.gui.panel.level.as_deref_mut().unwrap();
        level.change_filter(FilterAction::Reset);
        level.visibility.sync(&mut h.t.engine);
    }
    // Kayıtlı koşulu daralt. Önizleme seçimi değiştirmemeli.
    h.click("rule-text")?;
    h.frame(vec![Event::Text("east".into())])?;
    h.click("rule-save")?;
    check_list(h, true)?;
    assert_eq!(h.level().current.selected_ids(), ["cup"]);
    open(h, "room", "main", Lang::En, true)?;
    h.click(RECALL)?;
    assert_eq!(h.level().current.selected_ids(), ["chair-east"]);
    h.click(EDIT)?;
    h.click("rule-delete")?;
    h.click("rule-confirm")?;
    check_list(h, false)?;
    assert!(!h.level().dirty() && !h.level().can_undo());
    open(h, "room", "main", Lang::En, false)?;
    open(h, "regent", "impact", Lang::Tr, true)?;
    h.click(RECALL)?;
    assert_eq!(
        h.level().current.selected_ids(),
        ["run-stop", "short-stop", "offset-stop"]
    );
    Ok(())
}

#[test]
#[ignore = "requires Metal and disposable UI15 projects"]
fn project_rules_with_metal() -> Result<()> {
    let root = PathBuf::from(std::env::var("LUMA_RULES_TEST")?).canonicalize()?;
    let layout = PathBuf::from(std::env::var("LUMA_EDITOR_LAYOUT")?).canonicalize()?;
    assert!(layout.starts_with(&root) && layout != root);
    let mut t = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    t.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let p = Preview::new(&t.engine, 0, false, false)?;
    let mut h = Harness { t, p, root };
    barriers(&mut h)?;
    branch(&mut h)
}
