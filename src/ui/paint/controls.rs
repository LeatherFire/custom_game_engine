use super::super::{Kind, Node, Theme};
use super::Frame;
use egui::{Align2, Color32, FontId, Painter, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

struct Palette {
    panel: Color32,
    surface: Color32,
    edge: Color32,
    title: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    on_accent: Color32,
}

fn palette(theme: Theme) -> Palette {
    let rgb = Color32::from_rgb;
    match theme {
        Theme::Dark => Palette {
            panel: rgb(19, 29, 39),
            surface: rgb(34, 49, 62),
            edge: rgb(61, 80, 95),
            title: rgb(249, 247, 239),
            text: rgb(195, 210, 220),
            muted: rgb(137, 156, 171),
            accent: rgb(255, 188, 113),
            on_accent: rgb(43, 29, 18),
        },
        Theme::Light => Palette {
            panel: rgb(248, 246, 239),
            surface: rgb(255, 254, 250),
            edge: rgb(196, 199, 195),
            title: rgb(21, 38, 46),
            text: rgb(57, 78, 88),
            muted: rgb(111, 120, 126),
            accent: rgb(161, 64, 19),
            on_accent: Color32::WHITE,
        },
    }
}

// Satır kırma ve glif boyutları ile denetim içi boşluklar ölçüm ve çizimde aynı.
fn metrics(kind: Kind) -> (FontId, Vec2, f32) {
    let (size, gutter, height) = match kind {
        Kind::Heading => (26., vec2(16., 4.), 36.),
        Kind::Text => (15., vec2(0., 2.), 22.),
        Kind::Button => (17., vec2(30., 16.), 44.),
        Kind::Checkbox => (16., vec2(38., 8.), 36.),
        Kind::Slider => (15., vec2(56., 26.), 50.),
        Kind::Progress => (15., vec2(56., 16.), 36.),
        _ => unreachable!(),
    };
    (FontId::proportional(size), gutter, height)
}

pub(super) fn measure(p: &Painter, node: &Node, limit: f32) -> Vec2 {
    let (font, gutter, height) = metrics(node.kind);
    let wrap = (limit - gutter.x).max(1.);
    let label = p.layout(node.text.clone(), font, Color32::PLACEHOLDER, wrap);
    let mut size = label.size() + gutter;
    size.y = size.y.max(height);
    if matches!(node.kind, Kind::Progress | Kind::Slider) {
        size.x = size.x.max(132.);
    }
    size.x = size.x.min(limit);
    size
}

pub(super) fn draw(p: &Painter, node: &Node, rect: Rect, content: Rect, frame: &Frame<'_>) {
    let c = palette(frame.state.theme);
    let active = !node.disabled && frame.focus == Some(node.id.as_str());
    let hot = !node.disabled && frame.hover == Some(node.id.as_str());
    let ink = if node.disabled { c.muted } else { c.title };
    let mark = if node.disabled { c.muted } else { c.accent };

    match node.kind {
        Kind::Panel => {
            let shadow = egui::epaint::Shadow {
                offset: [0, 8],
                blur: 28,
                spread: 0,
                color: Color32::from_black_alpha(70),
            };
            p.add(shadow.as_shape(rect, 16));
            p.rect(rect, 16, c.panel, (1., c.edge), StrokeKind::Inside);
            return;
        }
        Kind::List | Kind::Row | Kind::Column | Kind::Grid => return,
        _ => {}
    }
    if !content.is_positive() {
        return;
    }
    let p = &p.with_clip_rect(rect);
    let (font, gutter, _) = metrics(node.kind);
    let label = p.layout(
        node.text.clone(),
        font,
        Color32::PLACEHOLDER,
        (content.width() - gutter.x).max(1.),
    );
    let show = |align: Align2, bounds: Rect, color: Color32| {
        let pos = align
            .anchor_size(align.pos_in_rect(&bounds), label.size())
            .min;
        p.galley(pos, label.clone(), color);
    };
    let mut bounds = content;
    match node.kind {
        Kind::Heading => {
            let bar = Rect::from_center_size(
                pos2(content.left() + 2., content.center().y),
                vec2(4., 23.),
            );
            p.rect_filled(bar, 2, mark);
            bounds.min.x += gutter.x;
            show(Align2::LEFT_CENTER, bounds, ink);
        }
        Kind::Text => show(
            Align2::LEFT_CENTER,
            content,
            if node.disabled { ink } else { c.text },
        ),
        Kind::Button => {
            let (fill, edge, text) = if active {
                (mark, mark, c.on_accent)
            } else {
                (
                    c.surface,
                    if hot { mark } else { c.edge },
                    if hot { mark } else { ink },
                )
            };
            p.rect(
                content,
                9,
                fill,
                (if hot { 2. } else { 1. }, edge),
                StrokeKind::Inside,
            );
            if active && hot {
                p.rect_stroke(content.shrink(3.), 7, (1., text), StrokeKind::Inside);
            }
            show(Align2::CENTER_CENTER, bounds, text);
        }
        Kind::Checkbox => {
            bounds.max.x -= gutter.x;
            show(
                Align2::LEFT_CENTER,
                bounds,
                if active || hot { mark } else { ink },
            );
            let center = pos2(content.right() - 12., content.center().y);
            let check = Rect::from_center_size(center, Vec2::splat(20.));
            if node.value >= 0.5 {
                p.rect_filled(check, 5, mark);
                p.line(
                    vec![
                        center + vec2(-5., 0.),
                        center + vec2(-1.5, 3.5),
                        center + vec2(5., -4.),
                    ],
                    Stroke::new(2.3, c.on_accent),
                );
            } else {
                let edge = if hot || active { mark } else { c.muted };
                p.rect(check, 5, c.surface, (1.5, edge), StrokeKind::Inside);
            }
            if active {
                p.rect_stroke(check.expand(3.), 7, (1., mark), StrokeKind::Inside);
            }
        }
        Kind::Slider | Kind::Progress => {
            let slider = node.kind == Kind::Slider;
            let value = node.value.clamp(0., 1.);
            bounds.max.y -= if slider { 18. } else { 12. };
            bounds.max.x -= gutter.x;
            show(
                Align2::LEFT_CENTER,
                bounds,
                if active || hot { mark } else { ink },
            );
            p.text(
                pos2(content.right(), bounds.center().y),
                Align2::RIGHT_CENTER,
                format!("%{:.0}", value * 100.),
                FontId::monospace(14.),
                mark,
            );
            let y = content.bottom() - if slider { 10. } else { 5. };
            let h = if slider { 4. } else { 6. };
            let track =
                Rect::from_center_size(pos2(content.center().x, y), vec2(content.width(), h));
            let x = content.left() + value * content.width();
            p.rect_filled(track, 3, c.edge);
            if value > 0. {
                p.rect_filled(
                    Rect::from_min_max(track.min, pos2(x, track.bottom())),
                    3,
                    mark,
                );
            }
            if slider {
                let r = 9_f32.min(content.width() / 2.);
                let center = pos2(x.max(content.left() + r).min(content.right() - r), y);
                if active {
                    p.circle_stroke(center, 8.5, (1., mark));
                }
                p.circle(center, if hot { 7. } else { 6. }, mark, (1., c.panel));
            }
        }
        _ => unreachable!(),
    }
}

pub(super) fn scrollbar(
    p: &Painter,
    theme: Theme,
    rect: Rect,
    content: Rect,
    max_scroll: f32,
    offset: f32,
) {
    let c = palette(theme);
    let h = content.height();
    if h <= 0. {
        return;
    }
    let size = (h * h / (h + max_scroll)).max(18.).min(h);
    let y = content.top() + (h - size) * offset / max_scroll;
    let x = rect.right() - 4.;
    p.vline(x, content.y_range(), (2., c.edge));
    p.rect_filled(
        Rect::from_min_size(pos2(x - 1.5, y), vec2(3., size)),
        2,
        c.muted,
    );
}
