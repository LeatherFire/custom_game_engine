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
                    ..Default::default()
                },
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

#[allow(dead_code)]
#[path = "../../examples/support/mod.rs"]
mod support;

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
        let mut preview = Preview::new(&target.engine, 0, false)?;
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
        let mut preview = Preview::new(&target.engine, slot, false)?;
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
