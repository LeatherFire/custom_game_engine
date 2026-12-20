//! Metal veya tarayıcı açmadan gerçek Taffy yerleşimini ve egui gliflerini dene.
use super::super::{Anchor, Kind, Node};
use super::*;

fn layout(roots: Vec<Node>, size: (u32, u32), scale: f32, scroll: f32) -> Vec<Area> {
    let state = State {
        roots,
        ..Default::default()
    };
    let frame = Frame {
        size,
        scale,
        state: &state,
        focus: Some("a"),
        hover: None,
        scroll: &HashMap::from([("list".to_string(), scroll)]),
    };
    let ctx = Context::default();
    let mut areas = Vec::new();
    let ui = ctx.run(frame.input(), |ctx| {
        areas = layout::paint(ctx, &frame).unwrap();
    });
    assert_eq!(ui.pixels_per_point, scale);
    assert!(!ctx.tessellate(ui.shapes, scale).is_empty());
    areas
}

#[test]
fn grid_adapts_to_the_viewport_and_text_wraps() {
    let panel = Node::new("menu", Kind::Panel).width(400.).children([
        Node::new("title", Kind::Heading).text("Görünüm"),
        Node::new("label", Kind::Text).text(
            "Çığlık, Işık, Öğüt ve Şükrü. Pencere genişliği değiştiğinde bu yazı satıra sığmalı.",
        ),
        Node::new("grid", Kind::Grid).columns(2).children([
            Node::new("a", Kind::Button).text("Başlat"),
            Node::new("b", Kind::Button).text("Ayarlar"),
            Node::new("hidden", Kind::Button).hidden(true),
        ]),
    ]);
    let wide = layout(vec![panel.clone()], (760, 560), 1., 0.);
    let narrow = layout(vec![panel], (280, 560), 1., 0.);
    assert_eq!(wide.len(), 6);
    assert_eq!(wide[4].rect.top(), wide[5].rect.top());
    assert!(wide[4].rect.right() < wide[5].rect.left());
    assert!(narrow[4].rect.bottom() < narrow[5].rect.top());
    assert!(narrow[2].rect.height() > wide[2].rect.height());
    for item in &narrow {
        assert!(item.rect.left() >= 16. && item.rect.right() <= 264.);
        assert!(item.clip.is_positive());
    }
}

#[test]
fn list_clips_but_keeps_offscreen_keyboard_targets() {
    let list = Node::new("list", Kind::List)
        .height(96.)
        .children((0..10).map(|i| Node::new(i.to_string(), Kind::Checkbox).text("Güneş ışığı")));
    let top = layout(vec![list.clone()], (450, 300), 1., 0.);
    let bottom = layout(vec![list], (450, 300), 1., 10000.);
    assert_eq!(top.len(), 11);
    assert!(top[0].max_scroll > 0.);
    assert!(top[1].clip.is_positive() && !top[10].clip.is_positive());
    assert!(!bottom[1].clip.is_positive() && bottom[10].clip.is_positive());
    assert_eq!(top[0].rect, bottom[0].rect);
    assert_eq!(bottom[10].rect.bottom(), bottom[0].rect.bottom());
}

#[test]
fn modal_is_last_and_anchors_are_in_logical_units() {
    let dialog = Node::new("dialog", Kind::Panel)
        .width(240.)
        .height(120.)
        .modal(true);
    let hud = Node::new("hud", Kind::Progress)
        .width(200.)
        .height(36.)
        .text("Güç")
        .value(0.3)
        .anchor(Anchor::TopRight);
    for (size, scale) in [((800, 600), 1.), ((1200, 900), 1.5), ((1600, 1200), 2.)] {
        let a = layout(vec![dialog.clone(), hud.clone()], size, scale, 0.);
        assert_eq!(a[0].id, "hud");
        assert_eq!(a[0].rect.right_top(), egui::pos2(784., 16.));
        assert_eq!(a[1].id, "dialog");
        assert_eq!(a[1].rect.center(), egui::pos2(400., 300.));
    }
}
