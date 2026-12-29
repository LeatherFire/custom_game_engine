// Feed the native egui workspace real key, pointer and DPI events.
use super::*;
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};

struct Fixture {
    ctx: egui::Context,
    panel: Panel,
    scale: f32,
    height: f32,
}

impl Fixture {
    fn new(scale: f32, height: f32) -> Self {
        let ctx = egui::Context::default();
        let mut fixture = Self {
            panel: Panel::new(&ctx).unwrap(),
            ctx,
            scale,
            height,
        };
        fixture.frame(vec![]);
        fixture.frame(vec![]);
        fixture
    }
    fn frame(&mut self, events: Vec<Event>) -> Option<Action> {
        let mut input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., self.height))),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(self.scale);
        let mut action = None;
        let output = self.ctx.run(input, |ctx| {
            action = self.panel.show(
                ctx,
                State {
                    size: [1920, 1080],
                    frame_gen_supported: true,
                    ..Default::default()
                },
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
            );
        });
        assert_eq!(output.pixels_per_point, self.scale);
        action
    }
    fn click(&mut self, x: f32, y: f32) -> Option<Action> {
        let pos = pos2(x, y);
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos), button(true)]);
        self.frame(vec![button(false)])
    }
    fn key(&mut self, key: egui::Key) -> Option<Action> {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }])
    }
}

#[test]
fn native_workspace_routes_controls_and_keeps_the_view_clear() {
    for scale in [1., 1.5, 2.] {
        let mut ui = Fixture::new(scale, 854.);
        assert_eq!(ui.click(500., 350.), None);
        assert_eq!(
            ui.click(224., 56.),
            Some(Action::Select(crate::native::SCENES.len()))
        );
        assert_eq!(ui.click(252., 56.), Some(Action::Select(1)));
        assert_eq!(ui.click(295., 56.), Some(Action::Reset));
        assert_eq!(ui.click(327., 56.), Some(Action::Toggle(OptionKey::Wind)));
        assert_eq!(ui.click(358., 56.), Some(Action::Toggle(OptionKey::Fog)));
        assert_eq!(ui.click(389., 56.), Some(Action::Toggle(OptionKey::Clouds)));
        assert_eq!(ui.click(600., 56.), Some(Action::Play));
        assert_eq!(ui.click(692., 56.), Some(Action::Pause));
        ui.panel.tools.editing = true;
        assert_eq!(ui.click(600., 56.), Some(Action::Play));
        assert_eq!(ui.click(692., 56.), Some(Action::Restart));
        assert_eq!(ui.click(1255., 56.), Some(Action::Hide));
    }
}

#[test]
fn menus_and_language_work_at_small_height() {
    let mut ui = Fixture::new(2., 380.);
    ui.click(1244., 17.);
    assert_eq!(ui.panel.layout.lang, theme::Lang::En);
    ui.click(1180., 56.);
    ui.frame(vec![]);
    assert!(ui.panel.modal());
    ui.key(egui::Key::Escape);
    assert!(!ui.panel.modal());
    ui.click(1205., 17.);
    assert_eq!(ui.panel.layout.lang, theme::Lang::Tr);
    ui.click(1070., 56.);
    assert!(ui.panel.layout.current(dock::Tab::World));
    ui.click(1222., 366.);
    assert!(ui.panel.layout.current(dock::Tab::Stats));
}

#[test]
fn search_is_keyboard_operable_and_errors_reveal_the_log() {
    let mut ui = Fixture::new(1., 854.);
    ui.panel.search();
    ui.frame(vec![]);
    assert!(ui.ctx.wants_keyboard_input());
    ui.frame(vec![Event::Text("orman".into())]);
    ui.key(egui::Key::Escape);
    ui.panel.error("test".into());
    assert!(ui.panel.layout.current(dock::Tab::Log));
    ui.frame(vec![]);
}

// Hold the scene and GPU target fixed while recreating the workspace, then
// check a second target at the smallest supported window size.
#[test]
#[ignore = "requires Metal and npm run build"]
fn metal_workspace_after_docking_and_at_minimum_size() -> Result<()> {
    let mut ui = Fixture::new(2., 854.);
    let start = pos2(986., 93.);
    let left = pos2(12., 290.);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    ui.frame(vec![Event::PointerMoved(start), button(start, true)]);
    ui.frame(vec![Event::PointerMoved(start.lerp(left, 0.5))]);
    ui.frame(vec![Event::PointerMoved(left)]);
    ui.frame(vec![button(left, false)]);
    ui.frame(vec![]);
    ui.click(1070., 56.);
    assert!(ui.panel.layout.current(dock::Tab::World));
    let path = std::env::temp_dir().join(format!("luma-metal-{}.json", std::process::id()));
    ui.panel.layout.save_to(&path)?;
    let restored = Layout::load_from(&path);
    std::fs::remove_file(path)?;
    assert_eq!(restored, ui.panel.layout);
    for (file, layout, width, height, viewport) in [
        ("restored.png", restored, 2560, 1708, [536, 156, 1384, 1080]),
        (
            "compact.png",
            Layout::default(),
            1280,
            760,
            [0, 156, 640, 296],
        ),
    ] {
        assert_eq!(layout.physical(width, height, 2.), viewport);
        let mut script = luma_engine::script::Script::with_scene(0)?;
        let mut target = support::Capture::new(width, height)?;
        target.engine.set_editor_viewport(viewport);
        let mut preview = Preview::new(&target.engine, 0, false, false)?;
        preview.gui.panel.layout = layout;
        for i in 0..32 {
            let packet = script.frame(1. / 60., i as f32 / 60., [0.; 4])?;
            target.tick(&packet)?;
            preview.paint(&target.engine, &target.view, false)?;
        }
        let data = target.read()?;
        let [x, y, w, h] = viewport;
        let sample = |x: u32, y: u32| {
            let offset = ((y * width + x) * 4) as usize;
            &data[offset..offset + 4]
        };
        assert_ne!(sample(x + w / 2, y + h / 2), sample(x + 5, y + 5));
        if x > 0 {
            assert_eq!(sample(480, y + 10), &[22, 24, 28, 255]);
        }
        if let Some(dir) = std::env::var_os("LUMA_WORKSPACE_CAPTURE") {
            image::save_buffer(
                std::path::Path::new(&dir).join(file),
                &data,
                width,
                height,
                image::ColorType::Rgba8,
            )?;
        }
    }
    Ok(())
}

#[test]
fn panels_menu_can_reopen_and_switch_tabs() {
    let mut ui = Fixture::new(2., 854.);
    for _ in 0..2 {
        ui.click(1180., 56.);
        ui.frame(vec![]);
        assert!(ui.panel.modal());
        ui.click(1080., 93.);
        assert!(!ui.panel.modal());
        assert!(ui.panel.layout.current(dock::Tab::Tree));
        ui.frame(vec![]);
    }
    ui.panel.help();
    ui.frame(vec![]);
    assert!(ui.panel.modal());
    ui.key(egui::Key::Escape);
    assert!(!ui.panel.modal());
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn editing_two_boxes_roundtrip_and_conflicts() -> Result<()> {
    use super::edit::{Change, Session};
    use luma_engine::{
        editor_scene::{Snapshot, revision},
        game::{Body, Commands, Object},
    };
    let dir = std::env::temp_dir().join(format!("luma-sidecar-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let source = std::fs::read("dist/game.js")?;
    let version = revision(&source);
    let mut target = support::Capture::new(640, 360)?;
    let engine = &mut target.engine;
    let setup = |engine: &mut Engine, x| -> Result<_> {
        let mut cmd = Commands::default();
        cmd.reset();
        cmd.camera([0., 1., 6.], [0., 1., 0.], 40.);
        cmd.spawn(Object::ground());
        let first = cmd.spawn(Object::cube().at([-1., 1., 0.]).body(Body::Fixed));
        let second = cmd.spawn(Object::cube().at([x, 1., 0.]));
        cmd.spawn(Object::sphere().at([0., 4., 0.]).body(Body::Dynamic));
        cmd.spawn(
            Object::sphere()
                .at([4., 4., 0.])
                .yaw(0.36)
                .body(Body::Fixed),
        );
        engine.apply_commands(&mut cmd)?;
        engine.render(&target.view, &[], [0.; 4], 0.)?;
        Ok((first, second))
    };
    let (left, right) = setup(engine, 1.)?;
    let mut doc = Session::default();
    let l = theme::Lang::Tr;
    doc.bind(engine, "twins", &version, &dir, l)?;
    let key = engine.editor_pick(0.63, 0.5).unwrap();
    let (id, pose) = doc.target(key).unwrap();
    assert_eq!(id, right.get());
    let start = engine.world().position(left);
    let mut end = pose;
    for n in 1..=12 {
        end.position[1] = 1. + n as f64 * 0.05;
        doc.change(
            engine,
            key,
            Change {
                pose: end,
                finished: n == 12,
            },
        )?;
    }
    assert!(doc.can_undo() && doc.dirty());
    assert_eq!(doc.step(engine, false)?, Some(key));
    assert!(!doc.can_undo() && !doc.dirty());
    assert_eq!(engine.world().position(right), Some(pose.position));
    doc.step(engine, true)?;
    end.rotation = [12., 25., -30.];
    end.scale = [1., 0.8, 1.2];
    doc.change(
        engine,
        key,
        Change {
            pose: end,
            finished: true,
        },
    )?;
    doc.change(
        engine,
        key,
        Change {
            pose,
            finished: false,
        },
    )?;
    doc.cancel(engine)?;
    assert_eq!(engine.world().position(right), Some(end.position));
    assert_eq!(engine.world().position(left), start);
    doc.save(l)?;
    assert!(!doc.dirty());
    let path = doc.path().to_owned();
    let bytes = std::fs::read(&path)?;
    let file: serde_json::Value = serde_json::from_slice(&bytes)?;
    assert_eq!(file["changes"].as_array().unwrap().len(), 1);
    assert_eq!(file["changes"][0]["id"], right.get());
    let stale = engine.editor_scene_key();
    drop(doc);
    let mut next = Session::default();
    setup(engine, 1.)?;
    assert!(
        engine
            .editor_transform((stale.0, stale.1), key, id, pose)
            .is_err()
    );
    next.bind(engine, "twins", &version, &dir, l)?;
    assert_eq!(engine.world().position(left), start);
    let mut snapshot = Snapshot::default();
    snapshot.sync(engine);
    let restored = snapshot.objects[2].pose();
    for (a, b) in restored
        .rotation
        .into_iter()
        .chain(restored.scale)
        .zip(end.rotation.into_iter().chain(end.scale))
    {
        assert!((a - b).abs() < 1e-4);
    }
    assert_eq!(restored.position, end.position);
    assert!(next.target(snapshot.objects[3].key()).is_none());
    let sphere = snapshot.objects[4].key();
    for axis in [1, 2] {
        let mut pose = next.target(sphere).unwrap().1;
        for n in 1..=4 {
            let size = 1. + n as f32 * 0.1;
            pose.scale[axis] = size;
            next.change(
                engine,
                sphere,
                Change {
                    pose,
                    finished: n == 4,
                },
            )?;
            assert_eq!(next.target(sphere).unwrap().1.scale, [size; 3]);
        }
        next.step(engine, false)?;
        assert!(!next.dirty());
    }
    eprintln!(
        "ID {} {:?} → {:?}, ID {} {:?} unchanged",
        id,
        pose,
        restored,
        left.get(),
        start
    );
    let left_key = snapshot.objects[1].key();
    next.position(engine, left_key, true, l)?;
    assert!((engine.world().position(left).unwrap()[1] - 0.5).abs() < 1e-6);
    next.save(l)?;
    let both = std::fs::read(&path)?;
    setup(engine, 1.25)?;
    assert!(next.bind(engine, "twins", &version, &dir, l).is_err());
    assert!(next.blocked());
    assert_eq!(engine.world().position(left), start);
    assert_eq!(engine.world().position(right), Some([1.25, 1., 0.]));
    setup(engine, 1.)?;
    assert!(next.bind(engine, "twins", "changed", &dir, l).is_err());
    assert_eq!(std::fs::read(&path)?, both);
    setup(engine, 1.)?;
    next.bind(engine, "twins", &version, &dir, l)?;
    next.position(engine, left_key, false, l)?;
    std::fs::write(&path, b"external edit")?;
    assert!(next.save(l).is_err());
    assert_eq!(std::fs::read(&path)?, b"external edit");
    setup(engine, 1.)?;
    assert!(next.bind(engine, "twins", &version, &dir, l).is_err());
    std::fs::remove_file(&path)?;
    setup(engine, 1.)?;
    next.bind(engine, "twins", &version, &dir, l)?;
    next.save(l)?;
    setup(engine, 1.)?;
    next.bind(engine, "twins", "changed", &dir, l)?;
    assert!(!next.blocked());
    assert_eq!(std::fs::read("dist/game.js")?, source);
    if let Some(out) = std::env::var_os("LUMA_EDIT_CAPTURE") {
        std::fs::write(std::path::Path::new(&out).join("twins.json"), bytes)?;
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn editing_visuals_on_metal() -> Result<()> {
    use super::gizmo::Tool;
    use luma_engine::script::Script;
    let dir = std::env::temp_dir().join(format!("luma-edit-preview-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    for (slot, tool, file) in [
        (0, Tool::Move, "move.png"),
        (1, Tool::Rotate, "rotate.png"),
        (0, Tool::Scale, "scale.png"),
    ] {
        let mut target = support::Capture::new(2560, 1708)?;
        target.engine.set_editor_viewport([0, 156, 1920, 1080]);
        let mut preview = Preview::new(&target.engine, slot, false, false)?;
        let script = Script::with_scene(slot)?;
        let p = &mut preview.gui.panel;
        p.tools.editing = true;
        p.tools.tool = tool;
        p.layout.lang = if slot == 0 {
            theme::Lang::Tr
        } else {
            theme::Lang::En
        };
        let packet = script.editor_first_packet()?;
        let engine = &mut target.engine;
        engine.editor_render(&target.view, &packet, [0.; 4], 0., |e| {
            p.tools
                .doc
                .bind(
                    e,
                    crate::native::SCENES[slot as usize],
                    &script.editor_revision,
                    &dir,
                    p.layout.lang,
                )
                .unwrap();
        })?;
        let key = engine
            .editor_pick(if slot == 0 { 0.32 } else { 0.5 }, 0.5)
            .unwrap();
        p.inspector.sync(engine);
        p.inspector.select(Some(key));
        let (_, mut pose) = p.tools.doc.target(key).unwrap();
        if tool == Tool::Scale {
            pose.scale = [1.4, 2.2, 1.4];
            pose.rotation = [0., -12., 0.];
            p.tools.doc.change(
                engine,
                key,
                edit::Change {
                    pose,
                    finished: true,
                },
            )?;
            p.tools.doc.position(engine, key, true, p.layout.lang)?;
        }
        for _ in 0..32 {
            engine.render(&target.view, &[], [0.; 4], 0.)?;
            preview.paint(engine, &target.view, false)?;
        }
        assert!(preview.gui.panel.tools.selected.is_some());
        let pixels = target.read()?;
        if let Some(dir) = std::env::var_os("LUMA_EDIT_CAPTURE") {
            image::save_buffer(
                std::path::Path::new(&dir).join(file),
                &pixels,
                2560,
                1708,
                image::ColorType::Rgba8,
            )?;
        }
    }
    std::fs::remove_dir(dir)?;
    Ok(())
}

#[test]
#[ignore = "requires npm run build"]
fn editor_can_open_each_scene_at_time_zero() -> Result<()> {
    for slot in 0..crate::native::SCENES.len() {
        let script = luma_engine::script::Script::with_scene(slot as u8)?;
        assert_eq!(script.editor_first_packet()?.first(), Some(&0.));
    }
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn saved_transform_survives_play_stop_and_sample_switch() -> Result<()> {
    use luma_engine::{editor_scene::Snapshot, script::Script};
    let dir = std::env::temp_dir().join(format!("luma-play-stop-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let mut target = support::Capture::new(640, 360)?;
    let engine = &mut target.engine;
    let lang = theme::Lang::En;
    let mut snapshot = Snapshot::default();
    let mut expected = None;
    for (run, playing) in [false, true, false].into_iter().enumerate() {
        let mut script = Script::with_scene(0)?;
        let mut doc = edit::Session::default();
        let first = script.editor_first_packet()?;
        engine.editor_render(&target.view, &first, [0.; 4], 0., |e| {
            doc.bind(e, "main", &script.editor_revision, &dir, lang)
                .unwrap();
        })?;
        if playing {
            for i in 1..=8 {
                let packet = script.frame(1. / 60., i as f32 / 60., [0.; 4])?;
                engine.editor_render(&target.view, &packet, [0.; 4], 1. / 60., |e| {
                    assert!(
                        !doc.bind(e, "main", &script.editor_revision, &dir, lang)
                            .unwrap()
                    );
                })?;
            }
        }
        snapshot.sync(engine);
        if run == 0 {
            let key = engine.editor_pick(0.32, 0.5).unwrap();
            let (id, mut pose) = doc.target(key).unwrap();
            assert_eq!(id, 2);
            pose.position[1] += 0.625;
            expected = Some(pose.position);
            doc.change(
                engine,
                key,
                edit::Change {
                    pose,
                    finished: true,
                },
            )?;
            doc.save(lang)?;
        } else {
            assert_eq!(Some(snapshot.objects[1].position), expected);
        }
    }
    engine.set_model(true);
    engine.editor_reset_sample();
    let mut doc = edit::Session::default();
    let source = Script::with_scene(0)?.editor_revision;
    doc.bind(engine, "lantern", &source, &dir, lang)?;
    engine.render(&target.view, &[], [0.; 4], 0.)?;
    snapshot.sync(engine);
    // The screen centre is empty between the post and the light.
    assert_eq!(
        engine.editor_pick(0.5, 0.5),
        Some(snapshot.objects[0].key())
    );
    let key = engine.editor_pick(0.4375, 0.5).unwrap();
    assert_eq!(key, snapshot.objects[1].key());
    assert_eq!(engine.editor_pick(0.6, 0.37), Some(key));
    assert!(doc.target(key).is_some());
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn content_drag_and_toolbar_emit_spawn_actions() {
    use luma_engine::editor_scene::SpawnKind;
    let mut ui = Fixture::new(2., 854.);
    ui.panel.tools.editing = true;
    ui.frame(vec![]);
    // Switch Content sidebar to Models folder (bottom tray left sidebar, row 2).
    let sidebar_models = pos2(70., 722.);
    ui.click(sidebar_models.x, sidebar_models.y);
    ui.frame(vec![]);
    // Drag the first card (Cube primitive) from Content panel up into the 3D viewport.
    let card = pos2(230., 740.);
    let drop = pos2(500., 350.);
    let btn = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    ui.frame(vec![Event::PointerMoved(card), btn(card, true)]);
    ui.frame(vec![Event::PointerMoved(card + vec2(0., -30.))]);
    ui.frame(vec![Event::PointerMoved(drop)]);
    assert!(ui.panel.dragging_content());
    ui.frame(vec![btn(drop, false)]);
    assert!(!ui.panel.dragging_content());
    let Some((kind, Some([nx, ny]))) = ui.panel.tools.spawn.take() else {
        panic!("expected drag-and-drop spawn onto viewport");
    };
    assert_eq!(kind, super::content::PlaceKind::Object(SpawnKind::Box));
    assert!((0.0..=1.0).contains(&nx) && (0.0..=1.0).contains(&ny));
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn editing_spawn_duplicate_delete_and_persistence() -> Result<()> {
    use super::edit::{Change, Session, SpawnSpec};
    use luma_engine::{
        editor_scene::{Kind, Snapshot, revision},
        game::{Body, Commands, Object},
    };
    let dir = std::env::temp_dir().join(format!("luma-b1-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let source = std::fs::read("dist/game.js")?;
    let version = revision(&source);
    let mut target = support::Capture::new(640, 360)?;
    let engine = &mut target.engine;
    let setup = |engine: &mut Engine| -> Result<_> {
        let mut cmd = Commands::default();
        cmd.reset();
        cmd.camera([0., 2., 7.], [0., 0.5, 0.], 40.);
        cmd.spawn(Object::ground());
        let first = cmd.spawn(Object::cube().at([-1.5, 0.5, 0.]).body(Body::Fixed));
        let second = cmd.spawn(Object::cube().at([1.5, 0.5, 0.]));
        engine.apply_commands(&mut cmd)?;
        engine.render(&target.view, &[], [0.; 4], 0.)?;
        Ok((first, second))
    };
    let (_left, right) = setup(engine)?;
    let mut doc = Session::default();
    let l = theme::Lang::Tr;
    doc.bind(engine, "b1", &version, &dir, l)?;

    // Place a new cube at viewport center onto the ground plane (y = 0 -> bottom snap to y = 0.5).
    let drop_pt = engine.editor_place_point(0.5, 0.5).unwrap();
    let box_key = doc.spawn(engine, SpawnSpec::default_box(drop_pt), true)?;
    let (box_id, box_pose) = doc.target(box_key).unwrap();
    assert!((box_pose.position[1] - 0.5).abs() < 1e-4);

    // Spawn a sphere and a rigid GLB model (stone.glb).
    let sphere_key = doc.spawn(engine, SpawnSpec::default_sphere([0., 0., -2.]), true)?;
    let stone_key = doc.spawn(
        engine,
        SpawnSpec::default_model("assets/nature/stone.glb".into(), [2.5, 0., -1.]),
        true,
    )?;
    assert!(doc.target(stone_key).is_some());

    // Non-rigid GLB (lakebed) must be rejected cleanly without mutating scene or undo stack.
    let mut snap_before = Snapshot::default();
    snap_before.sync(engine);
    assert!(
        doc.spawn(
            engine,
            SpawnSpec::default_model("assets/nature/lakebed.glb".into(), [0., 0., 0.]),
            true,
        )
        .is_err()
    );
    let mut snap_after = Snapshot::default();
    snap_after.sync(engine);
    assert_eq!(snap_before.objects.len(), snap_after.objects.len());

    // Duplicate the spawned cube and move the duplicate.
    let dup_key = doc.duplicate(engine, box_key)?;
    let (dup_id, mut dup_pose) = doc.target(dup_key).unwrap();
    assert_ne!(dup_id, box_id);
    assert!(dup_pose.position[0] > box_pose.position[0]);
    dup_pose.position[2] -= 1.25;
    dup_pose.rotation = [0., 35., 0.];
    doc.change(
        engine,
        dup_key,
        Change {
            pose: dup_pose,
            finished: true,
        },
    )?;

    // Delete the base `right` cube and the added sphere, then verify undo/redo.
    let mut snap = Snapshot::default();
    snap.sync(engine);
    let right_key = snap
        .objects
        .iter()
        .find(|o| o.id == right.get())
        .unwrap()
        .key();
    doc.delete(engine, right_key)?;
    assert!(doc.target(right_key).is_none());
    doc.delete(engine, sphere_key)?;
    // Undo deleting sphere -> restored.
    let restored_sphere = doc.step(engine, false)?.unwrap();
    assert!(doc.target(restored_sphere).is_some());
    // Undo deleting base `right` -> restored with fresh key.
    let restored_right = doc.step(engine, false)?.unwrap();
    assert_eq!(doc.target(restored_right).unwrap().0, right.get());
    // Redo deleting base `right` -> deleted again.
    assert_eq!(doc.step(engine, true)?, None);

    // Save sidecar JSON and verify structure.
    doc.save(l)?;
    assert!(!doc.dirty());
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(doc.path())?)?;
    assert_eq!(json["added"].as_array().unwrap().len(), 4);
    assert_eq!(json["deleted"].as_array().unwrap().len(), 1);
    assert_eq!(json["deleted"][0]["id"], right.get());

    // Reload into a completely fresh scene and verify everything restores identically.
    drop(doc);
    setup(engine)?;
    let mut next = Session::default();
    next.bind(engine, "b1", &version, &dir, l)?;
    engine.render(&target.view, &[], [0.; 4], 0.)?;
    let mut reloaded = Snapshot::default();
    reloaded.sync(engine);
    // Ground + left + 4 added (box, sphere, stone, dup) = 6 objects (right was deleted).
    assert_eq!(reloaded.objects.len(), 6);
    assert!(reloaded.objects.iter().all(|o| o.id != right.get()));
    let dup = reloaded.objects.iter().find(|o| o.id == dup_id).unwrap();
    assert_eq!(dup.kind, Kind::Box);
    assert!((dup.position[2] - dup_pose.position[2]).abs() < 1e-4);
    assert!(next.target(dup.key()).is_some());
    for _ in 0..24 {
        engine.render(&target.view, &[], [0.; 4], 0.)?;
    }
    let path = next.path().to_owned();
    drop(next);
    if let Some(out) = std::env::var_os("LUMA_EDIT_CAPTURE") {
        image::save_buffer(
            std::path::Path::new(&out).join("placed.png"),
            &target.read()?,
            640,
            360,
            image::ColorType::Rgba8,
        )?;
    }
    // A missing addition cannot partially apply the deleted base object.
    let broken = std::fs::read_to_string(&path)?
        .replace("assets/nature/stone.glb", "assets/missing-asset.glb");
    std::fs::write(&path, &broken)?;
    let engine = &mut target.engine;
    setup(engine)?;
    let mut rejected = Session::default();
    assert!(rejected.bind(engine, "b1", &version, &dir, l).is_err());
    assert!(rejected.blocked());
    reloaded.sync(engine);
    assert_eq!(reloaded.objects.len(), 3);
    assert!(reloaded.objects.iter().any(|o| o.id == right.get()));
    assert_eq!(std::fs::read_to_string(path)?, broken);

    // The internal avatar in the real Pine Pass sample must not exhaust IDs.
    let script = luma_engine::script::Script::with_scene(21)?;
    let packet = script.editor_first_packet()?;
    engine.render(&target.view, &packet, [0.; 4], 0.)?;
    let mut walk_doc = Session::default();
    walk_doc.bind(engine, "walk", &version, &dir, l)?;
    let key = walk_doc.spawn(engine, SpawnSpec::default_sphere([0., 1., 0.]), false)?;
    assert!(walk_doc.target(key).unwrap().0 <= 0xff_ffff);
    reloaded.sync(engine);
    assert!(reloaded.objects.iter().any(|o| o.id == u32::MAX));
    assert!(walk_doc.step(engine, false)?.is_none());

    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn local_lights_illuminate_dark_scene_and_persist_in_editor() -> Result<()> {
    use super::edit::{LightChange, LightSpec, Session};
    use luma_engine::{
        editor_scene::{Snapshot, revision},
        game::LightKind,
        game::{Commands, Object},
    };
    let dir = std::env::temp_dir().join(format!("luma-a1-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let source = std::fs::read("dist/game.js")?;
    let version = revision(&source);
    let mut target = support::Capture::new(640, 360)?;
    let setup = |target: &mut support::Capture| -> Result<()> {
        let mut cmd = Commands::default();
        cmd.reset();
        cmd.camera([0., 1.8, 6.2], [0., 0.8, 0.], 42.);
        // Night scene: zero sunlight so only local Point & Spot lights illuminate geometry.
        cmd.sun([0., -1., 0.], 0.);
        cmd.spawn(Object::ground().color([210, 210, 210]).surface(0., 0.7));
        cmd.spawn(
            Object::cube()
                .at([-1.4, 0.75, 0.])
                .size([1.5; 3])
                .color([235, 235, 235])
                .surface(0., 0.45),
        );
        cmd.spawn(
            Object::cube()
                .at([1.4, 0.75, 0.])
                .size([1.5; 3])
                .color([235, 235, 235])
                .surface(0., 0.45),
        );
        target.engine.apply_commands(&mut cmd)?;
        for _ in 0..8 {
            target.engine.render(&target.view, &[], [0.; 4], 1. / 60.)?;
        }
        Ok(())
    };
    setup(&mut target)?;
    let mean_box = |rgba: &[u8], x0: u32, x1: u32, y0: u32, y1: u32| -> [f64; 3] {
        let mut sum = [0.; 3];
        let mut n = 0.;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = ((y * 640 + x) * 4) as usize;
                sum[0] += f64::from(rgba[i]);
                sum[1] += f64::from(rgba[i + 1]);
                sum[2] += f64::from(rgba[i + 2]);
                n += 1.;
            }
        }
        [sum[0] / n, sum[1] / n, sum[2] / n]
    };
    let dark = target.read()?;
    let dark_left = mean_box(&dark, 175, 235, 165, 225);
    let dark_right = mean_box(&dark, 405, 465, 165, 225);
    assert!(
        dark_left[0].max(dark_left[1]).max(dark_left[2]) < 15.0
            && dark_right[0].max(dark_right[1]).max(dark_right[2]) < 15.0,
        "dark room baseline should be dark, got left={dark_left:?} right={dark_right:?}"
    );

    let mut doc = Session::default();
    let l = theme::Lang::Tr;
    doc.bind(&mut target.engine, "night_lights", &version, &dir, l)?;

    // Spawn a RED PointLight near the left cube (range 3.2m so it stays local to the left)
    // and a narrow BLUE SpotLight aimed strictly at the right cube.
    let mut red_point = LightSpec::default_point([-1.7, 1.8, 1.2]);
    red_point.color = [1.0, 0.02, 0.01];
    red_point.intensity = 10.0;
    red_point.range = 3.2;
    let p_id = doc.spawn_light(&mut target.engine, red_point)?;

    let mut blue_spot = LightSpec::default_spot([1.5, 3.0, 1.3]);
    blue_spot.direction = glam::Vec3::new(0., -2.2, -1.3).normalize().to_array();
    blue_spot.color = [0.02, 0.16, 1.0];
    blue_spot.intensity = 22.0;
    blue_spot.range = 8.0;
    blue_spot.angle = 20_f32.to_radians();
    blue_spot.penumbra = 0.35;
    let s_id = doc.spawn_light(&mut target.engine, blue_spot)?;

    for _ in 0..16 {
        target.engine.render(&target.view, &[], [0.; 4], 1. / 60.)?;
    }
    let lit = target.read()?;
    if let Some(out) = std::env::var_os("LUMA_A1_CAPTURE") {
        image::save_buffer(out, &lit, 640, 360, image::ColorType::Rgba8)?;
    }
    let lit_left = mean_box(&lit, 175, 235, 165, 225);
    let lit_right = mean_box(&lit, 405, 465, 165, 225);
    eprintln!(
        "A1 dark left={dark_left:.1?} right={dark_right:.1?} -> lit left={lit_left:.1?} right={lit_right:.1?}"
    );
    assert!(
        lit_left[0] > lit_left[2] + 40.0 && lit_left[0] > 60.0,
        "left cube should be brightly lit red by PointLight, got {lit_left:?}"
    );
    assert!(
        lit_right[2] > lit_right[0] + 40.0 && lit_right[2] > 60.0,
        "right cube should be brightly lit blue by SpotLight, got {lit_right:?}"
    );

    // Edit, duplicate, delete, undo/redo, save, and reload into a fresh scene.
    let mut edited = blue_spot;
    assert!(!edited.shadow);
    edited.intensity = 30.0;
    edited.shadow = true;
    doc.change_light(
        &mut target.engine,
        s_id,
        LightChange {
            spec: edited,
            finished: true,
        },
    )?;
    doc.step(&mut target.engine, false)?;
    assert!(!doc.light_target(s_id).unwrap().shadow);
    doc.step(&mut target.engine, true)?;
    assert!(doc.light_target(s_id).unwrap().shadow);
    let dup_id = doc.duplicate_light(&mut target.engine, p_id)?;
    doc.delete_light(&mut target.engine, dup_id)?;
    assert!(doc.light_target(dup_id).is_none());
    doc.step(&mut target.engine, false)?; // undo delete -> dup restored
    assert!(doc.light_target(dup_id).is_some());
    doc.step(&mut target.engine, true)?; // redo delete -> dup gone
    assert!(doc.light_target(dup_id).is_none());

    doc.save(l)?;
    assert!(!doc.dirty());
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(doc.path())?)?;
    assert_eq!(json["added_lights"].as_array().unwrap().len(), 2);

    drop(doc);
    setup(&mut target)?;
    let mut next = Session::default();
    next.bind(&mut target.engine, "night_lights", &version, &dir, l)?;
    let mut snap = Snapshot::default();
    snap.sync(&target.engine);
    assert_eq!(snap.lights.len(), 2);
    assert_eq!(snap.lights[0].spec.kind, LightKind::Point);
    assert_eq!(snap.lights[1].spec.kind, LightKind::Spot);
    assert!(!snap.lights[0].spec.shadow && snap.lights[1].spec.shadow);
    assert!(
        serde_json::to_value(snap.lights[0].spec)?
            .get("shadow")
            .is_none()
    );
    target.engine.render(&target.view, &[], [0.; 4], 1. / 60.)?;
    snap.sync(&target.engine);
    assert!(snap.lights[1].active);
    assert_eq!(
        (
            snap.lights[1].shadow_faces,
            snap.lights[1].shadow_faces_updated
        ),
        (1, 1)
    );
    target.engine.render(&target.view, &[], [0.; 4], 1. / 60.)?;
    snap.sync(&target.engine);
    assert_eq!(
        (
            snap.lights[1].shadow_faces,
            snap.lights[1].shadow_faces_updated
        ),
        (1, 0)
    );
    assert!((snap.lights[1].spec.intensity - 30.0).abs() < 1e-4);

    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn studio_shortcuts_distinguish_ansi_separators_and_text_focus() {
    use super::gizmo::Tool;
    use super::workspace::Page;
    use egui::Key;
    let mut ui = Fixture::new(2., 854.);
    ui.panel.tools.editing = true;
    let chord = |key, physical, modifiers| Event::Key {
        key,
        physical_key: Some(physical),
        pressed: true,
        repeat: false,
        modifiers,
    };
    ui.frame(vec![chord(
        Key::Exclamationmark,
        Key::Num1,
        Modifiers::SHIFT,
    )]);
    assert_eq!(ui.panel.tools.tool, Tool::Select);
    ui.frame(vec![chord(Key::Num3, Key::Num3, Modifiers::SHIFT)]);
    assert_eq!(ui.panel.tools.tool, Tool::Rotate);
    ui.frame(vec![chord(Key::X, Key::X, Modifiers::SHIFT)]);
    assert!(ui.panel.tools.local);
    ui.frame(vec![chord(Key::K, Key::K, Modifiers::COMMAND)]);
    assert!(ui.panel.space.open);
    ui.frame(vec![]);
    ui.frame(vec![Event::Text("izgara".into())]);
    assert_eq!(ui.panel.space.find, "izgara");
    ui.frame(vec![chord(Key::Num4, Key::Num4, Modifiers::SHIFT)]);
    assert_eq!(ui.panel.tools.tool, Tool::Rotate);
    // Click the second category, then turn on the actual move snap switch.
    ui.click(290., 260.);
    assert_eq!(ui.panel.space.page, Page::Snap);
    assert!(ui.panel.space.find.is_empty());
    ui.frame(vec![]);
    assert!(!ui.panel.space.prefs.snap.linear);
    ui.click(1008., 249.);
    assert!(ui.panel.space.prefs.snap.linear);
    ui.click(986., 690.);
    assert!(!ui.panel.space.open);
    ui.frame(vec![]);
    ui.frame(vec![chord(Key::Comma, Key::Comma, Modifiers::COMMAND)]);
    assert!(ui.panel.space.open);
    assert_eq!(ui.panel.space.page, Page::Snap);
}

#[test]
fn document_drop_events_use_the_project_browser() -> Result<()> {
    use luma_engine::editor_scene::SpawnKind;
    let dir = std::env::temp_dir().join(format!("luma-project-browser-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let dir = dir.canonicalize()?;
    std::fs::write(
        dir.join("Game.json"),
        r#"{"schema":1,"title":"Test","language":"ts","assets":[],"id":"test"}"#,
    )?;
    level::files::create(&dir, "main")?;
    let mut ui = Fixture::new(2., 854.);
    let mut level = level::Level::open(&dir, "main")?;
    level.source.models = vec!["assets/street.glb".into(), "assets/çoğalt.glb".into()];
    ui.panel.level = Some(Box::new(level));
    ui.panel.tools.editing = true;
    ui.panel.search();
    ui.frame(vec![]);
    assert!(ui.ctx.wants_keyboard_input());
    ui.frame(vec![Event::Text("cogalt".into())]);
    ui.frame(vec![]);
    let card = pos2(55., 716.);
    let drop = pos2(410., 315.);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for release in [pos2(512., 768.), drop] {
        ui.frame(vec![Event::PointerMoved(card), button(card, true)]);
        ui.frame(vec![Event::PointerMoved(card - vec2(0., 20.))]);
        ui.frame(vec![Event::PointerMoved(release)]);
        assert!(ui.panel.dragging_content());
        ui.frame(vec![button(release, false)]);
        assert!(!ui.panel.dragging_content());
        if release != drop {
            assert!(ui.panel.tools.spawn.is_none());
        }
    }
    let (kind, point) = ui
        .panel
        .tools
        .spawn
        .take()
        .ok_or("Missing project placement")?;
    assert_eq!(
        kind,
        content::PlaceKind::Object(SpawnKind::Model {
            path: "assets/çoğalt.glb".into()
        })
    );
    let [x, y] = point.unwrap();
    assert!((0.40..0.45).contains(&x) && (0.41..0.46).contains(&y));
    // The list shows the full path. Switching views must preserve both the
    // filter and the asset placed by a click, without moving the quick tools.
    ui.click(933., 693.);
    ui.frame(vec![]);
    ui.click(333., card.y);
    assert_eq!(ui.panel.tools.spawn.take(), Some((kind, None)));
    for (x, shape) in [(110., SpawnKind::Box), (182., SpawnKind::Sphere)] {
        ui.click(x, 666.);
        assert_eq!(
            ui.panel.tools.spawn.take(),
            Some((content::PlaceKind::Object(shape), None))
        );
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn transform_keys_stop_at_text_and_play_boundaries() {
    use egui::Key;
    use gizmo::Tool;
    let mut ui = Fixture::new(2., 854.);
    ui.panel.tools.editing = true;
    for (key, tool) in [
        (Key::W, Tool::Move),
        (Key::E, Tool::Rotate),
        (Key::R, Tool::Scale),
        (Key::Q, Tool::Select),
    ] {
        assert!(ui.key(key).is_none());
        assert_eq!(ui.panel.tools.tool, tool);
    }
    ui.panel.search();
    ui.frame(vec![]);
    assert!(ui.ctx.wants_keyboard_input());
    ui.key(Key::W);
    assert_eq!(ui.panel.tools.tool, Tool::Select);
    ui.key(Key::Escape);
    ui.panel.tools.editing = false;
    ui.key(Key::E);
    assert_eq!(ui.panel.tools.tool, Tool::Select);
}

#[test]
fn scene_picker_filters_project_keys_without_consuming_edits() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("luma-picker-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let dir = dir.canonicalize()?;
    std::fs::write(
        dir.join("Game.json"),
        r#"{"schema":1,"title":"Test","language":"ts","assets":[],"id":"test"}"#,
    )?;
    level::files::create(&dir, "main")?;
    level::files::create(&dir, "impact")?;
    let path = dir.join("scenes/main.luma.scene.json");
    let before = std::fs::read(&path)?;
    for scale in [1., 2.] {
        let mut ui = Fixture::new(scale, 640.);
        let mut level = level::Level::open(&dir, "main")?;
        level.current.doc.fog = Some(false);
        assert!(level.dirty());
        ui.panel.level = Some(Box::new(level));
        ui.panel.tools.editing = true;
        ui.frame(vec![]);
        let open = |ui: &mut Fixture| {
            assert_eq!(ui.click(79., 56.), None);
            ui.frame(vec![]);
            ui.frame(vec![]);
            assert!(ui.panel.modal());
        };
        open(&mut ui);
        ui.frame(vec![Event::Text("no-such-scene".into())]);
        assert_eq!(ui.key(egui::Key::Enter), None);
        assert!(ui.panel.modal());
        ui.key(egui::Key::Escape);
        assert!(!ui.panel.modal());
        open(&mut ui);
        // Selecting the open document must not reload it.
        assert_eq!(ui.key(egui::Key::Enter), None);
        assert!(!ui.panel.modal());
        open(&mut ui);
        ui.frame(vec![Event::Text("IMPA".into())]);
        assert_eq!(ui.key(egui::Key::Enter), Some(Action::OpenDocument));
        let level = ui.panel.level.as_mut().unwrap();
        assert_eq!(level.switch.take().as_deref(), Some("impact"));
        assert!(level.dirty());
        assert_eq!(level.source.key, "main");
        assert_eq!(std::fs::read(&path)?, before);
        open(&mut ui);
        ui.key(egui::Key::ArrowDown);
        assert_eq!(ui.key(egui::Key::Enter), Some(Action::OpenDocument));
        assert_eq!(
            ui.panel.level.as_mut().unwrap().switch.take().as_deref(),
            Some("impact")
        );
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}
