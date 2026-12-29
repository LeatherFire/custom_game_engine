//! Exercise actual D1 load, viewport, redisplay and the editor inspector.
use super::*;
use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, dock::Tab, theme::Lang};
use luma_engine::game::CameraStyle;
#[test]
#[ignore = "requires Metal and a sample project"]
fn style_and_standby_with_metal() -> crate::editor::Result<()> {
    let dir = std::path::PathBuf::from(std::env::var("LUMA_STYLE_PROJECT")?).canonicalize()?;
    let out = std::path::PathBuf::from(std::env::var("LUMA_STYLE_CAPTURE")?);
    fs::create_dir(&out)?;
    let mut t = Capture::new(1536, 864)?;
    let mut level = Level::open(&dir, "main")?;
    let camera = level
        .current
        .doc
        .nodes
        .iter()
        .position(|n| n.camera.is_some())
        .ok_or("No camera")?;
    let stored = level.current.doc.nodes[camera]
        .camera
        .as_ref()
        .unwrap()
        .style;
    let mut original = None;
    for (i, (name, style)) in [
        ("standard", None),
        ("line", Some(CameraStyle::line())),
        ("print", Some(CameraStyle::print())),
        ("authored", stored),
        ("restore", None),
    ]
    .into_iter()
    .enumerate()
    {
        let mut next = level.current.clone();
        next.doc.nodes[camera].camera.as_mut().unwrap().style = style;
        level.apply(&mut t.engine, next, i == 0, false)?;
        assert!(!t.engine.editor_settled());
        for _ in 0..64 {
            t.engine.render(&t.view, &[], [0.; 4], 0.)?;
        }
        let pixels = t.read()?;
        screenshot(&t, out.join(format!("{name}.png")))?;
        for _ in 0..3 {
            assert!(t.engine.editor_redisplay(&t.view)?);
            assert_eq!(
                pixels
                    .iter()
                    .zip(t.read()?)
                    .filter(|(a, b)| **a != *b)
                    .count(),
                0
            );
        }
        if let Some(before) = &original {
            let err: usize = pixels
                .iter()
                .zip(before as &Vec<u8>)
                .map(|(x, y)| x.abs_diff(*y) as usize)
                .sum();
            let delta = err as f64 / pixels.len() as f64;
            println!("{name} compared to standard: {delta:.3}");
            if name == "restore" {
                assert!(delta < 1.0)
            }
            if name == "line" || name == "print" {
                assert!(delta > 4.)
            }
        } else {
            original = Some(pixels);
        }
        let mut view = t.engine.editor_viewpoint();
        view.eye[0] += 0.001;
        t.engine.editor_set_viewpoint(view, false)?;
        assert!(!t.engine.editor_redisplay(&t.view)?);
    }
    drop(t);
    let mut t = Capture::new(1344 + EXTRA_WIDTH, 802 + EXTRA_HEIGHT)?;
    t.engine.set_editor_viewport([0, VIEW_Y, 1344, 802]);
    let mut ws = Preview::new(&t.engine, 0, false, false)?;
    ws.document(&mut t.engine, &dir, "main")?;
    let p = &mut ws.gui.panel;
    p.layout.lang = Lang::Tr;
    p.tab(Tab::Details);
    p.level.as_mut().unwrap().current.selected = Some(level.current.doc.nodes[camera].id.clone());
    for _ in 0..64 {
        t.engine.render(&t.view, &[], [0.; 4], 0.)?;
    }
    ws.gui.panel.rates.standby = true;
    for _ in 0..5 {
        assert!(t.engine.editor_redisplay(&t.view)?);
        ws.paint(&t.engine, &t.view, false)?;
    }
    screenshot(&t, out.join("inspector.png"))?;
    Ok(())
}
