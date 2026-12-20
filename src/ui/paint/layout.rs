use super::super::{Anchor, Area, Kind, Node};
use super::{Frame, controls};
use egui::{Align2, Color32, Context, LayerId, Painter, Pos2, Rect, Vec2, vec2};
use taffy::TaffyResult;
use taffy::prelude::{
    AlignItems, AvailableSpace, Display, FlexDirection, FlexWrap, NodeId, Size, Style, TaffyTree,
    auto, evenly_sized_tracks, length, percent,
};

pub(super) fn paint(ctx: &Context, frame: &Frame<'_>) -> TaffyResult<Vec<Area>> {
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(LayerId::background());
    let mut areas = Vec::new();
    let safe = screen.shrink(16.0_f32.min(screen.width().min(screen.height()) * 0.1));

    let visible = frame.state.roots.iter().filter(|root| !root.hidden);
    let panels = visible.clone().filter(|n| !n.modal);
    let modals = visible.filter(|n| n.modal);
    for root in panels.chain(modals) {
        // Her ekran bağımsız yerleşir. Üst pencere alttaki göstergeleri kaydırmaz.
        let mut tree = TaffyTree::new();
        tree.disable_rounding();
        let id = build(&mut tree, root, safe.size(), true)?;
        tree.compute_layout_with_measure(
            id,
            Size {
                width: length(safe.width()),
                height: length(safe.height()),
            },
            |known, space, _, node, _| {
                let Some(node) = node else { return Size::ZERO };
                let limit = known.width.unwrap_or(match space.width {
                    AvailableSpace::Definite(width) => width,
                    AvailableSpace::MinContent => 1.,
                    AvailableSpace::MaxContent => f32::INFINITY,
                });
                let size = controls::measure(&painter, node, limit);
                Size {
                    width: known.width.unwrap_or(size.x),
                    height: known.height.unwrap_or(size.y),
                }
            },
        )?;
        let size = tree.layout(id)?.size;
        let align = match root.anchor {
            Anchor::Center => Align2::CENTER_CENTER,
            Anchor::TopLeft => Align2::LEFT_TOP,
            Anchor::TopRight => Align2::RIGHT_TOP,
            Anchor::BottomLeft => Align2::LEFT_BOTTOM,
            Anchor::BottomRight => Align2::RIGHT_BOTTOM,
            Anchor::Top => Align2::CENTER_TOP,
            Anchor::Bottom => Align2::CENTER_BOTTOM,
        };
        let origin = align
            .anchor_size(align.pos_in_rect(&safe), vec2(size.width, size.height))
            .min;
        if root.modal {
            painter.rect_filled(screen, 0, Color32::from_black_alpha(90));
        }
        draw_node(&tree, id, root, &painter, origin, frame, &mut areas)?;
    }
    Ok(areas)
}

fn build<'a>(
    tree: &mut TaffyTree<&'a Node>,
    node: &'a Node,
    available: Vec2,
    root: bool,
) -> TaffyResult<NodeId> {
    let width = node
        .width
        .or_else(|| root.then_some(360.))
        .map(|w| w.min(available.x));
    let height = node
        .height
        .or_else(|| (node.kind == Kind::List).then_some(180.));
    let pad = if node.kind == Kind::Panel && node.padding == 0. {
        22.
    } else {
        node.padding
    };
    let pad = pad.min(width.unwrap_or(available.x) * 0.25);
    let mut style = Style {
        size: Size {
            width: width.map_or_else(auto, length),
            height: height.map_or_else(auto, length),
        },
        min_size: Size {
            width: length(0.),
            height: length(0.),
        },
        max_size: Size {
            width: if root {
                length(available.x)
            } else {
                percent(1.)
            },
            height: if root { length(available.y) } else { auto() },
        },
        padding: length(pad),
        gap: length(node.gap),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.,
        flex_grow: node.grow,
        ..Default::default()
    };
    let mut inner = vec2(
        (width.unwrap_or(available.x) - 2. * pad).max(1.),
        available.y,
    );
    match node.kind {
        Kind::Panel | Kind::Column => {}
        Kind::List => {
            // Kaydırma işareti listenin metinlerini örtmesin.
            style.padding.right = length(pad + 10.);
            inner.x = (inner.x - 10.).max(1.);
        }
        Kind::Grid => {
            // columns bir üst sınırdır. Dar ekranda okunabilir sütunlar korunsun.
            let fits = ((inner.x + node.gap) / (132. + node.gap)).floor() as u16;
            let count = node.columns.min(fits).max(1);
            style.display = Display::Grid;
            style.grid_template_columns = evenly_sized_tracks(count);
            inner.x = (inner.x + node.gap) / f32::from(count) - node.gap;
        }
        Kind::Row => {
            style.flex_direction = FlexDirection::Row;
            style.flex_wrap = FlexWrap::Wrap;
            style.align_items = Some(AlignItems::CENTER);
        }
        _ => return tree.new_leaf_with_context(style, node),
    }
    let children = node
        .children
        .iter()
        .filter(|n| !n.hidden)
        .map(|n| build(tree, n, inner, false))
        .collect::<TaffyResult<Vec<_>>>()?;
    tree.new_with_children(style, &children)
}

#[allow(clippy::too_many_arguments)]
fn draw_node(
    tree: &TaffyTree<&Node>,
    id: NodeId,
    node: &Node,
    painter: &Painter,
    origin: Pos2,
    frame: &Frame<'_>,
    areas: &mut Vec<Area>,
) -> TaffyResult<()> {
    let layout = tree.layout(id)?;
    let rect = Rect::from_min_size(
        origin + vec2(layout.location.x, layout.location.y),
        vec2(layout.size.width, layout.size.height),
    );
    let pad = layout.padding;
    let content = Rect::from_min_max(
        rect.min + vec2(pad.left, pad.top),
        rect.max - vec2(pad.right, pad.bottom),
    );
    let clip = rect.intersect(painter.clip_rect());
    let children = tree.children(id)?;
    let mut bottom = content.bottom();
    for &child in &children {
        let child = tree.layout(child)?;
        bottom = bottom.max(rect.top() + child.location.y + child.size.height);
    }
    let overflow = bottom - content.bottom();
    let max_scroll = if overflow > 0.5 { overflow } else { 0. };
    let offset = frame
        .scroll
        .get(&node.id)
        .copied()
        .unwrap_or_default()
        .clamp(0., max_scroll);
    areas.push(Area {
        id: node.id.clone(),
        rect,
        viewport: content,
        clip,
        max_scroll,
    });
    // Tab ile erişim için kırpılan satırların sınırlarını da tut, gliflerini çizme.
    if clip.is_positive() {
        controls::draw(painter, node, rect, content, frame);
        if max_scroll > 0.5 {
            controls::scrollbar(
                painter,
                frame.state.theme,
                rect,
                content,
                max_scroll,
                offset,
            );
        }
    }
    if !children.is_empty() {
        let inner = painter.with_clip_rect(content);
        let origin = rect.min - vec2(0., offset);
        for (child, data) in children
            .into_iter()
            .zip(node.children.iter().filter(|n| !n.hidden))
        {
            draw_node(tree, child, data, &inner, origin, frame, areas)?;
        }
    }
    Ok(())
}
