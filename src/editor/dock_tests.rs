//! Gerçek egui geçişleri. Pencere, GPU veya kullanıcının ayar klasörü gerekmez.
use super::*;
use egui::{CentralPanel, Context, Event, Frame, Modifiers, PointerButton, RawInput};
use std::fs;

struct Fixture {
    ctx: Context,
    layout: Layout,
    drag: Drag,
    screen: Rect,
    scale: f32,
}

impl Fixture {
    fn new(scale: f32) -> Self {
        let ctx = Context::default();
        setup(&ctx);
        let mut fixture = Self {
            ctx,
            layout: Layout::default(),
            drag: Drag::default(),
            screen: Rect::from_min_size(Pos2::ZERO, vec2(1280., 854.)),
            scale,
        };
        fixture.frame(vec![]);
        fixture
    }

    fn frame(&mut self, events: Vec<Event>) {
        let mut input = RawInput {
            events,
            screen_rect: Some(self.screen),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(self.scale);
        let geometry = self.layout.geometry(self.screen);
        let out = self.ctx.run(input, |ctx| {
            CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                self.layout
                    .panels(ui, geometry, &mut self.drag, |_, child| {
                        assert!(child.clip_rect().is_positive());
                    });
            });
        });
        assert_eq!(out.pixels_per_point, self.scale);
        assert!(self.layout.valid());
    }

    fn button(&mut self, pos: Pos2, pressed: bool) {
        self.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            },
        ]);
    }

    fn click(&mut self, pos: Pos2) {
        self.button(pos, true);
        self.button(pos, false);
        self.frame(vec![]);
    }

    fn drag_to(&mut self, start: Pos2, end: Pos2) {
        let before = self.layout.clone();
        self.button(start, true);
        self.frame(vec![Event::PointerMoved(start.lerp(end, 0.5))]);
        self.frame(vec![Event::PointerMoved(end)]);
        // Sürükleme sırasında yalnız yerleşim önizlemesi değişmeli.
        assert_eq!(self.layout, before);
    }

    fn drop_at(&mut self, pos: Pos2) {
        self.button(pos, false);
        assert!(!self.drag.active());
        self.frame(vec![]);
    }

    fn group(&self, index: usize) -> Rect {
        self.layout.geometry(self.screen).groups[index].unwrap()
    }
}

#[test]
fn drag_tree_across_the_view_and_restore_the_split() {
    for scale in [1., 2.] {
        let mut ui = Fixture::new(scale);
        let tab = vec2(26., HEADER * 0.5);
        let left = pos2(12., 290.);
        ui.drag_to(ui.group(RIGHT).min + tab, left);
        assert_eq!(ui.drag.tab, Some(Tab::Tree));
        ui.drop_at(left);
        assert_eq!(ui.layout.group(Tab::Tree), Some(LEFT));
        assert!(ui.layout.current(Tab::Tree));
        assert_eq!(ui.group(LOWER).top(), TOP);
        assert_eq!(ui.layout.physical(2560, 1708, 2.), [536, 156, 1384, 1080]);

        // Üst yarıya bırakırken sağdaki tek paneli yeniden ikiye böl.
        let right = ui.group(LOWER).center_top() + vec2(0., 70.);
        ui.drag_to(ui.group(LEFT).min + tab, right);
        ui.drop_at(right);
        assert_eq!(ui.layout, Layout::default());
    }
}

#[test]
fn dropping_in_the_middle_or_cancelling_keeps_the_tab() {
    let mut ui = Fixture::new(1.5);
    let start = ui.group(BOTTOM).min + vec2(24., HEADER * 0.5);
    let middle = ui.layout.geometry(ui.screen).view.center();
    ui.drag_to(start, middle);
    assert!(ui.drag.active());
    ui.drop_at(middle);
    assert_eq!(ui.layout, Layout::default());
    let left = pos2(12., 240.);
    ui.drag_to(start, left);
    assert_eq!(ui.drag.tab, Some(Tab::Content));
    ui.drag.cancel();
    ui.drop_at(left);
    assert_eq!(ui.layout, Layout::default());
    assert!(target(ui.layout.geometry(ui.screen), pos2(8., 10.)).is_none());
}

#[test]
fn divider_changes_commit_on_release_and_preserve_other_dimensions() {
    let mut ui = Fixture::new(2.);
    let side = ui.group(RIGHT).left_center();
    let end = side - vec2(66., 0.);
    ui.drag_to(side, end);
    assert!(!ui.drag.active());
    ui.drop_at(end);
    assert_eq!(ui.group(RIGHT).width(), SIDE + 66.);

    let bottom = ui.group(BOTTOM).center_top();
    let end = bottom - vec2(0., 48.);
    ui.drag_to(bottom, end);
    ui.drop_at(end);
    assert_eq!(ui.group(BOTTOM).height(), TRAY + 48.);
    let view = ui.layout.physical(2560, 1708, 2.);
    assert_eq!(view, [0, 156, 1788, 984]);

    let split = ui.group(LOWER).center_top();
    let end = split + vec2(0., 54.);
    ui.drag_to(split, end);
    ui.drop_at(end);
    assert_eq!(ui.group(RIGHT).bottom(), end.y);
    assert_eq!(ui.group(LOWER).top(), end.y);
    assert_eq!(ui.layout.physical(2560, 1708, 2.), view);
}

#[test]
fn close_reopen_and_reset_keep_the_language_and_unique_tab_ids() {
    let mut ui = Fixture::new(1.);
    for lang in [Lang::Tr, Lang::En] {
        ui.layout.lang = lang;
        ui.frame(vec![]);
        let bar = ui.group(BOTTOM);
        ui.click(bar.min + vec2(120., HEADER * 0.5));
        assert!(ui.layout.current(Tab::Log));
        ui.click(bar.right_top() + vec2(-14., HEADER * 0.5));
        assert_eq!(ui.layout.group(Tab::Log), None);
        assert!(ui.layout.current(Tab::Content));
        ui.layout.open(Tab::Log);
        ui.layout.open(Tab::Log);
        assert!(ui.layout.current(Tab::Log));
        assert!(ui.layout.valid());
        ui.layout.reset();
        assert_eq!(ui.layout.lang, lang);
        assert!(ui.layout.current(Tab::Content));
    }
    assert_eq!(Tab::Tree.name(Lang::Tr), "Sahne ağacı");
    assert_eq!(Tab::Tree.name(Lang::En), "Outliner");
    for tab in Tab::ALL {
        assert_ne!(tab.name(Lang::Tr), tab.name(Lang::En));
        ui.layout.close(tab);
    }
    let geometry = ui.layout.geometry(ui.screen);
    assert_eq!(geometry.view, geometry.body);
    assert!(ui.layout.valid());
    for tab in Tab::ALL {
        ui.layout.open(tab);
        assert_eq!(ui.layout.group(tab), Some(tab.home()));
    }
    assert!(ui.layout.valid());
}

#[test]
fn saved_layout_checks_membership_uniqueness_and_numeric_limits() {
    let mut layout = Layout {
        lang: Lang::En,
        ..Layout::default()
    };
    layout.place(Tab::Stats, LEFT);
    layout.close(Tab::World);
    layout.right = 384.;
    let encoded = serde_json::to_vec_pretty(&layout).unwrap();
    let decoded: Layout = serde_json::from_slice(&encoded).unwrap();
    assert!(decoded.valid());
    assert_eq!(decoded, layout);
    assert!(serde_json::from_slice::<Layout>(&encoded[..encoded.len() / 2]).is_err());

    let mut invalid = layout.clone();
    invalid.groups[BOTTOM].push(Tab::Stats);
    assert!(!invalid.valid());
    invalid = layout.clone();
    invalid.active[LOWER] = Some(Tab::Tree);
    assert!(!invalid.valid());
    invalid.active[LOWER] = None;
    assert!(!invalid.valid());
    for value in [f32::NAN, f32::INFINITY, -1., 4097.] {
        assert!(
            !Layout {
                left: value,
                ..layout.clone()
            }
            .valid()
        );
        assert!(
            !Layout {
                right: value,
                ..layout.clone()
            }
            .valid()
        );
        assert!(
            !Layout {
                bottom: value,
                ..layout.clone()
            }
            .valid()
        );
        assert!(
            !Layout {
                split: value,
                ..layout.clone()
            }
            .valid()
        );
    }
}

#[test]
fn scale_and_narrow_windows_reserve_exactly_one_scene_rectangle() {
    let mut layout = Layout::default();
    assert_eq!(layout.physical(1280, 854, 1.), [0, 78, 960, 540]);
    assert_eq!(layout.physical(1920, 1281, 1.5), [0, 117, 1440, 810]);
    assert_eq!(layout.physical(2560, 1708, 2.), [0, 156, 1920, 1080]);
    assert_eq!(layout.physical(0, 0, 2.), [0, 0, 1, 1]);
    assert_eq!(layout.physical(320, 380, 2.), [0, 0, 320, 380]);
    layout.place(Tab::World, LEFT);
    layout.left = 2000.;
    layout.right = 3200.;
    layout.bottom = 1800.;
    let g = layout.geometry(Rect::from_min_size(Pos2::ZERO, vec2(640., 380.)));
    assert!(g.view.width() >= 200. && g.view.height() >= 148.);
    let mut parts = vec![g.view];
    for area in g.groups {
        let rect = area.unwrap();
        assert!(g.body.contains_rect(rect) && rect.is_positive());
        assert!(parts.iter().all(|r| !rect.intersect(*r).is_positive()));
        parts.push(rect);
    }
    assert_eq!(parts.iter().map(|r| r.area()).sum::<f32>(), g.body.area());
}

#[test]
fn reopen_layout_and_recover_from_a_corrupt_file() {
    let dir = std::env::temp_dir().join(format!("luma-layout-{}", std::process::id()));
    let file = dir.join("layout-v1.json");
    let mut saved = Layout {
        lang: Lang::En,
        ..Default::default()
    };
    saved.place(Tab::Tree, LEFT);
    saved.open(Tab::World);
    saved.close(Tab::Content);
    saved.save_to(&file).unwrap();
    assert_eq!(Layout::load_from(&file), saved);
    saved.reset();
    assert_eq!(saved.lang, Lang::En);
    saved.save_to(&file).unwrap();
    assert_eq!(Layout::load_from(&file), saved);
    fs::write(&file, b"{").unwrap();
    assert_eq!(Layout::load_from(&file), Layout::default());
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}
