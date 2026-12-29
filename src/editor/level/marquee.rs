//! UI12 · Çerçeve ve yalıtma yalnızca proje görünümünde yaşar.
use crate::editor::{
    theme::{BLUE, HOVER, Lang, MUTED, TEXT, WARM, bold},
    workspace::plate,
};
use egui::{
    Align2, Color32 as Color, CursorIcon, Event, Modifiers, Painter, PointerButton, Pos2, Rect,
    Sense, Shape, StrokeKind, Ui, vec2,
};

#[derive(Default)]
pub(in crate::editor) struct Marquee {
    pub(in crate::editor) armed: bool,
    pub(in crate::editor) through: bool,
    pub(in crate::editor) toggle_isolation: bool,
    pub(in crate::editor) request: Option<([f32; 4], Modifiers)>,
    drag: Option<(Pos2, Modifiers, Rect)>,
}

impl Marquee {
    pub(in crate::editor) fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub(in crate::editor) fn cancel(&mut self) {
        self.armed = false;
        self.drag = None;
        self.request = None;
        self.toggle_isolation = false;
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::editor) fn show(
        &mut self,
        ui: &mut Ui,
        view: Rect,
        l: Lang,
        zones: &mut Vec<Rect>,
        selected: usize,
        isolated: bool,
        sharing: bool,
    ) {
        if !ui.is_enabled() || !view.is_positive() || !view.is_finite() {
            self.cancel();
            return;
        }
        if let Some([frame, depth, isolate]) = controls(view, zones) {
            zones.extend([frame, depth, isolate]);
            let p = ui.painter();
            plate(p, frame.union(depth));
            p.vline(
                depth.left(),
                depth.top() + 6. ..=depth.bottom() - 6.,
                (1., Color::from_white_alpha(44)),
            );
            plate(p, isolate);
            let select = Button {
                icon: Icon::Frame,
                label: l.t("Çerçeve", "Box select"),
                hint: l.t(
                    "Çerçeveyle seç · B\nSeçmek istediğin nesneleri tamamen içine alan bir çerçeve çiz.\n⌘ ekle veya çıkar · Shift ekle · Esc iptal",
                    "Box select · B\nDrag to fully enclose the objects you want to select.\n⌘ toggle · Shift add · Esc cancel",
                ),
                active: self.armed,
                enabled: true,
            };
            let layers = Button {
                icon: Icon::Layers,
                label: if self.through {
                    l.t("Arkadakiler dahil", "Select through")
                } else {
                    l.t("Yalnız görünür", "Visible only")
                },
                hint: if self.through {
                    l.t(
                        "Çerçeve arkada kalan nesneleri de seçer. Yalnızca görünenleri seçmek için tıkla.",
                        "The box includes occluded objects. Click to select only visible objects.",
                    )
                } else {
                    l.t(
                        "Çerçeve yalnızca görünen nesneleri seçer. Arkadakileri de seçmek için tıkla.",
                        "The box selects only visible objects. Click to include occluded objects.",
                    )
                },
                active: self.through,
                enabled: true,
            };
            let visibility = Button {
                icon: Icon::Isolate,
                label: if isolated {
                    l.t("Tümünü göster", "Show all")
                } else {
                    l.t("Seçimi yalıt", "Isolate")
                },
                hint: if isolated {
                    l.t(
                        "Yalıtmayı bitir ve tümünü göster · I",
                        "Exit isolation and show all · I",
                    )
                } else if sharing {
                    l.t(
                        "MCP paylaşımı sırasında yalıtma kapalı",
                        "Isolation is unavailable during MCP sharing",
                    )
                } else if selected == 0 {
                    l.t(
                        "Yalıtmak için önce bir nesne seç · I",
                        "Select an object to isolate · I",
                    )
                } else {
                    l.t(
                        "Geçici olarak yalnızca seçimi göster · I",
                        "Temporarily show only the selection · I",
                    )
                },
                active: isolated,
                enabled: isolated || (!sharing && selected != 0),
            };
            if select.show(ui, frame) {
                if self.armed {
                    self.cancel();
                } else {
                    self.armed = true;
                }
            }
            if layers.show(ui, depth) && !self.dragging() {
                self.through = !self.through;
            }
            if visibility.show(ui, isolate) {
                self.cancel();
                self.toggle_isolation = true;
            }
        }
        if self.armed {
            self.track(ui, view, zones);
        }
    }

    fn track(&mut self, ui: &Ui, view: Rect, zones: &[Rect]) {
        // İki olay aynı kareye sığabilir. Son imleç ve tuş durumu, basma veya
        // bırakma anındaki konum ve değiştiricilerden farklı olabilir.
        let (press, release, pointer, down) = ui.input(|i| {
            let mut press = None;
            let mut release = None;
            for event in &i.events {
                if let Event::PointerButton {
                    button: PointerButton::Primary,
                    pos,
                    pressed,
                    modifiers,
                } = *event
                {
                    if pressed {
                        press = Some((pos, modifiers));
                    } else {
                        release = Some(pos);
                        break;
                    }
                }
            }
            (
                press,
                release,
                i.pointer.hover_pos(),
                i.pointer.primary_down(),
            )
        });
        let layer = ui.layer_id();
        if egui::Popup::is_any_open(ui.ctx()) || !ui.memory(|m| m.allows_interaction(layer)) {
            if self.dragging() {
                self.cancel();
            }
            return;
        }
        let free = |p| {
            view.contains(p)
                && !zones.iter().any(|r| r.contains(p))
                && ui.ctx().layer_id_at(p).is_none_or(|id| id == layer)
        };
        if let Some((start, modifiers)) = press
            && free(start)
            && !ui.ctx().is_using_pointer()
        {
            self.drag = Some((start, modifiers, view));
        }
        let Some((start, modifiers, original)) = self.drag else {
            if pointer.is_some_and(free) {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            }
            return;
        };
        let Some(end) = release
            .or(pointer.filter(|_| down))
            .filter(|p| p.is_finite() && view == original)
        else {
            self.cancel();
            return;
        };
        let end = view.clamp(end);
        let short = start.distance(end) < 4.;
        let rect = Rect::from_two_pos(start, if short { start } else { end });
        if release.is_some() {
            let min = (rect.min - view.min) / view.size();
            let max = (rect.max - view.min) / view.size();
            self.request = Some(([min.x, min.y, max.x, max.y], modifiers));
            self.drag = None;
            self.armed = false;
            return;
        }
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        if !short {
            let p = ui.painter().with_clip_rect(view);
            p.rect_filled(rect, 0, BLUE.gamma_multiply(0.16));
            p.rect_stroke(
                rect,
                0,
                (3., Color::from_black_alpha(140)),
                StrokeKind::Middle,
            );
            p.rect_stroke(rect, 0, (1.5, BLUE), StrokeKind::Middle);
        }
    }
}

// Kamera ve çarpışma araçlarının gerçek konumlarını izle. Pusulanın uçları
// bakışa göre hareket eder, bu yüzden sağda tüm daire için yer bırak.
fn controls(view: Rect, zones: &[Rect]) -> Option<[Rect; 3]> {
    let right = view.right()
        - if view.width() > 280. && view.height() > 152. {
            99.
        } else {
            12.
        };
    let full = [92., 136., 124.];
    for (y, [a, b, c]) in [
        (12., full),
        (46., full),
        (46., [32., 32., 124.]),
        (46., [32.; 3]),
    ] {
        let top = view.top() + y;
        let left = zones
            .iter()
            .filter(|r| r.bottom() >= top && r.top() < top + 28. && r.left() < right)
            .fold(view.left() + 12., |x, r| x.max(r.right() + 7.));
        if left + a + b + 7. + c <= right && top + 28. <= view.bottom() {
            let at = |x, w| Rect::from_min_size(egui::pos2(left + x, top), vec2(w, 28.));
            return Some([at(0., a), at(a, b), at(a + b + 7., c)]);
        }
    }
    None
}

#[derive(Clone, Copy, Hash)]
enum Icon {
    Frame,
    Layers,
    Isolate,
}

struct Button<'a> {
    icon: Icon,
    label: &'a str,
    hint: &'a str,
    active: bool,
    enabled: bool,
}

impl Button<'_> {
    fn show(&self, ui: &Ui, rect: Rect) -> bool {
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let r = ui.interact(rect, ui.id().with(("marquee", self.icon)), sense);
        r.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Button,
                self.enabled,
                self.active,
                self.label,
            )
        });
        let p = ui.painter();
        let exit = self.active && matches!(self.icon, Icon::Isolate);
        let color = if !self.enabled {
            MUTED
        } else if exit {
            WARM
        } else if self.active || r.has_focus() {
            BLUE
        } else {
            TEXT
        };
        if self.enabled && (self.active || r.hovered()) {
            let background = if exit {
                Color::from_rgb(86, 59, 32)
            } else if self.active {
                Color::from_rgb(35, 71, 112)
            } else {
                HOVER
            };
            p.rect_filled(rect.shrink(2.), 4, background);
        }
        if r.has_focus() {
            p.rect_stroke(rect, 5, (1., color), StrokeKind::Inside);
        }
        let center = if rect.width() > 32. {
            let text = p.layout_no_wrap(self.label.into(), bold(11.5), color);
            let center = rect.center() - vec2((text.size().x + 7.) * 0.5, 0.);
            p.galley(
                Align2::LEFT_CENTER
                    .anchor_size(center + vec2(14., 0.), text.size())
                    .min,
                text,
                color,
            );
            center
        } else {
            rect.center()
        };
        self.icon.paint(p, center, color, self.active);
        if self.enabled && r.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        r.on_hover_text(self.hint).clicked() && self.enabled
    }
}

impl Icon {
    fn paint(self, p: &Painter, c: Pos2, color: Color, active: bool) {
        let pt = |x, y| c + vec2(x, y);
        let pen = (1.35, color);
        match self {
            Self::Frame => {
                for s in [-1., 1.] {
                    for d in [-6., -1.5, 3.] {
                        p.line_segment([pt(d, s * 6.), pt(d + 3., s * 6.)], pen);
                        p.line_segment([pt(s * 6., d), pt(s * 6., d + 3.)], pen);
                    }
                }
            }
            Self::Layers => {
                p.add(Shape::closed_line(
                    vec![pt(-8., -3.), pt(0., -7.), pt(8., -3.), pt(0., 1.)],
                    pen,
                ));
                for y in [1., 5.] {
                    if active || y == 1. {
                        p.add(Shape::line(
                            vec![pt(-7., y), pt(0., y + 3.5), pt(7., y)],
                            pen,
                        ));
                    }
                }
            }
            Self::Isolate if active => {
                p.circle_stroke(c, 7., pen);
                for s in [-1., 1.] {
                    p.line_segment([pt(-3., s * 3.), pt(3., -s * 3.)], pen);
                }
            }
            Self::Isolate => {
                p.add(Shape::closed_line(
                    vec![
                        pt(-8., 0.),
                        pt(-5., -3.5),
                        pt(-2., -5.),
                        pt(2., -5.),
                        pt(5., -3.5),
                        pt(8., 0.),
                        pt(5., 3.5),
                        pt(2., 5.),
                        pt(-2., 5.),
                        pt(-5., 3.5),
                    ],
                    pen,
                ));
                p.circle_filled(c, 2.6, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput, pos2};

    fn button(pos: Pos2, pressed: bool, modifiers: Modifiers) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        }
    }

    fn viewport() -> Rect {
        Rect::from_min_size(pos2(80., 75.), vec2(960., 480.))
    }

    fn frame(
        ctx: &Context,
        area: &mut Marquee,
        events: Vec<Event>,
        (selected, isolated, sharing): (usize, bool, bool),
    ) -> [Rect; 3] {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.))),
            events,
            ..Default::default()
        };
        let view = viewport();
        let prior = Rect::from_min_size(view.min + vec2(12., 12.), vec2(478., 28.));
        let mut zones = vec![];
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    zones = vec![prior];
                    area.show(ui, view, Lang::Tr, &mut zones, selected, isolated, sharing);
                });
        });
        zones[1..].try_into().unwrap()
    }

    #[test]
    fn reverse_drag_uses_press_modifiers_and_clamps_at_the_panel() {
        let ctx = Context::default();
        crate::editor::theme::setup(&ctx);
        let mut area = Marquee::default();
        let state = (1, false, false);
        let view = viewport();
        let start = view.min + 0.75 * view.size();
        let end = view.min - vec2(22., 30.);
        let [_, depth, _] = frame(&ctx, &mut area, vec![], state);
        area.armed = true;
        for pos in [view.min + vec2(36., 21.), depth.center(), end] {
            frame(
                &ctx,
                &mut area,
                vec![button(pos, true, Modifiers::NONE)],
                state,
            );
            assert!(!area.dragging());
            frame(
                &ctx,
                &mut area,
                vec![button(pos, false, Modifiers::NONE)],
                state,
            );
            assert!(area.armed && area.request.is_none());
        }
        frame(
            &ctx,
            &mut area,
            vec![button(start, true, Modifiers::COMMAND)],
            state,
        );
        assert!(area.dragging());
        frame(&ctx, &mut area, vec![Event::PointerMoved(end)], state);
        assert!(area.dragging() && area.request.is_none());
        frame(
            &ctx,
            &mut area,
            vec![
                button(end, false, Modifiers::SHIFT),
                Event::PointerMoved(start),
            ],
            state,
        );
        assert_eq!(
            area.request,
            Some(([0., 0., 0.75, 0.75], Modifiers::COMMAND))
        );
        assert!(!area.dragging() && !area.armed);
    }

    #[test]
    fn quick_click_and_cancellation_are_one_shot() {
        let ctx = Context::default();
        crate::editor::theme::setup(&ctx);
        let pos = viewport().center();
        let state = (0, false, false);
        let mut area = Marquee {
            armed: true,
            through: true,
            ..Default::default()
        };
        let press = button(pos, true, Modifiers::SHIFT);
        let release = button(pos + vec2(1., 2.), false, Modifiers::NONE);
        frame(&ctx, &mut area, vec![press.clone(), release.clone()], state);
        assert_eq!(area.request, Some(([0.5; 4], Modifiers::SHIFT)));
        area.cancel();
        assert!(area.through && area.request.is_none());
        area.armed = true;
        frame(&ctx, &mut area, vec![press], state);
        assert!(area.dragging());
        area.cancel();
        frame(&ctx, &mut area, vec![release], state);
        assert!(!area.dragging() && !area.armed && area.request.is_none());
    }

    #[test]
    fn popup_blocks_a_new_drag_and_lost_pointer_cancels_an_active_drag() {
        let ctx = Context::default();
        crate::editor::theme::setup(&ctx);
        let mut area = Marquee {
            armed: true,
            ..Default::default()
        };
        let pos = viewport().center();
        let state = (1, false, false);
        let press = button(pos, true, Modifiers::NONE);
        frame(&ctx, &mut area, vec![], state);
        egui::Popup::open_id(&ctx, "menu".into());
        frame(&ctx, &mut area, vec![press.clone()], state);
        assert!(area.armed && !area.dragging());
        egui::Popup::close_all(&ctx);
        let release = button(pos, false, Modifiers::NONE);
        frame(&ctx, &mut area, vec![release], state);
        assert!(area.request.is_none());
        frame(&ctx, &mut area, vec![press], state);
        assert!(area.dragging());
        frame(&ctx, &mut area, vec![Event::PointerGone], state);
        assert!(!area.armed && !area.dragging() && area.request.is_none());
    }

    #[test]
    fn toolbar_skips_empty_and_shared_selection_but_allows_exit() {
        let ctx = Context::default();
        crate::editor::theme::setup(&ctx);
        let mut area = Marquee::default();
        let click = |area: &mut Marquee, index: usize, state| {
            let pos = frame(&ctx, area, vec![], state)[index].center();
            for down in [true, false] {
                frame(
                    &ctx,
                    area,
                    vec![Event::PointerMoved(pos), button(pos, down, Modifiers::NONE)],
                    state,
                );
            }
        };
        click(&mut area, 0, (0, false, false));
        click(&mut area, 1, (0, false, false));
        assert!(area.armed && area.through && !area.dragging());
        click(&mut area, 2, (0, false, false));
        click(&mut area, 2, (2, false, true));
        assert!(!area.toggle_isolation);
        click(&mut area, 2, (2, false, false));
        assert!(area.toggle_isolation && !area.armed && area.request.is_none());
        area.toggle_isolation = false;
        click(&mut area, 2, (0, true, false));
        assert!(area.toggle_isolation);
    }

    #[test]
    fn both_languages_fit_with_visible_and_through_selection() {
        let ctx = Context::default();
        crate::editor::theme::setup(&ctx);
        let mut area = Marquee::default();
        for (lang, active) in [
            (Lang::Tr, false),
            (Lang::Tr, true),
            (Lang::En, false),
            (Lang::En, true),
        ] {
            area.through = active;
            let mut zones = vec![];
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    zones.clear();
                    area.show(ui, viewport(), lang, &mut zones, 2, active, false);
                });
            });
            let mut labels = output.shapes.iter().filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.visual_bounding_rect()),
                _ => None,
            });
            for slot in zones {
                assert!(slot.shrink(3.).contains_rect(labels.next().unwrap()));
            }
        }
    }

    #[test]
    fn controls_fit_beside_existing_buttons_and_clear_the_compass() {
        for (width, x, y, w) in [
            (200., 116., 12., 32.),
            (281., 116., 12., 32.),
            (383., 12., 46., 32.),
            (465., 332., 12., 32.),
            (523., 387., 12., 32.),
            (600., 387., 12., 103.),
            (960., 387., 12., 103.),
        ] {
            let view = Rect::from_min_size(pos2(250., 78.), vec2(width, 300.));
            let collision = Rect::from_min_size(view.min + vec2(x, y), vec2(w, 28.));
            let compass =
                Rect::from_center_size(view.right_top() + vec2(-53., 51.), vec2(78., 78.));
            let slots = controls(view, &[collision]).unwrap();
            for rect in slots {
                assert!(rect.width() >= 32. && rect.height() >= 28.);
                assert!(view.contains_rect(rect) && !collision.intersects(rect));
                assert!(width <= 280. || !compass.intersects(rect));
            }
            if width == 960. {
                assert_eq!(slots[0].left_top(), collision.right_top() + vec2(7., 0.));
            }
        }
    }
}
