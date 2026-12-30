//! UI16 · Gerçek egui olayları, D1 kaydı, bölümler arası taşıma ve Metal.
use super::{sets::Harness, *};
use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, Result, VIEW_Y, dock::Tab, theme::Lang};
use egui::{Event, Modifiers, PointerButton, Pos2};
use std::path::PathBuf;

fn open(h: &mut Harness, project: &str, scene: &str, lang: Lang) -> Result<()> {
    h.p.document(&mut h.t.engine, &h.root.join(project), scene)?;
    let p = &mut h.p.gui.panel;
    p.layout.lang = lang;
    for tab in [Tab::Content, Tab::Tree, Tab::World, Tab::Details] {
        p.tab(tab);
    }
    h.frame(vec![])?;
    h.click("prefab-tab")?;
    Ok(())
}

fn create(h: &mut Harness, key: &str) -> Result<String> {
    h.click("prefab-new")?;
    h.click("prefab-key")?;
    h.frame(vec![Event::Text(key.into())])?;
    h.click("prefab-create")?;
    assert!(
        h.level().prefabs.error.is_none(),
        "{:?}",
        h.level().prefabs.error
    );
    assert!(h.level().dirty());
    let root = h.level().prefab_root().unwrap();
    assert_eq!(root.prefab.as_ref().unwrap().source, key);
    Ok(root.id.clone())
}

fn edit(h: &mut Harness, at: &str, mutate: impl FnOnce(&mut Node)) -> Result<()> {
    let l = h.p.gui.panel.level.as_deref_mut().unwrap();
    let mut v = l.current.clone();
    let i = v.doc.index(at)?;
    mutate(&mut v.doc.nodes[i]);
    l.change(&mut h.t.engine, v, true)?;
    Ok(())
}
fn undo(h: &mut Harness, redo: bool) -> Result<()> {
    h.p.gui
        .panel
        .level
        .as_deref_mut()
        .unwrap()
        .step(&mut h.t.engine, redo)?;
    Ok(())
}

fn drag(h: &mut Harness, key: &str) -> Result<()> {
    let start = h
        .target(("prefab-tile", key))
        .expect("prefab card")
        .center();
    let end = Pos2::new(320., 515.);
    let pointer = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.frame(vec![Event::PointerMoved(start)])?;
    h.frame(vec![pointer(start, true)])?;
    h.frame(vec![Event::PointerMoved(start + egui::vec2(16., 0.))])?;
    h.frame(vec![Event::PointerMoved(end)])?;
    assert!(!h.level().dirty());
    h.frame(vec![pointer(end, false)])?;
    h.frame(vec![Event::PointerGone])?;
    assert!(h.level().dirty(), "drop failed");
    Ok(())
}

fn barriers(h: &mut Harness) -> Result<()> {
    let parts = ["run-stop", "short-stop", "offset-stop"];
    open(h, "regent", "impact", Lang::Tr)?;
    h.select(&parts);
    let original = h.level().current.doc.resolve()?;
    let id = create(h, "Stops")?;
    let linked = h.level().current.doc.clone();
    let world = linked.resolve()?;
    for part in parts {
        let at = linked.index(part)?;
        assert!(world[at].matrix().abs_diff_eq(original[at].matrix(), 1e-7));
    }
    h.level().save()?;
    h.capture("library")?;
    open(h, "regent", "main", Lang::Tr)?;
    let empty = h.level().current.doc.clone();
    drag(h, "Stops")?;
    let placed = h.level().current.doc.clone();
    undo(h, false)?;
    assert_eq!(h.level().current.doc, empty);
    undo(h, true)?;
    assert_eq!(h.level().current.doc, placed);
    let root = h.level().prefab_root().unwrap().clone();
    assert!(
        (root.transform.position[1] - 0.82).abs() < 0.01,
        "{:?}",
        root.transform
    );
    let at = root.prefab.as_ref().unwrap().members["run-stop"].clone();
    edit(h, &at, |n| {
        n.material.as_mut().unwrap().color = "#219389".into()
    })?;
    edit(h, &root.id, |n| n.transform.position[0] += 1.25)?;
    let before = h.level().current.doc.clone();
    h.level().save()?;
    open(h, "regent", "impact", Lang::Tr)?;
    h.select(&["run-stop"]);
    assert_eq!(h.level().prefab_root().unwrap().id, id);
    edit(h, "run-stop", |n| {
        let mat = n.material.as_mut().unwrap();
        mat.color = "#db6621".into();
        mat.roughness = 0.38;
    })?;
    edit(h, "short-stop", |n| n.name = "Fren bariyeri".into())?;
    h.click("prefab-publish")?;
    assert!(h.level().prefab_reviewing(), "{:?}", h.level().message);
    h.capture("preview")?;
    h.click("prefab-apply")?;
    h.level().save()?;
    open(h, "regent", "main", Lang::Tr)?;
    h.select(&[&root.id]);
    h.click("prefab-update")?;
    assert!(h.level().prefab_reviewing(), "{:?}", h.level().message);
    h.capture("conflict")?;
    h.click("prefab-cancel")?;
    assert_eq!(h.level().current.doc, before);
    assert!(!h.level().can_undo());
    h.click("prefab-update")?;
    h.click("prefab-apply")?;
    let after = h.level().current.doc.clone();
    let material = after.nodes[after.index(&at)?].material.as_ref().unwrap();
    assert_eq!(material.color, "#219389");
    assert_eq!(material.roughness, 0.38);
    assert_eq!(
        after.nodes[after.index(&root.id)?].transform,
        before.nodes[before.index(&root.id)?].transform
    );
    assert!(after.nodes.iter().any(|n| n.name == "Fren bariyeri"));
    undo(h, false)?;
    assert!(!h.level().can_undo());
    assert_eq!(h.level().current.doc, before);
    undo(h, true)?;
    assert_eq!(h.level().current.doc, after);
    h.level().save()?;
    h.click("prefab-detach")?;
    assert!(h.level().prefab_root().is_none());
    assert_eq!(after.nodes.len(), h.level().current.doc.nodes.len());
    undo(h, false)?;
    assert_eq!(h.level().current.doc, after);
    let path = h.root.join("regent/prefabs/Stops.luma.prefab.json");
    let away = h.root.join("Stops.bak");
    fs::rename(&path, &away)?;
    open(h, "regent", "main", Lang::Tr)?;
    assert_eq!(h.level().current.doc, after);
    h.select(&[&root.id]);
    h.click("prefab-update")?;
    assert!(h.level().message.is_some());
    assert!(!h.level().dirty());
    fs::rename(away, path)?;
    Ok(())
}

fn room(h: &mut Harness) -> Result<()> {
    open(h, "room", "main", Lang::En)?;
    h.select(&["seating"]);
    create(h, "Corner")?;
    h.click(("prefab-tile", "Corner"))?;
    let copy = h.level().prefab_root().unwrap().id.clone();
    assert_ne!(copy, "seating");
    edit(h, &copy, |n| n.transform.position = [0., 0., 1.85])?;
    h.select(&["seating"]);
    edit(h, "chair-east", |n| n.name = "Reading chair".into())?;
    h.click("prefab-publish")?;
    h.click("prefab-apply")?;
    h.select(&[&copy]);
    h.click("prefab-update")?;
    h.click("prefab-all")?;
    h.capture("room")?;
    h.click("prefab-apply")?;
    let doc = h.level().current.doc.clone();
    assert_eq!(
        doc.nodes
            .iter()
            .filter(|n| n.name == "Reading chair")
            .count(),
        2
    );
    h.level().save()?;
    open(h, "room", "main", Lang::En)?;
    assert_eq!(doc, h.level().current.doc);
    Ok(())
}

#[test]
#[ignore = "requires Metal and disposable UI16 projects"]
fn project_prefabs_with_metal() -> Result<()> {
    let root = PathBuf::from(std::env::var("LUMA_PREFABS_TEST")?).canonicalize()?;
    let layout = PathBuf::from(std::env::var("LUMA_EDITOR_LAYOUT")?).canonicalize()?;
    assert!(layout.starts_with(&root) && layout != root);
    let mut t = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    t.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let p = Preview::new(&t.engine, 0, false, false)?;
    let mut h = Harness { t, p, root };
    barriers(&mut h)?;
    room(&mut h)
}
