//! UI12 · Exercise real meshes, visibility and egui pointer events on the same Metal target.
use super::*;
use crate::editor::{
    EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, dock::Tab, gizmo::Tool, theme::Lang,
};
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, vec2};

fn settle(t: &mut Capture, p: &mut Preview) -> crate::editor::Result<()> {
    p.gui.drawn = None;
    for _ in 0..16 {
        t.engine.render(&t.view, &[], [0.; 4], 0.)?;
        p.paint(&t.engine, &t.view, false)?;
    }
    Ok(())
}

fn pointer(
    t: &mut Capture,
    p: &mut Preview,
    at: [f32; 2],
    button: Option<bool>,
) -> crate::editor::Result<()> {
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280., 854.));
    let view = p.gui.panel.layout.geometry(screen).view;
    let pos = view.min + view.size() * vec2(at[0], at[1]);
    let mut input = egui::RawInput {
        screen_rect: Some(screen),
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&input.viewport_id)
        .unwrap()
        .native_pixels_per_point = Some(2.);
    input.events.push(Event::PointerMoved(pos));
    if let Some(pressed) = button {
        input.events.push(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    t.engine.render(&t.view, &[], [0.; 4], 0.)?;
    p.gui.paint(&t.engine, &t.view, 0, input, None)?;
    Ok(())
}

fn choose(
    t: &mut Capture,
    p: &mut Preview,
    rect: [f32; 4],
    mods: Modifiers,
    through: bool,
) -> Vec<String> {
    let panel = &mut p.gui.panel;
    let area = &mut panel.level.as_mut().unwrap().area;
    area.through = through;
    area.request = Some((rect, mods));
    panel.process_area(&mut t.engine);
    panel.level.as_ref().unwrap().current.selection_snapshot()
}

fn isolate(t: &mut Capture, p: &mut Preview) {
    let panel = &mut p.gui.panel;
    panel.level.as_mut().unwrap().area.toggle_isolation = true;
    panel.process_area(&mut t.engine);
}

#[test]
#[ignore = "requires Metal and disposable UI12 projects"]
fn project_area_with_metal() -> crate::editor::Result<()> {
    let root = std::path::PathBuf::from(std::env::var("LUMA_AREA_TEST")?).canonicalize()?;
    let out = root.join("proof");
    let mut t = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    t.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let mut p = Preview::new(&t.engine, 0, false, false)?;
    p.document(&mut t.engine, &root.join("regent"), "main")?;
    let panel = &mut p.gui.panel;
    panel.layout.lang = Lang::Tr;
    for tab in [Tab::Content, Tab::Tree, Tab::World, Tab::Details] {
        panel.tab(tab);
    }
    panel.tools.tool = Tool::Move;
    let l = panel.level.as_mut().unwrap();
    let mut v = l.current.clone();
    let x = v.doc.nodes[v.doc.index("regent")?].transform.position[0];
    // Align the smaller cube behind the amber barrier from this camera.
    for (name, dx, y, z, w, h, color) in [
        ("Ön bariyer", 2.08, 0.7, -0.85, 1.3, 1.4, "#e39222"),
        ("Arkada kalan kutu", 2.43, 0.4, 0.15, 0.8, 0.8, "#309fae"),
        ("Sağ bariyer", -2.08, 0.7, -0.85, 1.3, 1.4, "#284260"),
    ] {
        let mut n = Node {
            name: name.into(),
            material: Some(luma_engine::document::Material {
                color: color.into(),
                roughness: 0.55,
                metallic: 0.12,
            }),
            transform: Local {
                position: [x + dx, y, z],
                scale: [w, h, 0.53],
                ..Default::default()
            },
            ..Default::default()
        };
        set_new_geometry(&mut n, Mesh::Box);
        v.add("barrier", n);
    }
    v.select_only(None);
    l.change(&mut t.engine, v, true)?;
    t.engine.editor_set_viewpoint(
        Viewpoint {
            eye: [x, 1.65, -6.8],
            target: [x, 0.61, 1.6],
            fov: 36.,
        },
        true,
    )?;
    settle(&mut t, &mut p)?;
    let left = [0.05, 0.29, 0.35, 0.83];
    let right = [0.65, 0.29, 0.95, 0.83];
    let all = [0., 0., 1., 1.];
    p.gui.panel.level.as_mut().unwrap().area.armed = true;
    pointer(&mut t, &mut p, [left[0], left[1]], Some(true))?;
    pointer(&mut t, &mut p, [left[2], left[3]], None)?;
    assert!(p.gui.panel.level.as_ref().unwrap().area.dragging());
    screenshot(&t, out.join("frame.png"))?;
    pointer(&mut t, &mut p, [left[2], left[3]], Some(false))?;
    p.gui.panel.process_area(&mut t.engine);
    assert_eq!(
        p.gui.panel.level.as_ref().unwrap().current.selected_ids(),
        ["barrier-1"]
    );
    assert_eq!(
        choose(&mut t, &mut p, right, Modifiers::SHIFT, false),
        ["barrier-1", "barrier-3"]
    );
    assert_eq!(
        choose(&mut t, &mut p, right, Modifiers::COMMAND, false),
        ["barrier-1"]
    );
    assert_eq!(
        choose(&mut t, &mut p, left, Modifiers::SHIFT, true),
        ["barrier-1", "barrier-2"]
    );
    settle(&mut t, &mut p)?;
    screenshot(&t, out.join("through.png"))?;
    assert_eq!(
        choose(&mut t, &mut p, all, Modifiers::NONE, false),
        ["regent", "barrier-1", "barrier-3"]
    );
    let middle = [0.36, 0.25, 0.64, 0.8];
    assert_eq!(
        choose(&mut t, &mut p, middle, Modifiers::NONE, false),
        ["regent"]
    );
    isolate(&mut t, &mut p);
    assert_eq!(
        choose(&mut t, &mut p, all, Modifiers::NONE, true),
        ["regent"]
    );
    assert!(t.engine.editor_pick(0.2, 0.5).is_none());
    let l = p.gui.panel.level.as_mut().unwrap();
    assert_eq!(l.undo.len(), 1);
    assert!(l.isolated());
    let camera = t.engine.editor_viewpoint();
    l.set_running(&mut t.engine, true)?;
    t.engine.editor_set_viewpoint(camera, true)?;
    assert!(!l.isolated());
    assert_eq!(t.engine.editor_area_hits(all, true).len(), 4);
    l.set_running(&mut t.engine, false)?;
    assert!(l.isolated());
    assert_eq!(t.engine.editor_area_hits(all, true), [1]);
    l.studio_requested = true;
    l.set_running(&mut t.engine, true)?;
    assert!(!l.isolated() && l.in_studio());
    l.set_running(&mut t.engine, false)?;
    assert!(l.isolated() && !l.in_studio());
    assert_eq!(t.engine.editor_area_hits(all, true), [1]);
    t.engine.editor_set_viewpoint(
        Viewpoint {
            eye: [x - 4.4, 1.94, -2.85],
            target: [x, 0.76, 3.95],
            fov: 25.,
        },
        true,
    )?;
    p.gui.panel.tools.tool = Tool::Select;
    settle(&mut t, &mut p)?;
    screenshot(&t, out.join("isolate.png"))?;
    isolate(&mut t, &mut p);
    let l = p.gui.panel.level.as_mut().unwrap();
    assert!(!l.isolated());
    l.step(&mut t.engine, false)?;
    assert!(!l.dirty());
    // A light is picked by its marker, even if geometry lies behind it.
    // Changing the filter immediately invalidates the previous hit target.
    let mut v = l.current.clone();
    let pos = [x + 1.8, 1.65, 0.];
    v.add(
        "lamp",
        Node {
            light: Some(Light::default()),
            transform: Local {
                position: pos,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    l.change(&mut t.engine, v, true)?;
    t.engine.editor_set_viewpoint(camera, true)?;
    settle(&mut t, &mut p)?;
    let center = p
        .gui
        .panel
        .tools
        .project(Rect::from_min_size(Pos2::ZERO, vec2(1., 1.)), pos)
        .unwrap();
    let marker = [
        center.x - 0.025,
        center.y - 0.025,
        center.x + 0.025,
        center.y + 0.025,
    ];
    assert_eq!(
        choose(&mut t, &mut p, marker, Modifiers::NONE, false),
        ["lamp-1"]
    );
    p.gui
        .panel
        .level
        .as_mut()
        .unwrap()
        .current
        .select_only(Some("regent".into()));
    isolate(&mut t, &mut p);
    p.gui
        .panel
        .document_pick(&t.engine, center.x, center.y, Default::default());
    assert_eq!(p.gui.panel.level.as_ref().unwrap().selection_count(), 0);
    assert!(choose(&mut t, &mut p, marker, Modifiers::NONE, true).is_empty());
    isolate(&mut t, &mut p);
    p.gui
        .panel
        .level
        .as_mut()
        .unwrap()
        .step(&mut t.engine, false)?;
    p.document(&mut t.engine, &root.join("room"), "main")?;
    p.gui.panel.layout.lang = Lang::En;
    let l = p.gui.panel.level.as_mut().unwrap();
    l.current.select_only(Some("seating".into()));
    l.toggle_isolation(&mut t.engine)?;
    let mask = l.visible_mask().unwrap();
    assert_eq!(mask.iter().filter(|v| **v).count(), 3);
    for id in ["seating", "chair-east", "chair-west"] {
        assert!(mask[l.current.doc.index(id)?]);
    }
    let mut copies = l.current.clone();
    copies.duplicate_selected()?;
    l.change(&mut t.engine, copies, true)?;
    assert_eq!(l.visible_mask().unwrap().iter().filter(|v| **v).count(), 6);
    l.step(&mut t.engine, false)?;
    assert!(l.isolated() && !l.dirty());
    l.step(&mut t.engine, true)?;
    assert!(l.isolated() && l.dirty());
    l.step(&mut t.engine, false)?;
    l.current
        .set_selection(vec!["chair-west".into(), "chair-east".into()]);
    settle(&mut t, &mut p)?;
    screenshot(&t, out.join("group.png"))?;
    let l = p.gui.panel.level.as_mut().unwrap();
    l.save()?;
    let fresh = Level::open(&root.join("room"), "main")?;
    assert!(!fresh.isolated() && fresh.current.doc == l.current.doc);
    Ok(())
}
