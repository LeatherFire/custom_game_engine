use super::*;
use luma_engine::editor_scene::Surface;

// Keep channels independent. Editing roughness must not round a linear
// color to eight bits, and changing red must preserve green and blue.
pub(super) fn color_fields(
    ui: &mut Ui,
    l: Lang,
    identity: impl std::hash::Hash + Copy,
    color: &mut [f32; 3],
    model: bool,
) -> Option<bool> {
    let rgb = color.map(egui::ecolor::gamma_u8_from_linear_f32);
    let [r, g, b] = rgb;
    let field = property(ui, l.t("Renk · sRGB", "Color · sRGB"));
    let mut done = None;
    let gap = 3.;
    let swatch = Rect::from_min_size(field.min, vec2(25., field.height()));
    ui.painter()
        .rect_filled(swatch, 4, Color::from_rgb(r, g, b));
    ui.painter()
        .rect_stroke(swatch, 4, (1., LINE), StrokeKind::Inside);
    let hint = if model {
        l.t(
            "Ortak glTF dokusuyla çarpılır. Yalnız bu nesneye uygulanır.",
            "Multiplies shared glTF material values on this instance only.",
        )
    } else {
        l.t(
            "Kanalları 0 ile 255 arasında ayarla.",
            "Adjust channels from 0 to 255.",
        )
    };
    let id = ui.id().with(("palette", identity));
    let title = l.t("Renk seçici", "Color picker");
    let button = click(ui, swatch, ("sample", identity), title)
        .on_hover_text(format!("{title} · #{r:02X}{g:02X}{b:02X}\n{hint}"));
    if button.hovered() || button.has_focus() {
        ui.painter()
            .rect_stroke(swatch, 4, (1., TEXT), StrokeKind::Inside);
    }
    let pressed = button.clicked();
    let expanded = ui.data_mut(|data| {
        let open = data.get_temp::<bool>(id).unwrap_or(false) ^ pressed;
        data.insert_temp(id, open);
        open
    });
    let width = (field.width() - swatch.width() - gap * 3.) / 3.;
    for (axis, mut current) in rgb.into_iter().enumerate() {
        if width < 20. {
            break;
        }
        let rect = Rect::from_min_size(
            pos2(
                swatch.right() + gap + (width + gap) * axis as f32,
                field.top(),
            ),
            vec2(width, field.height()),
        );
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(("surface", identity, axis))
                .max_rect(rect),
        );
        child.set_clip_rect(ui.clip_rect().intersect(rect));
        let style = child.style_mut();
        style.spacing.interact_size = rect.size();
        style.spacing.button_padding = vec2(2., 2.);
        style.visuals.widgets.inactive.weak_bg_fill = FIELD;
        style.explanation_tooltips = false;
        let drag = child.add(
            egui::DragValue::new(&mut current)
                .speed(0.8)
                .range(0..=255)
                .update_while_editing(false),
        );
        if drag.hovered() || drag.has_focus() || drag.dragged() {
            ui.painter()
                .rect_stroke(rect, 3, (1., AXES[axis]), StrokeKind::Inside);
        }
        ui.painter().hline(
            rect.left() + 4. ..=rect.right() - 4.,
            rect.bottom() - 1.,
            (1., AXES[axis]),
        );
        if drag.changed() {
            color[axis] = srgb_to_linear(f32::from(current) / 255.);
            done = Some(!drag.dragged());
        } else if drag.drag_stopped() {
            done = Some(true);
        }
        drag.on_hover_text(
            [
                l.t("Kırmızı", "Red"),
                l.t("Yeşil", "Green"),
                l.t("Mavi", "Blue"),
            ][axis],
        );
    }
    if expanded && let Some(end) = palette(ui, id, color) {
        done = Some(end);
    }
    done
}

pub(super) fn controls(
    ui: &mut Ui,
    l: Lang,
    identity: (u64, u64),
    mut value: Surface,
    model: bool,
) -> Option<SurfaceChange> {
    let mut done = color_fields(ui, l, ("surface", identity), &mut value.color, model);
    let [r, g, b] = value.color.map(egui::ecolor::gamma_u8_from_linear_f32);
    for (label, n) in [
        (l.t("Metalik", "Metallic"), &mut value.metallic),
        (l.t("Pürüzlülük", "Roughness"), &mut value.roughness),
    ] {
        if let Some(end) = scalar_drag(
            ui,
            (identity, "surface", label),
            label,
            n,
            0.0..=1.0,
            0.005,
            "",
        ) {
            done = Some(end);
        }
    }
    let bar = row(ui, 25.).shrink2(vec2(10., 1.));
    caption(
        ui,
        bar,
        &format!("#{r:02X}{g:02X}{b:02X}"),
        FontId::monospace(11.),
        MUTED,
    );
    let restore = Rect::from_min_max(
        pos2((bar.right() - 135.).max(bar.left() + 66.), bar.top()),
        bar.max,
    );
    let label = l.t("Malzemeyi sıfırla", "Reset material");
    let res = click(ui, restore, ("reset-surface", identity), label);
    ui.painter().text(
        restore.right_center(),
        Align2::RIGHT_CENTER,
        label,
        bold(11.5),
        if res.hovered() || res.has_focus() {
            TEXT
        } else {
            BLUE
        },
    );
    if res.clicked() {
        return Some(SurfaceChange {
            surface: None,
            finished: true,
        });
    }
    done.map(|finished| SurfaceChange {
        surface: Some(value),
        finished,
    })
}

// Inline rather than a popup escaping the native dock. A single gesture
// produces one document edit even when it ends outside the panel.
fn palette(ui: &mut Ui, id: egui::Id, linear: &mut [f32; 3]) -> Option<bool> {
    use egui::ecolor::{gamma_from_linear, hsv_from_rgb, rgb_from_hsv};
    let (mut h, mut s, mut v) = hsv_from_rgb(linear.map(gamma_from_linear));
    let last = id.with("hue");
    if s < 0.000001 {
        h = ui.data(|data| data.get_temp::<f32>(last)).unwrap_or(0.);
    }
    let area = row(ui, 138.).shrink2(vec2(12., 6.));
    let hue = Rect::from_min_max(area.left_bottom() - vec2(0., 15.), area.max);
    let plane = Rect::from_min_max(area.min, hue.right_top() - vec2(0., 8.));
    let mut done = None;
    for (kind, rect) in [(0, plane), (1, hue)] {
        let drag = ui
            .interact(rect, id.with(kind), Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::Crosshair);
        if (drag.dragged() || drag.clicked() || drag.drag_stopped())
            && let Some(p) = drag.interact_pointer_pos()
        {
            let unit = (p - rect.min) / rect.size();
            if kind == 1 {
                h = unit.x.clamp(0., 1. - 1e-6);
            } else {
                s = unit.x.clamp(0., 1.);
                v = 1. - unit.y.clamp(0., 1.);
            }
            *linear = rgb_from_hsv((h, s, v)).map(srgb_to_linear);
            done = Some(!drag.dragged());
        } else if drag.drag_stopped() {
            done = Some(true);
        }
    }
    ui.data_mut(|d| d.insert_temp(last, h));
    let pure = |h| {
        let [r, g, b] = rgb_from_hsv((h, 1., 1.)).map(|x| (x * 255.).round() as u8);
        Color::from_rgb(r, g, b)
    };
    let mut mesh = egui::Mesh::default();
    let mut gradient = |r: Rect, a: Color, b: Color, vertical: bool| {
        let i = mesh.vertices.len() as u32;
        mesh.colored_vertex(r.left_top(), a);
        mesh.colored_vertex(r.right_top(), if vertical { a } else { b });
        mesh.colored_vertex(r.left_bottom(), if vertical { b } else { a });
        mesh.colored_vertex(r.right_bottom(), b);
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 2, i + 1, i + 3);
    };
    gradient(plane, Color::WHITE, pure(h), false);
    gradient(plane, Color::TRANSPARENT, Color::BLACK, true);
    for index in 0..6 {
        let lo = index as f32 / 6.;
        let hi = (index + 1) as f32 / 6.;
        let band = Rect::from_min_max(
            hue.left_top() + vec2(hue.width() * lo, 0.),
            hue.left_bottom() + vec2(hue.width() * hi, 0.),
        );
        gradient(band, pure(lo), pure(hi), false);
    }
    let p = ui.painter();
    p.add(egui::Shape::mesh(mesh));
    for pos in [
        plane.min + vec2(s, 1. - v) * plane.size(),
        hue.left_center() + vec2(h * hue.width(), 0.),
    ] {
        p.circle_stroke(pos, 5., (2.5, Color::BLACK));
        p.circle_stroke(pos, 5., (1.5, Color::WHITE));
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};
    #[test]
    fn palette_has_independent_hue_and_saturation_gestures() {
        let ctx = egui::Context::default();
        super::super::super::theme::setup(&ctx);
        let mut surface = Surface {
            color: [1.; 3],
            metallic: 0.5,
            roughness: 0.12345,
        };
        let mut paint = |events| {
            let mut change = None;
            let _ = ctx.run(
                RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320., 300.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.;
                            change = controls(ui, Lang::Tr, (0, 3), surface, false);
                        });
                },
            );
            if let Some(data) = change.and_then(|c| c.surface) {
                surface = data;
            }
            change
        };
        let click = |x, y, pressed| {
            let pos = pos2(x, y);
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        paint(vec![]);
        paint(click(116., 12., true));
        paint(click(116., 12., false));
        paint(vec![]);
        paint(click(111., 151., true));
        paint(click(111., 151., false));
        paint(click(211., 55., true));
        let live = paint(vec![Event::PointerMoved(pos2(260., 52.))]).unwrap();
        assert!(!live.finished);
        let last = paint(click(264., 51., false)).unwrap();
        let result = last.surface.unwrap();
        assert!(
            last.finished
                && result.color[1] > result.color[0] * 2.
                && result.color[1] > result.color[2] * 2.
        );
        assert_eq!(result.metallic, 0.5);
        assert_eq!(result.roughness, 0.12345);
    }
}
