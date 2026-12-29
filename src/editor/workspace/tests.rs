use super::*;
use crate::editor::{Preview, Result, support};
use luma_engine::script::Script;
use std::fs;

fn far() -> Viewpoint {
    Viewpoint {
        eye: [100000.00002, 3., 8.],
        target: [100000.00002, 1., 0.],
        fov: 44.,
    }
}

#[test]
fn personal_views_preserve_layout_slots_and_reject_invalid_defaults() -> Result<()> {
    let mut space = Workspace {
        camera: Some(far()),
        ..Default::default()
    };
    space.bookmark(1, 0, true, Lang::Tr);
    space.bookmark(0, 0, false, Lang::Tr);
    assert!(space.next.is_none());
    space.bookmark(1, 0, false, Lang::Tr);
    assert_eq!(space.next.unwrap().0, far());
    for i in 0..3 {
        let mut layout = Layout::default();
        layout.preset(i);
        assert!(layout.valid());
        space.prefs.layouts[i] = Some(layout);
    }
    space.prefs.snap.linear = true;
    space.prefs.orbit = 1.75;
    let dir = std::env::temp_dir().join(format!("luma-ui06-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let path = dir.join("settings.json");
    save_settings(&path, &space.prefs)?;
    let file = read_settings(&path)?;
    let mut loaded: Preferences = serde_json::from_slice(&file)?;
    assert!(loaded.valid());
    assert_eq!(space.prefs, loaded);
    loaded.reset_controls();
    assert_eq!(loaded.bookmarks, space.prefs.bookmarks);
    assert_eq!(loaded.layouts, space.prefs.layouts);
    assert!(!loaded.snap.linear);
    loaded.snap.meters = 0.;
    assert!(!loaded.valid());
    loaded.snap = Snap::default();
    loaded.bookmarks.get_mut("car").unwrap()[0]
        .as_mut()
        .unwrap()
        .target = far().eye;
    assert!(!loaded.valid());
    let link = dir.join("link");
    std::os::unix::fs::symlink(&path, &link)?;
    assert!(read_settings(&link).is_err());
    assert!(save_settings(&link, &loaded).is_err());
    assert_eq!(read_settings(&path)?, file);
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn focus_fits_portrait_and_landscape_at_distance() {
    let camera = far();
    let point = DVec3::from(camera.target);
    for aspect in [0.45, 1., 16. / 9., 2.4] {
        let view = Workspace::frame_sphere(camera, point, 1.5, aspect, 1.2);
        assert!(view.valid());
        let radius = DVec3::from(view.eye).distance(point);
        let theta = (1.5 / radius).asin();
        let vertical = 0.5 * f64::from(camera.fov.to_radians());
        assert!(theta < vertical && theta.tan() < aspect * vertical.tan());
        let moved = Workspace::nudge(view, egui::vec2(100., 20.), 540., 2.);
        assert!(DVec3::from(moved.target).distance(point) > 0.1);
        assert!((DVec3::from(moved.target).distance(moved.eye.into()) - radius).abs() < 0.000001);
    }
}

#[test]
fn steps_are_independent_and_keep_the_first_pose() {
    let snap = Snap {
        linear: true,
        angular: true,
        scaling: true,
        ..Default::default()
    };
    assert_eq!(snap.distance(0.36), 0.25);
    assert_eq!(snap.distance(-0.36), -0.25);
    assert!((snap.angle(38_f32.to_radians()).to_degrees() - 45.).abs() < 0.00001);
    assert_eq!(snap.factor(1.19), 1.2);
    assert_eq!(Snap::default().factor(1.19), 1.19);
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn studio_controls_and_modal_views() -> Result<()> {
    let out = std::env::var_os("LUMA_UI06_CAPTURE").map(std::path::PathBuf::from);
    let dir = std::env::temp_dir().join(format!("luma-space-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let scene = std::env::var("LUMA_UI06_SCENE").unwrap_or_else(|_| "main".into());
    let slot = crate::native::SCENES
        .iter()
        .position(|n| *n == scene)
        .unwrap() as u8;
    for (w, h, compact) in [(2560, 1708, false), (1280, 760, true)] {
        let mut target = support::Capture::new(w, h)?;
        let engine = &mut target.engine;
        let mut prev = Preview::new(engine, slot, false, false)?;
        let script = Script::with_scene(slot)?;
        let p = &mut prev.gui.panel;
        p.tools.editing = true;
        p.tools.tool = Tool::Move;
        p.layout.lang = if compact { Lang::En } else { Lang::Tr };
        engine.set_editor_viewport(p.layout.physical(w, h, 2.));
        engine.editor_render(
            &target.view,
            &script.editor_first_packet()?,
            [0.; 4],
            0.,
            |e| {
                p.tools
                    .doc
                    .bind(e, &scene, &script.editor_revision, &dir, p.layout.lang)
                    .unwrap();
            },
        )?;
        p.inspector.sync(engine);
        p.sync_preferences(engine);
        let initial = engine.editor_viewpoint();
        p.space.bookmark(slot.into(), 0, true, p.layout.lang);
        if slot == 0 {
            let key = p.inspector.selected_key().unwrap();
            p.tools.refresh(engine, Some(key), None);
            let (_, pose) = p.tools.doc.target(key).unwrap();
            p.align(None);
            let (id, change) = p.tools.delta.take().unwrap();
            p.tools.doc.change(engine, id, change)?;
            let aligned = p.tools.doc.target(key).unwrap().1;
            for x in aligned.position {
                assert_eq!(x * 4., (x * 4.).round());
            }
            p.tools.doc.step(engine, false)?;
            assert_eq!(p.tools.doc.target(key).unwrap().1, pose);
            p.space.frame = true;
            assert!(p.apply_view(engine));
            assert_ne!(engine.editor_viewpoint(), initial);
            p.space.bookmark(slot.into(), 0, false, p.layout.lang);
            assert!(p.apply_view(engine));
            assert_eq!(engine.editor_viewpoint(), initial);
            engine.editor_set_viewpoint(far(), true)?;
            assert!((engine.editor_viewpoint().eye[0] - far().eye[0]).abs() < 0.000002);
            engine.reset_camera();
            assert_eq!(engine.editor_viewpoint(), initial);
            engine.editor_set_viewpoint(initial, true)?;
        }
        for name in if compact {
            vec!["compact", "compact-settings"]
        } else {
            vec![
                "scene",
                "guides",
                "grid",
                "camera",
                "snap",
                "display",
                "quality",
                "layouts",
                "shortcuts",
                "find",
                "share",
                "en",
                "palette",
                "light",
            ]
        } {
            let p = &mut prev.gui.panel;
            p.space.notice = None;
            p.dismiss();
            match name {
                "guides" => {
                    p.space.prefs.thirds = true;
                    p.space.prefs.ratio = 2;
                    p.space.prefs.safety = true;
                    p.space.prefs.snap.linear = true;
                }
                "grid" => {
                    p.space.prefs.grid = true;
                    p.space.prefs.reticle = true;
                }
                "camera" | "compact-settings" => {
                    p.space.prefs.grid = false;
                    p.space.prefs.reticle = false;
                    p.space.show(Page::Camera)
                }
                "snap" => p.space.show(Page::Snap),
                "display" => p.space.show(Page::Guides),
                "quality" => p.space.show(Page::Quality),
                "layouts" => p.space.show(Page::Layout),
                "shortcuts" => p.space.show(Page::Keys),
                "find" => {
                    p.space.search();
                    p.space.find = "ışık".into()
                }
                "share" => p.share.open = true,
                "light" => {
                    if slot != 0 {
                        continue;
                    }
                    let mut spot =
                        luma_engine::editor_scene::LightSpec::default_spot([-0.02, 2.04, 0.25]);
                    spot.angle = 27_f32.to_radians();
                    spot.penumbra = 0.4;
                    spot.direction = [0.21, -1., 0.02];
                    spot.range = 2.39;
                    spot.intensity = 9.;
                    let id = p.tools.doc.spawn_light(&mut target.engine, spot)?;
                    p.inspector.sync(&target.engine);
                    p.inspector.select_light(id);
                    p.tools.tool = Tool::Rotate;
                }
                "en" => {
                    p.space.prefs.reset_controls();
                    p.layout.lang = Lang::En;
                    p.layout.preset(1);
                }
                _ => {}
            }
            target
                .engine
                .set_editor_viewport(p.layout.physical(w, h, 2.));
            if name == "palette" {
                if slot != 0 {
                    continue;
                }
                // Real hit regions of the two-column layout at 2x. Open the
                // outliner type filter and the inline picker, then edit hue.
                for (x, y) in [(193., 126.), (1068., 296.), (1123., 433.)] {
                    let pos = egui::pos2(x, y);
                    for pressed in [true, false] {
                        let mut input = egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                Pos2::ZERO,
                                egui::vec2(w as f32, h as f32) * 0.5,
                            )),
                            events: vec![
                                egui::Event::PointerMoved(pos),
                                egui::Event::PointerButton {
                                    pos,
                                    button: egui::PointerButton::Primary,
                                    pressed,
                                    modifiers: Modifiers::NONE,
                                },
                            ],
                            ..Default::default()
                        };
                        input
                            .viewports
                            .get_mut(&input.viewport_id)
                            .unwrap()
                            .native_pixels_per_point = Some(2.);
                        target.engine.render(&target.view, &[], [0.; 4], 0.)?;
                        prev.gui
                            .paint(&target.engine, &target.view, slot, input, None)?;
                        let t = &mut prev.gui.panel.tools;
                        if let Some((key, change)) = t.surface_delta.take() {
                            t.doc.change_surface(&mut target.engine, key, change)?;
                        }
                    }
                    target.engine.render(&target.view, &[], [0.; 4], 0.)?;
                    prev.gui.drawn = None;
                    prev.paint(&target.engine, &target.view, false)?;
                }
            }
            for _ in 0..if matches!(name, "scene" | "en" | "compact" | "palette" | "light") {
                32
            } else {
                5
            } {
                target.engine.render(&target.view, &[], [0.; 4], 0.)?;
                prev.gui.drawn = None;
                prev.paint(&target.engine, &target.view, false)?;
            }
            if let Some(out) = &out {
                image::save_buffer(
                    out.join(format!("{name}.png")),
                    &target.read()?,
                    w,
                    h,
                    image::ColorType::Rgba8,
                )?;
            }
            if name == "palette" {
                assert!(prev.gui.panel.tools.doc.dirty());
            }
        }
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
#[ignore = "requires Metal, game bundle and stone.glb"]
fn surface_drag_cancel_instance_isolation_and_reopen() -> Result<()> {
    use super::super::edit::{Session, SpawnSpec, SurfaceChange};
    use luma_engine::{
        editor_scene::{Snapshot, Surface, revision},
        game::{Body, Commands, Object},
    };
    let path = std::env::temp_dir().join(format!("luma-surface-{}", std::process::id()));
    fs::create_dir(&path)?;
    let version = revision(&fs::read("dist/game.js")?);
    let mut capture = support::Capture::new(640, 360)?;
    let engine = &mut capture.engine;
    let load = |engine: &mut Engine| -> Result<_> {
        let mut cmd = Commands::default();
        cmd.reset();
        cmd.camera([0., 2., 7.], [0., 0.5, 0.], 40.);
        cmd.spawn(Object::ground());
        cmd.spawn(Object::cube().at([-1.5, 0.5, 0.]).body(Body::Fixed));
        cmd.spawn(Object::cube().at([1.5, 0.5, 0.]));
        engine.apply_commands(&mut cmd)?;
        engine.render(&capture.view, &[], [0.; 4], 0.)?;
        let mut doc = Session::default();
        doc.bind(engine, "objects", &version, &path, Lang::En)?;
        Ok(doc)
    };
    let mut doc = load(engine)?;
    let mut snap = Snapshot::default();
    snap.sync(engine);
    let left = snap.objects[1].key();
    let right = snap.objects[2].key();
    let original = snap.objects[1].surface();
    let copper = Surface {
        color: [0.65, 0.22, 0.12],
        metallic: 0.9,
        roughness: 0.33,
    };
    let teal = Surface {
        color: [0.035, 0.19, 0.26],
        metallic: 0.22,
        roughness: 0.24,
    };
    let change = |s, finished| SurfaceChange {
        surface: Some(s),
        finished,
    };
    doc.change_surface(engine, left, change(teal, false))?;
    assert!(doc.pending() && doc.save(Lang::En).is_err());
    doc.cancel(engine)?;
    assert!(!doc.dirty() && !doc.can_undo());
    doc.change_surface(engine, left, change(teal, false))?;
    doc.change_surface(engine, left, change(copper, true))?;
    snap.sync(engine);
    assert_eq!(snap.objects[1].surface(), copper);
    assert_eq!(snap.objects[2].surface(), original);
    doc.step(engine, false)?;
    assert!(!doc.dirty() && !doc.can_undo());
    snap.sync(engine);
    assert_eq!(snap.objects[1].surface(), original);
    doc.step(engine, true)?;
    assert!(
        doc.change_surface(
            engine,
            right,
            change(
                Surface {
                    metallic: -1.,
                    ..copper
                },
                true
            )
        )
        .is_err()
    );
    assert!(
        doc.change_surface(engine, snap.objects[0].key(), change(teal, true))
            .is_err()
    );
    // Also check two instances sharing an imported rigid GLB.
    let spec = SpawnSpec::default_model("assets/nature/stone.glb".into(), [0., 0., -2.]);
    let stone = doc.spawn(engine, spec.clone(), false)?;
    let untouched = doc.duplicate(engine, stone)?;
    doc.change_surface(engine, stone, change(teal, true))?;
    let duplicate = doc.duplicate(engine, stone)?;
    doc.delete(engine, stone)?;
    let stone = doc.step(engine, false)?.unwrap();
    snap.sync(engine);
    let surface = |k| {
        snap.objects
            .iter()
            .find(|o| o.key() == k)
            .unwrap()
            .surface()
    };
    assert_eq!(surface(untouched), spec.surface());
    assert_eq!(surface(stone), teal);
    assert_eq!(surface(duplicate), teal);
    doc.change_surface(
        engine,
        stone,
        SurfaceChange {
            surface: None,
            finished: true,
        },
    )?;
    snap.sync(engine);
    assert_eq!(
        snap.objects
            .iter()
            .find(|o| o.key() == stone)
            .unwrap()
            .surface(),
        spec.surface()
    );
    doc.step(engine, false)?;
    doc.delete(engine, left)?;
    doc.step(engine, false)?;
    doc.save(Lang::En)?;
    let saved = doc.path().to_owned();
    let mut file: serde_json::Value = serde_json::from_slice(&fs::read(&saved)?)?;
    assert_eq!(file["surfaces"].as_array().unwrap().len(), 2);
    let expected = vec![copper, original, teal, spec.surface(), teal];
    let reopened = load(engine)?;
    assert!(!reopened.dirty());
    snap.sync(engine);
    assert_eq!(
        snap.objects[1..]
            .iter()
            .map(|o| o.surface())
            .collect::<Vec<_>>(),
        expected
    );
    file["surfaces"][0]["original"] = "wrong".into();
    fs::write(saved, serde_json::to_vec(&file)?)?;
    assert!(load(engine).is_err());
    snap.sync(engine);
    assert_eq!(snap.objects.len(), 3);
    assert_eq!(snap.objects[1].surface(), original);
    fs::remove_dir_all(&path)?;
    Ok(())
}

#[test]
#[ignore = "requires Metal"]
fn snap_two_walls_and_undo_at_one_hundred_kilometres() -> Result<()> {
    use luma_engine::{
        editor_scene::Snapshot,
        game::{Body, Commands, Object},
    };
    let dir = std::env::temp_dir().join(format!("luma-walls-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let mut capture = support::Capture::new(640, 360)?;
    let engine = &mut capture.engine;
    let base = 100_000.;
    let mut cmd = Commands::default();
    cmd.reset();
    cmd.camera([base + 1., 3., 8.], [base + 1., 1., 0.], 42.);
    cmd.spawn(Object::ground());
    cmd.spawn(
        Object::cube()
            .at([base + 0.00013, 1., 0.])
            .size([2., 2., 0.25])
            .body(Body::Fixed),
    );
    cmd.spawn(
        Object::cube()
            .at([base + 2.32, 1., 0.00])
            .size([2., 2., 0.25])
            .body(Body::Fixed),
    );
    cmd.spawn(
        Object::cube()
            .at([base - 2.32, 1., 0.15])
            .size([2., 2., 0.25])
            .yaw(0.4),
    );
    engine.apply_commands(&mut cmd)?;
    engine.render(&capture.view, &[], [0.; 4], 0.)?;
    let mut snap = Snapshot::default();
    snap.sync(engine);
    let [ground, left, right, turned] = std::array::from_fn(|i| snap.objects[i].key());
    assert!(engine.editor_corner_offset(left, ground).is_none());
    assert!(engine.editor_corner_offset(left, left).is_none());
    let ctx = egui::Context::default();
    let mut panel = Panel::new(&ctx)?;
    panel.tools.editing = true;
    panel
        .tools
        .doc
        .bind(engine, "walls", "rev", &dir, Lang::Tr)?;
    let gap = |engine: &Engine, key| {
        DVec3::from(engine.editor_corner_offset(key, left).unwrap()).length()
    };
    for obj in [right, turned] {
        panel.inspector.sync(engine);
        panel.inspector.select(Some(obj));
        panel.tools.refresh(engine, Some(obj), None);
        panel.align(None);
        let (key, change) = panel.tools.delta.take().unwrap();
        assert_eq!(key, obj);
        panel.tools.doc.change(engine, key, change)?;
        let grid = panel.tools.doc.target(key).unwrap().1;
        let before = gap(engine, obj);
        assert!(before > 0.05);
        panel.tools.refresh(engine, Some(obj), None);
        panel.snap_to_object(engine, Some(left));
        let (key, change) = panel.tools.delta.take().unwrap();
        panel.tools.doc.change(engine, key, change)?;
        let after = gap(engine, obj);
        println!("100 km · before {before:.9} m · after {after:.9} m");
        assert!(after < 0.000001);
        if obj == right {
            let left_pose = panel.tools.doc.target(left).unwrap().1;
            let right_pose = panel.tools.doc.target(right).unwrap().1;
            let face_gap = (right_pose.position[0] - left_pose.position[0] - 2.).abs();
            assert!(face_gap < 0.000001, "independent face gap {face_gap}");
        }
        panel.tools.doc.step(engine, false)?;
        assert_eq!(panel.tools.doc.target(key).unwrap().1, grid);
        panel.tools.doc.step(engine, true)?;
        assert!(gap(engine, obj) < 0.000001);
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn interior_catalogue_reveals_selected_file_and_keeps_instances_separate() -> Result<()> {
    inspect_catalogue(
        "interiors",
        &[
            ("loft", "moss-chair", "olive"),
            ("listening", "leather-chair", "speaker"),
        ],
    )
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn night_catalogue_camera_and_repeated_meshes() -> Result<()> {
    inspect_catalogue("night", &[("night", "sentinel", "case")])
}

fn inspect_catalogue(collection: &str, scenes: &[(&str, &str, &str)]) -> Result<()> {
    use luma_engine::editor_scene::Snapshot;
    let out = std::env::var_os("LUMA_INTERIOR_CAPTURE").map(std::path::PathBuf::from);
    let dir = std::env::temp_dir().join(format!("luma-{collection}-{}", std::process::id()));
    fs::create_dir(&dir)?;
    for &(scene, focus, pair) in scenes {
        let slot = crate::native::SCENES
            .iter()
            .position(|id| *id == scene)
            .unwrap() as u8;
        let (w, h) = (2560, 1708);
        let mut target = support::Capture::new(w, h)?;
        let engine = &mut target.engine;
        let mut prev = Preview::new(engine, slot, false, false)?;
        let script = Script::with_scene(slot)?;
        let p = &mut prev.gui.panel;
        p.tools.editing = true;
        p.tools.tool = Tool::Move;
        engine.set_editor_viewport(p.layout.physical(w, h, 2.));
        engine.editor_render(
            &target.view,
            &script.editor_first_packet()?,
            [0.; 4],
            0.,
            |e| {
                p.tools
                    .doc
                    .bind(e, scene, &script.editor_revision, &dir, p.layout.lang)
                    .unwrap();
            },
        )?;
        let mut snap = Snapshot::default();
        snap.sync(engine);
        assert!(snap.objects.iter().all(|o| o.loaded));
        let keys = |id: &str| {
            let path = format!("assets/{collection}/{id}.glb");
            snap.objects
                .iter()
                .filter(|o| o.path.as_deref() == Some(&path))
                .map(|o| o.key())
                .collect::<Vec<_>>()
        };
        let key = keys(focus)[0];
        let pair = keys(pair);
        let (left, right) = (pair[0], pair[1]);
        let doc = &mut p.tools.doc;
        let original = doc.target(left).unwrap().1;
        let other = doc.target(right).unwrap().1;
        let mut pose = original;
        pose.position[0] += 0.237;
        doc.change(
            engine,
            left,
            Change {
                pose,
                finished: true,
            },
        )?;
        assert_eq!(doc.target(left).unwrap().1, pose);
        assert_eq!(doc.target(right).unwrap().1, other);
        doc.step(engine, false)?;
        assert!(!doc.dirty());
        assert_eq!(doc.target(left).unwrap().1, original);
        p.inspector.sync(engine);
        p.inspector.select(Some(key));
        assert_eq!(p.selected_asset(), None);
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(w as f32, h as f32) * 0.5,
            )),
            events: vec![egui::Event::Key {
                key: Key::B,
                physical_key: Some(Key::B),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            }],
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(2.);
        prev.gui.paint(engine, &target.view, slot, input, None)?;
        let path = format!("assets/{collection}/{focus}.glb");
        assert_eq!(prev.gui.panel.selected_asset(), Some(path.as_str()));
        for (lang, suffix) in [(Lang::Tr, "tr"), (Lang::En, "en")] {
            prev.gui.panel.layout.lang = lang;
            let engine = &mut target.engine;
            for _ in 0..32 {
                engine.render(&target.view, &[], [0.; 4], 0.)?;
                prev.gui.drawn = None;
                prev.paint(engine, &target.view, false)?;
            }
            if let Some(out) = &out {
                image::save_buffer(
                    out.join(format!("{scene}-{suffix}.png")),
                    &target.read()?,
                    w,
                    h,
                    image::ColorType::Rgba8,
                )?;
            }
            assert_eq!(prev.gui.panel.inspector.selected_key(), Some(key));
        }
        if scene == "night" {
            let engine = &mut target.engine;
            // The paused editor owns the orbit. Playback restores the authored
            // view, and game input cannot be applied a second time by the host.
            let original = engine.editor_viewpoint();
            let drag = [48., 5., 0., 0.];
            engine.editor_render(&target.view, &[], drag, 0., |_| {})?;
            assert_ne!(original, engine.editor_viewpoint());
            let mut play = Script::with_scene(slot)?;
            let dt = 1. / 60.;
            let packet = play.frame(dt, 0., [0.; 4])?;
            engine.editor_render(&target.view, &packet, drag, dt, |_| {})?;
            assert_eq!(original, engine.editor_viewpoint());
            let packet = play.frame(dt, dt, drag)?;
            engine.editor_render(&target.view, &packet, drag, dt, |_| {})?;
            let moved = engine.editor_viewpoint();
            assert_ne!(original.target, moved.target);
            assert_eq!(original.eye, moved.eye);
        }
        if scene == "listening" {
            let engine = &mut target.engine;
            snap.sync(engine);
            assert_eq!(snap.lights.iter().map(|l| l.shadow_faces).sum::<u32>(), 16);
            assert!(snap.lights.iter().all(|l| l.shadow_faces_updated == 0));
            for (lang, suffix, faces) in [(Lang::Tr, "point-tr", 6), (Lang::En, "spot-en", 1)] {
                let id = snap
                    .lights
                    .iter()
                    .find(|l| l.shadow_faces == faces)
                    .unwrap()
                    .id;
                let panel = &mut prev.gui.panel;
                panel.layout.lang = lang;
                panel.inspector.select_light(id);
                assert!(panel.tools.doc.light_target(id).unwrap().shadow);
                for _ in 0..3 {
                    let engine = &mut target.engine;
                    engine.render(&target.view, &[], [0.; 4], 0.)?;
                    prev.gui.drawn = None;
                    prev.paint(engine, &target.view, false)?;
                }
                assert_eq!(prev.gui.panel.inspector.selected_light(), Some(id));
                if let Some(out) = &out {
                    image::save_buffer(
                        out.join(format!("shadow-{suffix}.png")),
                        &target.read()?,
                        w,
                        h,
                        image::ColorType::Rgba8,
                    )?;
                }
            }
        }
        // Without a PNG readback the test still submits several full editor
        // frames on a disposable Metal device. Finish the work and report any
        // error here, before teardown of the last queue reference.
        target.engine.device.poll(wgpu::PollType::Wait)?;
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}

mod outliner;
