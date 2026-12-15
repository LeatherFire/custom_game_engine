//! Run the real egui layout and input logic without a window or GPU.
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
        fixture
    }
    fn frame(&mut self, events: Vec<Event>) -> Option<Action> {
        let mut input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1216., self.height))),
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
                    scene: 0,
                    movement: false,
                    wind: true,
                    fog: false,
                    clouds: true,
                    size: [1920, 1160],
                },
            );
            assert_eq!(ctx.available_rect().right(), 960.);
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
}

#[test]
fn native_panel_keeps_the_full_scene_at_both_densities() {
    assert_eq!(viewport_width(2432, 2., true), 1920);
    assert_eq!(viewport_width(1216, 1., true), 960);
    assert_eq!(viewport_width(2432, 2., false), 2432);
    assert_eq!(viewport_width(1, 2., true), 1);
    for scale in [1., 2.] {
        let mut ui = Fixture::new(scale, 580.);
        assert_eq!(ui.click(500., 190.), None);
        assert_eq!(
            ui.click(1160., 78.),
            Some(Action::Select(crate::native::SCENES.len()))
        );
        assert_eq!(ui.click(1192., 78.), Some(Action::Select(1)));
        assert_eq!(ui.click(1070., 276.), Some(Action::Reset));
        assert_eq!(ui.click(1184., 369.), Some(Action::Wind));
        assert_eq!(ui.click(1184., 405.), Some(Action::Fog));
        assert_eq!(ui.click(1184., 441.), Some(Action::Clouds));
        assert_eq!(ui.click(1192., 28.), Some(Action::Hide));
    }
}

#[test]
fn gallery_selects_a_scene_in_a_short_window() {
    let mut ui = Fixture::new(2., 380.);
    assert_eq!(ui.click(1060., 144.), None);
    assert!(ui.panel.gallery);
    ui.frame(vec![]);
    assert_eq!(ui.click(1050., 250.), Some(Action::Select(3)));
    assert!(!ui.panel.gallery);
}

#[test]
fn keyboard_focus_and_activation_work_without_a_pointer() {
    let mut ui = Fixture::new(1., 580.);
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    ui.frame(vec![key(egui::Key::Tab)]);
    ui.frame(vec![]);
    assert!(ui.ctx.wants_keyboard_input());
    assert_eq!(ui.frame(vec![key(egui::Key::Enter)]), Some(Action::Hide));
}
