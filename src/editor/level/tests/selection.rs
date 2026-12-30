//! UI11 · Same editor workflow on two project languages and the Regent grid.
use super::*;
use crate::editor::{
    EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, dock::Tab, gizmo::Tool, theme::Lang,
};
use winit::keyboard::ModifiersState as Mods;

fn render(target: &mut Capture, preview: &mut Preview) -> crate::editor::Result<()> {
    // This fixture calls Panel::document_pick directly. Mirror Editor::pick's
    // invalidation instead of waiting for an unrelated FPS counter refresh.
    preview.gui.drawn = None;
    for _ in 0..16 {
        target.engine.render(&target.view, &[], [0.; 4], 0.)?;
        preview.paint(&target.engine, &target.view, false)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal and the disposable UI11 projects"]
fn project_selection_with_metal() -> crate::editor::Result<()> {
    let root = std::path::PathBuf::from(std::env::var("LUMA_SELECTION_TEST")?).canonicalize()?;
    let mut target = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    let out = root.join("proof");
    let path = "scenes/main.luma.scene.json";
    for lang in ["ts", "rust"] {
        let dir = root.join(lang);
        assert_eq!(fs::read(dir.join(path))?, fs::read(root.join("room.json"))?);
        preview.document(&mut target.engine, &dir, "main")?;
        let panel = &mut preview.gui.panel;
        panel.layout.lang = Lang::En;
        panel.tab(Tab::Content);
        panel.tab(Tab::Tree);
        panel.tab(Tab::World);
        panel.tab(Tab::Details);
        panel.tools.tool = Tool::Move;
        let level = panel.level.as_mut().unwrap();
        let ids = ["seating", "chair-west", "chair-east"];
        level.current.set_selection(ids.map(String::from).to_vec());
        let before = level.current.clone();
        let start = before.pivot()?;
        assert_eq!(before.roots(), [before.doc.index("seating")?]);
        let pose = |dx: f64| {
            let mut p = start;
            p.position[0] += dx;
            p
        };
        level.transform(&mut target.engine, pose(0.04), false)?;
        level.rollback(&mut target.engine)?;
        assert!(level.undo.is_empty() && !level.dirty());
        for i in 1..=12 {
            level.transform(&mut target.engine, pose(i as f64 / 100.), i == 12)?;
        }
        assert_eq!(level.undo.len(), 1);
        let after = level.current.doc.resolve()?;
        let old = before.doc.resolve()?;
        for id in ids {
            let i = before.doc.index(id)?;
            assert!((after[i].position.x - old[i].position.x - 0.12).abs() < 1e-9);
        }
        assert_eq!(level.diff(), ["~  seating    transform"]);
        level.step(&mut target.engine, false)?;
        assert!(level.current == before && !level.dirty());
        level.step(&mut target.engine, true)?;
        assert_eq!(level.current.selected_ids(), ids);
        level.set_running(&mut target.engine, true)?;
        level.current.select_only(Some("cup".into()));
        level.set_running(&mut target.engine, false)?;
        assert_eq!(level.current.selected_ids(), ids);
        assert_eq!(level.undo.len(), 1);
        level.save()?;
        assert_eq!(Level::open(&dir, "main")?.current.doc, level.current.doc);
        if lang == "ts" {
            level
                .current
                .set_selection(vec!["chair-west".into(), "chair-east".into()]);
            render(&mut target, &mut preview)?;
            screenshot(&target, out.join("chairs.png"))?;
        }
    }

    let dir = root.join("regent");
    preview.document(&mut target.engine, &dir, "main")?;
    let panel = &mut preview.gui.panel;
    panel.layout.lang = Lang::Tr;
    panel.tools.tool = Tool::Move;
    let level = panel.level.as_mut().unwrap();
    let mut v = level.current.clone();
    let x = v.doc.nodes[v.doc.index("regent")?].transform.position[0];
    let mut centers = Vec::new();
    for (i, color) in ["#f2a325", "#24394c", "#f2a325"].into_iter().enumerate() {
        let center = [x + (i as f64 - 1.) * 1.36, 0.44, -0.85];
        centers.push(center);
        let mut n = Node {
            name: format!("Bariyer   {:02}", i + 1),
            material: Some(luma_engine::document::Material {
                color: color.into(),
                roughness: 0.55,
                metallic: 0.12,
            }),
            transform: Local {
                position: center,
                scale: [1.25, 0.88, 0.53],
                ..Default::default()
            },
            ..Default::default()
        };
        set_new_geometry(&mut n, Mesh::Box);
        if i == 1 {
            n.body = None;
        }
        v.add("barrier", n);
    }
    level.change(&mut target.engine, v, true)?;
    target.engine.editor_set_viewpoint(
        Viewpoint {
            eye: [x - 6.2, 3.62, -6.8],
            target: [x, 0.66, 1.9],
            fov: 36.,
        },
        true,
    )?;
    render(&mut target, &mut preview)?;
    let panel = &mut preview.gui.panel;
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1., 1.));
    let points: Vec<_> = centers
        .iter()
        .map(|c| panel.tools.project(viewport, *c).unwrap())
        .collect();
    for (i, mods) in [
        (0, Mods::empty()),
        (1, Mods::SUPER),
        (2, Mods::SHIFT),
        (0, Mods::SUPER),
        (0, Mods::SUPER),
    ] {
        panel.document_pick(&target.engine, points[i].x, points[i].y, mods);
    }
    let level = panel.level.as_mut().unwrap();
    let ids = ["barrier-2", "barrier-3", "barrier-1"];
    assert_eq!(level.current.selected_ids(), ids);
    let (center, radius) = level.frame_selection(&target.engine).unwrap();
    assert!(
        (center - glam::DVec3::from_array(centers[1])).length() < 1e-4
            && (2.0..2.1).contains(&radius)
    );
    render(&mut target, &mut preview)?;
    screenshot(&target, out.join("barriers.png"))?;
    let panel = &mut preview.gui.panel;
    assert_eq!(panel.tools.secondary.len(), 2);
    let level = panel.level.as_mut().unwrap();
    let before = level.current.clone();
    let start = before.pivot()?;
    // Exercise the actual handle hit test, press, consecutive moves and release.
    let view = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 540.));
    let (camera, origin) = panel.tools.projection();
    let center = panel.tools.project(view, start.position).unwrap();
    let mut end = start.position;
    end[0] += 0.5;
    let axis = (panel.tools.project(view, end).unwrap() - center).normalized();
    let ctx = egui::Context::default();
    crate::editor::theme::setup(&ctx);
    let mut count = 0;
    for (step, button) in [
        (0., None),
        (0., Some(true)),
        (7., None),
        (18., None),
        (24., Some(false)),
    ] {
        let pos = center + axis * (31. + step);
        let mut input = egui::RawInput {
            screen_rect: Some(view),
            ..Default::default()
        };
        input.events.push(egui::Event::PointerMoved(pos));
        if let Some(pressed) = button {
            input.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        let mut delta = None;
        let pivot = level.current.pivot()?;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    delta =
                        panel
                            .tools
                            .gizmo
                            .show(ui, view, camera, origin, pivot, Tool::Move, false);
                });
        });
        if let Some(change) = delta {
            level.transform(&mut target.engine, change.pose, change.finished)?;
            count += 1;
        }
    }
    assert!(count >= 3 && !level.pending());
    assert_eq!(level.undo.len(), 2);
    let dx = level.current.pivot()?.position[0] - start.position[0];
    assert!(dx > 0.1);
    for id in ids {
        let i = before.doc.index(id)?;
        assert!(
            (level.current.doc.nodes[i].transform.position[0]
                - before.doc.nodes[i].transform.position[0]
                - dx)
                .abs()
                < 1e-8
        );
    }
    level.step(&mut target.engine, false)?;
    assert!(level.current == before);
    for i in 1..=6 {
        let mut p = start;
        p.rotation[1] = i as f32 * 5.;
        level.transform(&mut target.engine, p, i == 6)?;
    }
    let expected = before.transform_selection(Pose {
        rotation: [0., 30., 0.],
        ..start
    })?;
    assert!(level.current == expected);
    let mut scale = level.current.pivot()?;
    scale.scale[2] = 1.2;
    level.transform(&mut target.engine, scale, true)?;
    level.step(&mut target.engine, false)?;
    assert!(level.current == expected);
    level.step(&mut target.engine, false)?;
    assert!(level.current == before);
    level.act(&mut target.engine, Action::Duplicate)?;
    assert_eq!(level.current.doc.nodes.len(), 10);
    level.act(&mut target.engine, Action::Delete)?;
    assert_eq!(level.current.doc, before.doc);
    level.step(&mut target.engine, false)?;
    level.step(&mut target.engine, false)?;
    assert!(level.current == before);
    for studio in [false, true] {
        level.studio_requested = studio;
        level.set_running(&mut target.engine, true)?;
        assert_eq!(level.in_studio(), studio);
        assert_eq!(level.current.selected_ids(), ["regent"]);
        level.set_running(&mut target.engine, false)?;
        assert!(level.current == before);
        assert_eq!(level.undo.len(), 1);
    }
    assert!(level.dirty());
    assert_eq!(
        fs::read(dir.join(path))?,
        fs::read(root.join("regent.json"))?
    );
    Ok(())
}
