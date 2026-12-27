//! The checkbox requests shadows. The atlas meter reports the last actual draw.
use super::super::theme::{GREEN, WARM};
use super::*;

pub(super) fn toggle(ui: &mut Ui, lang: Lang, identity: (u64, u32), spec: &mut LightSpec) -> bool {
    let area = property(ui, lang.t("Gölge", "Shadow"));
    if area.width() < 34. {
        return false;
    }
    let label = lang.t("Gölge üret", "Cast shadows");
    let mut response=ui.interact(area,ui.id().with(("light-shadow",identity)),Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(lang.t(
            "Spot ışığı 1 yüz, nokta ışığı 6 yüz kullanır. Yer kalmazsa ışık gölgesiz çizilir.",
            "A spot uses one face, a point light uses six. A light that does not fit still illuminates the scene."
        ));
    let changed = response.clicked();
    if changed {
        spec.shadow = !spec.shadow;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, spec.shadow, label)
    });
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    let p = ui.painter();
    p.rect_filled(area, 3, if response.hovered() { HOVER } else { FIELD });
    if response.has_focus() {
        p.rect_stroke(area, 3, Stroke::new(1., BLUE), StrokeKind::Inside);
    }
    let at = area.left_center();
    let rail = Rect::from_center_size(at + vec2(18., 0.), vec2(24., 13.));
    p.rect_filled(rail, 7, if spec.shadow { BLUE } else { LINE });
    p.circle_filled(
        at + vec2(if spec.shadow { 23.5 } else { 12.5 }, 0.),
        4.6,
        if spec.shadow { BG } else { TEXT },
    );
    if area.width() > 45. {
        caption(
            ui,
            Rect::from_min_max(area.min + vec2(36., 0.), area.max),
            label,
            FontId::proportional(12.),
            TEXT,
        );
    }
    changed
}

pub(super) fn atlas_usage(ui: &mut Ui, lang: Lang, scene: &Snapshot) {
    let field = property(ui, lang.t("Atlas", "Atlas"));
    if field.width() < 10. {
        return;
    }
    let mut used = 0;
    let mut failed = 0;
    for l in &scene.lights {
        used += l.shadow_faces as usize;
        if l.spec.shadow && l.active && l.shadow_faces == 0 {
            failed += 1
        }
    }
    let p = ui.painter();
    p.rect_filled(field, 3, FIELD);
    let label = format!("{used}/{SHADOW_FACE_LIMIT} {}", lang.t("yüz", "faces"));
    caption(
        ui,
        field.shrink2(vec2(7., 0.)),
        &label,
        FontId::proportional(12.),
        if failed > 0 { WARM } else { TEXT },
    );
    let width = (field.width() - 89.) / SHADOW_FACE_LIMIT as f32;
    if width >= 2. {
        for i in 0..SHADOW_FACE_LIMIT {
            let corner = field.left_center() + vec2(82. + width * i as f32, -4.);
            let color = if i >= used {
                LINE
            } else if failed > 0 {
                WARM
            } else {
                BLUE
            };
            p.rect_filled(Rect::from_min_size(corner, vec2(width - 1., 8.)), 1, color);
        }
    }
    ui.interact(field, ui.id().with("shadow-pool"), Sense::hover())
        .on_hover_text(format!(
            "{} · {} {failed}",
            label,
            lang.t("Yer bekleyen ışık", "Lights waiting for space")
        ));
}

pub(super) fn details(
    ui: &mut Ui,
    lang: Lang,
    l: &LightInstance,
    scene: &Snapshot,
    editable: bool,
) {
    if !l.spec.shadow {
        if !editable {
            value(ui, lang.t("Gölge", "Shadow"), lang.t("Kapalı", "Off"));
        }
        return;
    }
    let (text, tint) = if !l.active {
        (
            lang.t("Işık etkin değil", "Light inactive").to_owned(),
            MUTED,
        )
    } else if l.shadow_faces == 0 {
        (lang.t("Yer yetersiz", "No room in atlas").to_owned(), WARM)
    } else if l.shadow_faces_updated == 0 {
        (
            format!(
                "{} {}",
                l.shadow_faces,
                if l.shadow_faces == 1 {
                    lang.t("yüz saklandı", "face reused")
                } else {
                    lang.t("yüz saklandı", "faces reused")
                }
            ),
            GREEN,
        )
    } else {
        (
            format!(
                "{} / {} {}",
                l.shadow_faces_updated,
                l.shadow_faces,
                lang.t("yenilendi", "updated")
            ),
            BLUE,
        )
    };
    let field = property(ui, lang.t("Bu kare", "This frame"));
    if field.width() >= 23. {
        let p = ui.painter();
        p.rect_filled(field, 3, FIELD);
        p.circle_filled(field.left_center() + vec2(10., 0.), 3.1, tint);
        caption(
            ui,
            Rect::from_min_max(field.min + vec2(19., 0.), field.max),
            &text,
            FontId::proportional(12.),
            TEXT,
        );
        ui.interact(field, ui.id().with("shadow-result"), Sense::hover())
            .on_hover_text(text);
    }
    atlas_usage(ui, lang, scene);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    #[test]
    fn local_shadow_switch_accepts_a_single_action_in_both_languages() {
        let ctx = egui::Context::default();
        super::super::super::theme::setup(&ctx);
        let mut spec = LightSpec::default_point([1., 2., 3.]);
        let initial = spec;
        for (lang, x, enabled) in [(Lang::Tr, 125., true), (Lang::En, 215., false)] {
            let mut actions = 0;
            for pressed in [None, Some(true), Some(false), None] {
                let pos = pos2(x, 13.);
                let events = pressed.map_or(vec![], |pressed| {
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ]
                });
                let _ = ctx.run(
                    RawInput {
                        events,
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320., 240.))),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE)
                            .show(ctx, |ui| {
                                actions += usize::from(toggle(ui, lang, (1, 2), &mut spec));
                            });
                    },
                );
            }
            assert_eq!(actions, 1);
            assert_eq!(
                spec,
                LightSpec {
                    shadow: enabled,
                    ..initial
                }
            );
        }
    }
}
