//! UI13 · Gerçek ağaç düğmeleri, Metal görüntüsü ve kişisel kayıt birlikte sınanır.
use super::*;
use crate::editor::{
    EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, dock::Tab, gizmo::Tool, theme::Lang,
};
use egui::{Event, Id, Modifiers, PointerButton, Pos2, Rect, vec2};

fn settle(t: &mut Capture, p: &mut Preview) -> crate::editor::Result<()> {
    p.gui.drawn = None;
    for _ in 0..16 {
        t.engine.render(&t.view, &[], [0.; 4], 0.)?;
        p.paint(&t.engine, &t.view, false)?;
    }
    Ok(())
}

// Düğmeler değişken genişlikteki ağaçta çizildikleri gerçek konumdan tıklanır.
fn center(p: &Preview, id: Id) -> Pos2 {
    p.gui
        .ctx
        .data(|d| d.get_temp::<Rect>(id))
        .expect("Ağaç düğmesi görünmüyor")
        .center()
}

fn pointer(
    t: &mut Capture,
    p: &mut Preview,
    events: Vec<Event>,
    dt: f32,
) -> crate::editor::Result<()> {
    let mut input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 854.))),
        events,
        predicted_dt: dt,
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&input.viewport_id)
        .unwrap()
        .native_pixels_per_point = Some(2.);
    t.engine.render(&t.view, &[], [0.; 4], 0.)?;
    p.gui.paint(&t.engine, &t.view, 0, input, None)?;
    p.gui.panel.process_area(&mut t.engine);
    Ok(())
}

fn click(t: &mut Capture, p: &mut Preview, id: Id) -> crate::editor::Result<()> {
    let pos = center(p, id);
    pointer(t, p, vec![Event::PointerMoved(pos)], 1. / 60.)?;
    for pressed in [true, false] {
        let button = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        pointer(t, p, vec![Event::PointerMoved(pos), button], 1. / 60.)?;
    }
    pointer(t, p, vec![Event::PointerGone], 1. / 60.)
}

// Görüntüye gerçek ipucunu ekle. Yalnız egui saatini ilerlet.
fn hover(t: &mut Capture, p: &mut Preview, id: Id) -> crate::editor::Result<()> {
    let pos = center(p, id);
    // Leave the previous click before starting the hover timer.
    pointer(t, p, vec![Event::PointerMoved(pos)], 0.25)?;
    for _ in 0..18 {
        p.gui.drawn = None;
        pointer(t, p, vec![], 1. / 20.)?;
    }
    Ok(())
}

fn action(t: &mut Capture, p: &mut Preview, request: FilterAction) {
    p.gui.panel.level.as_mut().unwrap().filter_action = Some(request);
    p.gui.panel.process_area(&mut t.engine);
}

fn editor(p: &Preview) -> &Level {
    p.gui.panel.level.as_deref().unwrap()
}

fn pick(t: &Capture) -> Option<usize> {
    let engine = &t.engine;
    engine.editor_document_node(engine.editor_object_id(engine.editor_pick(0.5, 0.5)?)?)
}

// Ölçümü modelin kapladığı alanda yap. Ağaç ve sayaçtaki değişiklikler
// görünürlük deneyini geçirmemeli. Alfa kanalı ortalamaya dahil değil.
fn center_delta(a: &[u8], b: &[u8]) -> f64 {
    let mut delta = 0u64;
    for y in 360..720 {
        let row = (VIEW_Y as usize + y) * (1920 + EXTRA_WIDTH as usize);
        for x in 560..1360 {
            let i = (row + x) * 4;
            for c in i..i + 3 {
                delta += a[c].abs_diff(b[c]) as u64;
            }
        }
    }
    delta as f64 / (360. * 800. * 3.)
}

#[test]
#[ignore = "requires Metal and disposable UI13 projects"]
fn project_visibility_with_metal() -> crate::editor::Result<()> {
    let root = std::path::PathBuf::from(std::env::var("LUMA_VISIBILITY_TEST")?).canonicalize()?;
    let layout = std::path::PathBuf::from(std::env::var("LUMA_EDITOR_LAYOUT")?).canonicalize()?;
    assert!(layout.starts_with(&root) && layout != root);
    let out = root.join("proof");
    let regent = root.join("regent");
    let room = root.join("room");
    let mut t = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    t.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let mut p = Preview::new(&t.engine, 0, false, false)?;
    p.document(&mut t.engine, &regent, "main")?;
    p.gui.panel.layout.lang = Lang::Tr;
    for tab in [Tab::Content, Tab::Tree, Tab::World, Tab::Details] {
        p.gui.panel.tab(tab);
    }
    p.gui.panel.tools.tool = Tool::Select;
    let button = |id: &str, tool: &str| Id::new(("tree-filter", id, tool));
    let full = [0., 0., 1., 1.];
    let l = p.gui.panel.level.as_mut().unwrap();
    let car = l.current.doc.index("regent")?;
    let grid = l.current.doc.index("grid")?;
    let x = l.current.doc.nodes[car].transform.position[0];
    l.current.select_only(None);
    t.engine.editor_set_viewpoint(
        Viewpoint {
            eye: [x - 4.4, 1.94, -2.85],
            target: [x, 0.76, 3.95],
            fov: 25.,
        },
        true,
    )?;
    settle(&mut t, &mut p)?;
    let visible = t.read()?;
    let surface = t.engine.editor_place_point(0.5, 0.5).unwrap();
    assert_eq!(pick(&t), Some(car));
    assert_eq!(t.engine.editor_area_hits(full, false), [car as u32 + 1]);
    p.gui
        .panel
        .document_pick(&t.engine, 0.5, 0.5, Default::default());
    assert_eq!(editor(&p).selection(), Some(car));
    click(&mut t, &mut p, button("regent", "lock"))?;
    let l = editor(&p);
    assert_eq!(l.filter_counts(), (0, 1));
    assert!(l.row_flags(car).locked && !l.selectable(car));
    assert!(l.selection().is_none());
    assert!(pick(&t).is_none());
    p.gui
        .panel
        .document_pick(&t.engine, 0.5, 0.5, Default::default());
    assert!(editor(&p).selection().is_none());
    assert!(surface[1] > 0.1);
    assert_eq!(t.engine.editor_place_point(0.5, 0.5), Some(surface));
    for through in [false, true] {
        assert!(t.engine.editor_area_hits(full, through).is_empty());
    }
    settle(&mut t, &mut p)?;
    hover(&mut t, &mut p, Id::new("tree-filter-reset"))?;
    screenshot(&t, out.join("locked.png"))?;
    let locked = center_delta(&visible, &t.read()?);
    click(&mut t, &mut p, button("regent", "eye"))?;
    assert!(editor(&p).row_flags(car).hidden);
    assert_eq!(pick(&t), Some(grid));
    assert!(t.engine.editor_place_point(0.5, 0.5).unwrap()[1].abs() < 0.01);
    settle(&mut t, &mut p)?;
    screenshot(&t, out.join("hidden.png"))?;
    let hidden = center_delta(&visible, &t.read()?);
    println!("Regent LX · RGB · kilitli {locked:.3} · gizli {hidden:.3}");
    assert!(hidden > 8. && locked < hidden * 0.1);
    click(&mut t, &mut p, button("regent", "eye"))?;
    assert_eq!(editor(&p).filter_counts(), (0, 1));
    assert_eq!(t.engine.editor_place_point(0.5, 0.5), Some(surface));
    click(&mut t, &mut p, button("regent", "eye"))?;
    assert!(!editor(&p).dirty() && !editor(&p).can_undo());
    assert_eq!(Level::open(&regent, "impact")?.filter_counts(), (0, 0));
    p.document(&mut t.engine, &regent, "main")?;
    let l = p.gui.panel.level.as_mut().unwrap();
    assert!(l.row_flags(car).locked && l.row_flags(car).hidden);
    assert!(l.selection().is_none());
    // Reopening the document restores its own camera, not the earlier custom angle.
    let reopened_floor = t.engine.editor_place_point(0.5, 0.5).unwrap();
    assert!(reopened_floor[1].abs() < 0.01);
    l.suspend_filters(&mut t.engine, true);
    assert!(l.row_flags(car).locked && !l.row_flags(car).hidden);
    assert!(pick(&t).is_none());
    assert!(t.engine.editor_place_point(0.5, 0.5).unwrap()[1] > 0.1);
    assert!(!l.selectable(car));
    l.suspend_filters(&mut t.engine, false);
    assert_eq!(t.engine.editor_place_point(0.5, 0.5), Some(reopened_floor));
    assert_eq!(pick(&t), Some(grid));
    l.set_running(&mut t.engine, true)?;
    assert_eq!(pick(&t), Some(car));
    l.set_running(&mut t.engine, false)?;
    assert_eq!(pick(&t), Some(grid));
    assert!(!l.selectable(car) && l.selection().is_none());
    settle(&mut t, &mut p)?;
    click(&mut t, &mut p, Id::new("tree-filter-reset"))?;
    assert_eq!(pick(&t), Some(car));
    assert_eq!(Level::open(&regent, "main")?.filter_counts(), (0, 0));

    p.document(&mut t.engine, &room, "main")?;
    p.gui.panel.layout.lang = Lang::En;
    let l = p.gui.panel.level.as_mut().unwrap();
    let group = l.current.doc.index("seating")?;
    let east = l.current.doc.index("chair-east")?;
    let west = l.current.doc.index("chair-west")?;
    l.current.select_only(None);
    settle(&mut t, &mut p)?;
    click(&mut t, &mut p, button("chair-east", "lock"))?;
    click(&mut t, &mut p, button("seating", "eye"))?;
    let l = editor(&p);
    assert!(l.row_flags(group).hidden);
    for i in [east, west] {
        assert!(l.row_flags(i).inherited_hidden && !l.selectable(i));
    }
    settle(&mut t, &mut p)?;
    hover(&mut t, &mut p, button("chair-east", "eye"))?;
    screenshot(&t, out.join("branch.png"))?;
    click(&mut t, &mut p, button("seating", "eye"))?;
    let l = p.gui.panel.level.as_mut().unwrap();
    assert!(
        l.row_flags(east).locked && l.selectable(west),
        "{:?} {:?}",
        l.row_flags(east),
        l.row_flags(west)
    );
    l.current.select_only(Some("seating".into()));
    assert!(l.frame_branch());
    let (_, full_radius) = l.frame_selection(&t.engine).unwrap();
    l.toggle_isolation(&mut t.engine)?;
    action(&mut t, &mut p, FilterAction::UnlockAll);
    action(&mut t, &mut p, FilterAction::Hide(west));
    let l = p.gui.panel.level.as_mut().unwrap();
    assert!(l.selectable(east) && !l.selectable(west));
    assert!(l.frame_selection(&t.engine).unwrap().1 < full_radius);
    l.toggle_isolation(&mut t.engine)?;
    assert!(!l.selectable(east) && l.selectable(west));
    assert_eq!(l.filter_counts(), (0, 1));
    l.current.select_only(Some("chair-west".into()));
    let mut next = l.current.clone();
    next.doc.nodes[west].transform.position[0] += 0.12;
    l.change(&mut t.engine, next, true)?;
    for redo in [false, true, false] {
        l.step(&mut t.engine, redo)?;
        assert_eq!(l.dirty(), redo);
        assert!(!l.selectable(east) && l.selectable(west));
    }
    assert_eq!(l.selection(), Some(west));
    settle(&mut t, &mut p)?;
    screenshot(&t, out.join("restored.png"))?;
    let fresh = Level::open(&room, "main")?;
    assert!(fresh.row_flags(east).locked && fresh.selectable(west));
    action(&mut t, &mut p, FilterAction::Reset);
    assert_eq!(Level::open(&room, "main")?.filter_counts(), (0, 0));
    Ok(())
}
