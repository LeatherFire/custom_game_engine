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
        assert_eq!(ui.click(600., 56.), Some(Action::Pause));
        assert_eq!(ui.click(692., 56.), Some(Action::Restart));
        assert_eq!(ui.click(1255., 56.), Some(Action::Hide));
    }
}

#[test]
fn menus_and_language_work_at_small_height() {
    let mut ui = Fixture::new(2., 380.);
    ui.click(1244., 17.);
    assert_eq!(ui.panel.layout.lang, theme::Lang::En);
    ui.click(136., 17.);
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
fn menu_can_reopen_switch_and_run_a_command() {
    let mut ui = Fixture::new(2., 854.);
    for _ in 0..2 {
        ui.click(136., 17.);
        ui.frame(vec![]);
        assert!(ui.panel.modal());
        assert_eq!(ui.click(160., 77.), Some(Action::Restart));
        assert!(!ui.panel.modal());
        ui.frame(vec![]);
    }
    ui.click(136., 17.);
    ui.frame(vec![]);
    ui.click(205., 17.);
    ui.frame(vec![]);
    assert!(ui.panel.modal());
    assert_eq!(ui.click(235., 50.), Some(Action::Hide));
    assert!(!ui.panel.modal());
}
