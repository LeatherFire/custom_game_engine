//! Project outliner. Expanding, searching and filtering never mutate a D1 document.
use super::{kind, label};
use crate::editor::{
    Action,
    content::fold,
    icons::{self, Icon},
    inspect::caption,
    level::{FilterAction, Level, collision},
    theme::*,
};
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, ScrollArea, Sense, Shape, Stroke, StrokeKind,
    TextEdit, Ui, UiBuilder, vec2,
};
use luma_engine::document::{Document, Mesh, Node};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

const ROW: f32 = 27.;

mod filters;
use filters::Columns;

fn matches_query(n: &Node, filter: &str) -> bool {
    let path = match &n.mesh {
        Some(Mesh::Model(file)) => file.as_str(),
        Some(Mesh::Box) => "kutu box",
        _ => "",
    };
    let state = |l| collision::badge(n, l).map_or("", |(name, _)| name);
    let text = fold(&format!(
        "{} {} {} {} {} {} {}",
        n.id,
        n.name,
        kind(n, Lang::Tr).0,
        kind(n, Lang::En).0,
        path,
        state(Lang::Tr),
        state(Lang::En),
    ));
    filter.split_whitespace().all(|word| text.contains(word))
}

// Traverse iteratively. A large PCG branch can be collapsed without changing
// the saved scene, and a query always searches inside collapsed branches.
fn tree_order(
    doc: &Document,
    folded: &HashSet<String>,
    filter: &str,
    collision: Option<bool>,
    studio: bool,
    visible: Option<&[bool]>,
) -> Vec<(usize, usize, bool)> {
    let mut children = HashMap::<Option<&str>, Vec<usize>>::new();
    let shown = visible.map(|mask| {
        doc.nodes
            .iter()
            .zip(mask)
            .filter(|(_, show)| **show)
            .map(|(node, _)| node.id.as_str())
            .collect::<HashSet<_>>()
    });
    for (i, n) in doc.nodes.iter().enumerate() {
        if visible.is_some_and(|m| !m[i]) {
            continue;
        }
        let parent = n
            .parent
            .as_deref()
            .filter(|id| shown.as_ref().is_none_or(|ids| ids.contains(id)));
        children.entry(parent).or_default().push(i);
    }
    let mut stack: Vec<_> = children
        .remove(&None)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|i| (i, 0))
        .collect();
    let mut rows = Vec::new();
    let flat = studio || !filter.is_empty() || collision.is_some();
    while let Some((i, depth)) = stack.pop() {
        let n = &doc.nodes[i];
        let branch = children.remove(&Some(n.id.as_str()));
        if (!studio || n.vehicle.is_some())
            && collision.is_none_or(|enabled| {
                collision::badge(n, Lang::En).is_some()
                    && enabled == (n.body.is_some() || n.vehicle.is_some())
            })
            && (filter.is_empty() || matches_query(n, filter))
        {
            rows.push((i, if flat { 0 } else { depth }, !flat && branch.is_some()));
        }
        if (flat || !folded.contains(&n.id))
            && let Some(branch) = branch
        {
            stack.extend(branch.into_iter().rev().map(|k| (k, depth + 1)));
        }
    }
    rows
}

fn reveal(doc: &Document, id: &str, folded: &mut HashSet<String>) {
    if folded.is_empty() {
        return;
    }
    let parents = doc
        .nodes
        .iter()
        .filter_map(|n| Some((n.id.as_str(), n.parent.as_deref()?)))
        .collect::<HashMap<_, _>>();
    let mut next = id;
    while let Some(parent) = parents.get(next) {
        folded.remove(*parent);
        next = parent;
    }
}

pub(super) fn icon(p: &Painter, at: Pos2, n: &Node, color: Color32) {
    let pen = Stroke::new(1.3, color);
    let path = |points: &[(f32, f32)]| {
        p.line(points.iter().map(|&(x, y)| at + vec2(x, y)).collect(), pen);
    };
    if n.vehicle.is_some() {
        path(&[
            (-7., 3.),
            (-7., -1.),
            (-4., -2.),
            (-2., -5.),
            (3., -5.),
            (5., -2.),
            (7., -1.),
            (7., 3.),
            (-7., 3.),
        ]);
        for x in [-4., 4.] {
            p.circle_filled(at + vec2(x, 3.), 1.9, color);
        }
    } else if n.camera.is_some() {
        p.rect_stroke(
            Rect::from_center_size(at - vec2(2., 0.), vec2(10., 9.)),
            2,
            pen,
            StrokeKind::Middle,
        );
        path(&[(3., -1.6), (7., -4.), (7., 4.), (3., 1.6)]);
    } else if n.sun.is_some() {
        p.circle_stroke(at, 3.4, pen);
        for i in 0..8 {
            let d = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
            p.line_segment([at + d * 5.7, at + d * 7.4], pen);
        }
    } else if let Some(light) = &n.light {
        if light.kind == luma_engine::game::LightKind::Spot {
            p.circle_filled(at - vec2(0., 4.), 2.2, color);
            path(&[(0., -4.), (-5.5, 5.), (5.5, 5.), (0., -4.)]);
        } else {
            p.circle_filled(at, 3.2, color);
            p.circle_stroke(at, 6., pen);
        }
    } else {
        match &n.mesh {
            Some(Mesh::Sphere) => {
                p.circle_stroke(at, 6.5, pen);
                p.add(Shape::ellipse_stroke(at, vec2(6.5, 2.6), pen));
            }
            Some(Mesh::Ground) => {
                path(&[(0., -4.), (7., 0.), (0., 4.), (-7., 0.), (0., -4.)]);
                path(&[(-7., 3.), (0., 7.), (7., 3.)]);
            }
            Some(Mesh::Model(_)) => {
                path(&[(0., -7.), (7., 3.), (0., 7.), (-7., 3.), (0., -7.)]);
                path(&[(-7., 3.), (0., 1.), (7., 3.)]);
                path(&[(0., -7.), (0., 7.)]);
            }
            Some(Mesh::Box) => {
                path(&[
                    (0., -7.),
                    (6., -3.5),
                    (6., 3.5),
                    (0., 7.),
                    (-6., 3.5),
                    (-6., -3.5),
                    (0., -7.),
                ]);
                path(&[(-6., -3.5), (0., 0.), (6., -3.5)]);
                path(&[(0., 0.), (0., 7.)]);
            }
            None => {
                path(&[
                    (-7., 5.),
                    (-7., -5.),
                    (-2., -5.),
                    (0., -3.),
                    (7., -3.),
                    (7., 5.),
                    (-7., 5.),
                ]);
            }
        }
    }
}

impl Level {
    fn tree_tools(&mut self, ui: &mut Ui, l: Lang, editing: bool) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let mut field = rect.shrink2(vec2(0., 1.));
        let (button, width) = if rect.width() >= 242. {
            (l.t("+ Grup", "+ Group"), 62.)
        } else {
            ("+", 25.)
        };
        let add = field.with_min_x(field.right() - width);
        let mut add_ui = ui.new_child(UiBuilder::new().max_rect(add));
        if !editing {
            add_ui.disable();
        }
        if add_ui
            .place(add, egui::Button::new(button))
            .on_hover_text(l.t("Grup ekle", "Add group"))
            .clicked()
        {
            let mut v = self.current.clone();
            v.add("group", Node::default());
            self.next = Some(v);
            self.show_details = true;
        }
        field.max.x = add.left() - 5.;
        if editing && !self.in_studio() && !self.simulation && !self.distributing() {
            let sets =
                field.with_min_x(field.right() - if rect.width() >= 285. { 49. } else { 26. });
            field.max.x = sets.left() - 4.;
            self.sets_button(ui, sets, l);
        }
        if !self.in_studio() && self.current.doc.nodes.iter().any(|n| n.parent.is_some()) {
            let fold = field.with_min_x(field.right() - 24.);
            field.max.x = fold.left() - 4.;
            let open = self.folded.is_empty();
            let enabled = self.query.trim().is_empty() && self.tree_filter.is_none();
            let r = ui.interact(
                fold,
                ui.id().with("fold-all"),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            if enabled && r.hovered() {
                ui.painter().rect_filled(fold, 4, HOVER);
            }
            let pen = Stroke::new(1.3, if enabled { TEXT } else { LINE });
            let (edge, tip) = if open { (6., 2.) } else { (2., 6.) };
            for sign in [-1., 1.] {
                let c = fold.center();
                ui.painter().line(
                    vec![
                        c + vec2(-4., sign * edge),
                        c + vec2(0., sign * tip),
                        c + vec2(4., sign * edge),
                    ],
                    pen,
                );
            }
            if r.on_hover_text(if !enabled {
                l.t("Önce filtreleri temizle", "Clear filters first")
            } else if open {
                l.t("Tümünü daralt", "Collapse all")
            } else {
                l.t("Tümünü genişlet", "Expand all")
            })
            .clicked()
            {
                if open {
                    self.folded = self
                        .current
                        .doc
                        .nodes
                        .iter()
                        .filter_map(|n| n.parent.clone())
                        .collect();
                } else {
                    self.folded.clear();
                }
            }
        }
        let p = ui.painter().clone();
        p.rect_filled(field, 4, FIELD);
        let origin = field.left_center() + vec2(11., -1.);
        let pen = Stroke::new(1.3, MUTED);
        p.circle_stroke(origin, 4.3, pen);
        p.line_segment([origin + vec2(3., 3.), origin + vec2(6., 6.)], pen);
        let input = Rect::from_min_max(field.min + vec2(22., 3.), field.max - vec2(21., 1.));
        if input.width() < 8. {
            return;
        }
        let mut child = ui.new_child(UiBuilder::new().max_rect(input));
        let edit = child
            .add(
                TextEdit::singleline(&mut self.query)
                    .id_salt("scene-search")
                    .frame(false)
                    .font(FontId::proportional(12.5))
                    .desired_width(input.width())
                    .hint_text(if input.width() >= 85. {
                        l.t("Sahnede ara", "Search scene")
                    } else {
                        l.t("Ara", "Search")
                    }),
            )
            .on_hover_text(l.t(
                "Ad, kimlik, tür veya çarpışma durumuna göre ara",
                "Search name, ID, type or collision state",
            ));
        p.rect_stroke(
            field,
            4,
            Stroke::new(1., if edit.has_focus() { BLUE } else { LINE }),
            StrokeKind::Inside,
        );
        if !self.query.is_empty() {
            let clear = ui.interact(
                field.with_min_x(field.right() - 21.),
                ui.id().with("clear-search"),
                Sense::click(),
            );
            let at = clear.rect.center();
            for s in [-1., 1.] {
                let d = vec2(3.2, s * 3.2);
                p.line_segment(
                    [at - d, at + d],
                    Stroke::new(1.4, if clear.hovered() { TEXT } else { MUTED }),
                );
            }
            if clear
                .on_hover_text(l.t("Aramayı temizle", "Clear search"))
                .clicked()
            {
                self.query.clear();
                edit.request_focus();
                self.reveal_node = true;
            }
        }
        if edit.changed() && self.query.is_empty() {
            self.reveal_node = true;
        }
    }
}

type DropTarget = (Arc<String>, Option<String>);

impl Level {
    fn tree_root(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        count: &str,
        rows: &[(usize, usize, bool)],
    ) -> Option<DropTarget> {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let p = ui.painter();
        let columns = Columns::new(rect, editing);
        if editing {
            self.filter_header(ui, columns.controls, l);
        }
        let status = columns.status;
        let root = rect.with_max_x(status.left());
        let select = root.with_min_x((root.right() - 23.).max(root.left()));
        let root = if editing {
            root.with_max_x(select.left())
        } else {
            root
        };
        let r = ui.interact(root, ui.id().with("scene-root"), Sense::click());
        if r.hovered() || r.dnd_hover_payload::<String>().is_some() {
            p.rect_filled(root, 3, HOVER);
        }
        if editing && r.clicked() {
            self.choose(None, false, false, None);
            self.show_details = true;
        }
        let drop = if editing {
            r.dnd_release_payload::<String>().map(|id| (id, None))
        } else {
            None
        };
        r.on_hover_text(format!(
            "{} · {}",
            l.t("Sahne kökü", "Scene root"),
            self.source.key
        ));
        if editing {
            let all = ui.interact(select, ui.id().with("selection-actions"), Sense::click());
            let color = if self.current.multiple() { BLUE } else { MUTED };
            if all.hovered() {
                p.rect_filled(select, 3, HOVER);
            }
            icons::draw(p, select.center(), Icon::Down, color);
            egui::Popup::menu(&all).show(|ui| {
                let can_select = rows.iter().any(|&(i, _, _)| self.selectable(i));
                let visible = ui.add_enabled(
                    can_select,
                    egui::Button::new(l.t("Görünenleri seç", "Select visible")),
                );
                #[cfg(test)]
                ui.ctx().data_mut(|d| {
                    d.insert_temp(egui::Id::new("tree-select-visible"), visible.rect)
                });
                if visible.clicked() {
                    let ids = rows
                        .iter()
                        .filter(|&&(i, _, _)| self.selectable(i))
                        .map(|&(i, _, _)| self.current.doc.nodes[i].id.clone())
                        .collect();
                    self.finish();
                    self.current.set_selection(ids);
                    self.range_anchor = None;
                    self.show_details = true;
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.current.multiple(),
                        egui::Button::new(l.t("Yalnızca birincili seç", "Keep primary only")),
                    )
                    .clicked()
                {
                    self.choose(self.current.selected.clone(), false, false, None);
                    self.show_details = true;
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.current.selected.is_some(),
                        egui::Button::new(l.t("Seçimi temizle", "Clear selection")),
                    )
                    .clicked()
                {
                    self.choose(None, false, false, None);
                    self.show_details = true;
                    ui.close();
                }
                self.filter_menu(ui, l);
                ui.separator();
                ui.small(l.t("⌘ + tık   ·   Ekle veya çıkar", "⌘ + click   ·   Toggle"));
                ui.small(l.t("Shift + tık   ·   Aralık seç", "Shift + click   ·   Range"));
            });
            all.on_hover_text(l.t("Seçim araçları", "Selection tools"));
        }
        let kind = columns.kind;
        if kind > 0. {
            p.text(
                root.right_center() - vec2(kind / 2., 0.),
                Align2::CENTER_CENTER,
                l.t("Tür", "Type"),
                bold(11.),
                MUTED,
            );
        }
        let num = p.with_clip_rect(root).text(
            root.right_center() - vec2(kind + 7., 0.),
            Align2::RIGHT_CENTER,
            count,
            FontId::proportional(11.),
            MUTED,
        );
        caption(
            ui,
            root.with_min_x(root.left() + 5.)
                .with_max_x(num.left() - 7.),
            &self.source.key,
            bold(12.),
            BLUE,
        );
        p.hline(rect.x_range(), rect.bottom() - 1., Stroke::new(1., LINE));
        let studio = self.in_studio();
        let filter = self.tree_filter.filter(|_| !studio);
        let collision = l.t("Çarpışma", "Collision");
        let (heading, tint) = match filter {
            None => (collision, MUTED),
            Some(true) => (l.t("Açık", "On"), GREEN),
            Some(false) => (l.t("Kapalı", "Off"), WARM),
        };
        let button = ui.interact(
            status,
            ui.id().with("collision-menu"),
            if studio {
                Sense::hover()
            } else {
                Sense::click()
            },
        );
        if !studio && button.hovered() {
            p.rect_filled(status.shrink(2.), 3, HOVER);
        }
        if columns.compact() {
            // Keep the filter usable even with the name column at its minimum.
            let c = status.left_center() + vec2(10., 0.);
            for (dy, extent) in [(-4., 5.), (0., 3.5), (4., 1.5)] {
                p.hline(c.x - extent..=c.x + extent, c.y + dy, (1.45, tint));
            }
        } else {
            let offset = if studio { 0. } else { 6. };
            p.text(
                status.center() - vec2(offset, 0.),
                Align2::CENTER_CENTER,
                heading,
                bold(11.),
                tint,
            );
        }
        if !studio {
            icons::draw(p, status.right_center() - vec2(9., 0.), Icon::Down, tint);
            egui::Popup::menu(&button).show(|ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                ui.label(egui::RichText::new(collision).font(bold(12.)).color(MUTED));
                for (value, title) in [
                    (None, l.t("Tüm nesneler", "All objects")),
                    (Some(true), l.t("Çarpışma açık", "Collision enabled")),
                    (Some(false), l.t("Çarpışma kapalı", "Collision disabled")),
                ] {
                    if ui
                        .selectable_value(&mut self.tree_filter, value, title)
                        .clicked()
                    {
                        self.reveal_node = true;
                        ui.close();
                    }
                }
            });
            button.on_hover_text(format!(
                "{} · {}",
                l.t("Çarpışmaya göre filtrele", "Filter by collision"),
                heading
            ));
        }
        drop
    }

    fn tree_node(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        row: (usize, usize, bool),
        rows: &[(usize, usize, bool)],
        action: &mut Option<Action>,
    ) -> Option<DropTarget> {
        let (i, depth, branch) = row;
        let studio = self.in_studio();
        let selectable = self.selectable(i);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let columns = Columns::new(rect, editing);
        if editing {
            self.filter_row(ui, columns.controls, l, i);
        }
        let n = &self.current.doc.nodes[i];
        let (name, tint) = kind(n, l);
        let rect = rect.with_max_x(columns.status.right());
        let r = ui.interact(
            rect,
            ui.id().with(("object", &n.id)),
            if selectable {
                Sense::click_and_drag()
            } else if branch {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let type_width = columns.kind;
        let status = columns.status;
        let end = status.left() - type_width;
        let indent = (depth.min(10) as f32 * 13.).min((end - rect.left() - 105.).max(0.));
        let at = rect.left_center() + vec2(9. + indent, 0.);
        if r.clicked() || r.double_clicked() {
            if branch
                && r.interact_pointer_pos()
                    .is_some_and(|p| (p.x - at.x).abs() <= 9.)
            {
                if !self.folded.remove(&n.id) {
                    self.folded.insert(n.id.clone());
                }
            } else if selectable {
                let modifiers = ui.input(|i| i.modifiers);
                self.choose(
                    Some(n.id.clone()),
                    editing && (modifiers.command || modifiers.ctrl),
                    editing && modifiers.shift,
                    Some(rows),
                );
                self.show_details = true;
                self.focus = !studio && r.double_clicked();
            }
            ui.ctx().request_repaint();
        }
        if editing && selectable {
            let id = &self.current.doc.nodes[i].id;
            if (r.secondary_clicked() || r.drag_started()) && !self.current.contains_selected(&id) {
                self.choose(Some(id.clone()), false, false, None);
            }
            let n = &self.current.doc.nodes[i];
            let multi = self.current.multiple();
            let isolated = self.isolated();
            r.context_menu(|ui| {
                ui.set_min_width(157.);
                if multi {
                    ui.colored_label(
                        BLUE,
                        format!(
                            "{} {}",
                            self.current.others.len() + 1,
                            l.t("nesne seçili", "objects selected")
                        ),
                    );
                } else {
                    ui.label(egui::RichText::new(label(n)).font(bold(12.)).color(tint));
                }
                ui.separator();
                if ui
                    .button(l.t("Seçime odaklan", "Frame selection"))
                    .clicked()
                {
                    self.focus = true;
                    ui.close();
                }
                let label = if isolated {
                    l.t("Tümünü göster", "Show all")
                } else {
                    l.t("Seçimi yalıt", "Isolate selection")
                };
                if ui
                    .add(egui::Button::new(label).shortcut_text("I"))
                    .clicked()
                {
                    self.area.toggle_isolation = true;
                    ui.close();
                }
                if multi && ui.button(l.t("Seçimi grupla", "Group selection")).clicked() {
                    match self.current.group_selected() {
                        Ok(grouped) => {
                            self.next = Some(grouped);
                            self.show_details = true;
                        }
                        Err(e) => self.message = Some(e),
                    }
                    ui.close();
                }
                if !multi
                    && ui
                        .button(l.t("Yeniden adlandır   ·   F2", "Rename   ·   F2"))
                        .clicked()
                {
                    self.rename = true;
                    self.show_details = true;
                    ui.close();
                }
                if ui.button(l.t("Kimliği kopyala", "Copy ID")).clicked() {
                    ui.ctx().copy_text(n.id.clone());
                    ui.close();
                }
                ui.separator();
                for (command, title, enabled) in [
                    (
                        Action::Ground,
                        l.t("Zemine oturt", "Place on ground"),
                        multi || n.mesh.is_some() || n.vehicle.is_some(),
                    ),
                    (
                        Action::Duplicate,
                        l.t("Çoğalt", "Duplicate"),
                        n.sun.is_none() && n.camera.is_none(),
                    ),
                    (Action::Delete, l.t("Sil", "Delete"), true),
                ] {
                    if ui.add_enabled(enabled, egui::Button::new(title)).clicked() {
                        *action = Some(command);
                        ui.close();
                    }
                }
            });
        }
        let n = &self.current.doc.nodes[i];
        let primary = self.current.selected.as_deref() == Some(&n.id);
        let selected = self.current.contains_selected(&n.id);
        r.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::SelectableLabel,
                selectable,
                selected,
                label(n),
            )
        });
        if r.gained_focus() {
            r.scroll_to_me(None);
        }
        let mut drop = None;
        if editing && selectable {
            if r.drag_started() {
                r.dnd_set_drag_payload(n.id.clone());
            }
            drop = r
                .dnd_release_payload::<String>()
                .map(|id| (id, Some(n.id.clone())));
        }
        let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        if selected || selectable && (r.hovered() || r.dnd_hover_payload::<String>().is_some()) {
            p.rect_filled(
                rect,
                3,
                if primary {
                    Color32::from_rgb(43, 69, 100)
                } else if selected {
                    Color32::from_rgb(34, 55, 78)
                } else {
                    HOVER
                },
            );
            if selected {
                p.rect_filled(
                    rect.with_max_x(rect.left() + 2.),
                    1,
                    if primary && self.current.multiple() {
                        WARM
                    } else {
                        BLUE
                    },
                );
            }
        }
        if indent >= 10. {
            let x = at.x - 13.;
            p.vline(x, rect.y_range(), Stroke::new(1., LINE));
            p.hline(x..=at.x - 6., at.y, Stroke::new(1., LINE));
        }
        if branch {
            icons::draw(
                &p,
                at,
                if self.folded.contains(&n.id) {
                    Icon::Next
                } else {
                    Icon::Down
                },
                TEXT,
            );
        }
        icon(
            &p,
            at + vec2(17., 0.),
            n,
            if selectable { tint } else { MUTED },
        );
        caption(
            ui,
            rect.with_min_x(at.x + 31.).with_max_x(end - 4.),
            label(n),
            FontId::proportional(12.5),
            if selectable { TEXT } else { MUTED },
        );
        if type_width > 0. {
            p.text(
                status.left_center() - vec2(type_width / 2., 0.),
                Align2::CENTER_CENTER,
                name,
                FontId::proportional(11.),
                MUTED,
            );
        }
        let state = collision::badge(n, l);
        if let Some((text, color)) = state {
            if columns.compact() {
                p.circle_filled(status.center(), 3.4, color);
            } else {
                p.rect_filled(status.shrink2(vec2(5., 4.)), 4, color.gamma_multiply(0.11));
                p.text(
                    status.center(),
                    Align2::CENTER_CENTER,
                    text,
                    bold(11.),
                    color,
                );
            }
        }
        r.on_hover_ui(|ui| {
            ui.strong(label(n));
            if editing && selectable {
                ui.small(l.t(
                    "⌘ + tık   ·   Ekle/çıkar     Shift   ·   Aralık",
                    "⌘ + click   ·   Toggle     Shift   ·   Range",
                ));
            } else if !selectable {
                self.filter_hint(ui, l, i);
            }
            ui.label(format!("{}  ·  {}", name, n.id));
            if let Some(parent) = &n.parent {
                ui.label(format!("{}  ·  {}", l.t("Üst nesne", "Parent"), parent));
            }
            if let Some((state, c)) = state {
                ui.colored_label(c, format!("{}  ·  {}", l.t("Çarpışma", "Collision"), state));
            }
        });
        drop
    }

    pub(super) fn tree(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        action: &mut Option<Action>,
    ) {
        ui.spacing_mut().item_spacing.y = 0.;
        // Keep the collision and type columns aligned as the scrollbar animates.
        ui.spacing_mut().scroll.floating_allocated_width = 0.;
        let studio = self.in_studio();
        // In very short docks the two header rows scroll with the list so the
        // last item remains reachable. In taller panels keep them pinned.
        let compact = ui.available_height() < ROW * 4.;
        if !compact {
            self.tree_tools(ui, l, editing);
        }
        let filter = self.tree_filter.filter(|_| !studio);
        let query = fold(self.query.trim());
        let doc = &self.current.doc;
        let focus = self.reveal_node && query.is_empty() && filter.is_none() && !studio;
        if focus {
            self.reveal_node = false;
            if let Some(id) = self.current.selected.as_deref() {
                reveal(doc, id, &mut self.folded);
            }
        }
        let rows = tree_order(doc, &self.folded, &query, filter, studio, self.tree_mask());
        let total = if let Some(mask) = self.tree_mask() {
            mask.iter().filter(|show| **show).count()
        } else if studio {
            doc.nodes.iter().filter(|n| n.vehicle.is_some()).count()
        } else {
            doc.nodes.len()
        };
        let filtered = !query.is_empty() || filter.is_some();
        let count = if filtered {
            format!("{}/{total}", rows.len())
        } else {
            total.to_string()
        };
        let count = if self.current.multiple() {
            format!(
                "{} {} · {count}",
                self.current.others.len() + 1,
                l.t("seçili", "selected")
            )
        } else {
            count
        };
        let mut drop = None;
        if !compact {
            drop = self.tree_root(ui, l, editing, &count, &rows);
        }
        let headers = if compact { 2 } else { 0 };
        let mut scroll = ScrollArea::vertical()
            .id_salt(("project-tree", &self.source.key, studio, compact))
            .auto_shrink([false; 2])
            .min_scrolled_height(0.);
        if focus
            && let Some(id) = self.current.selected.as_deref()
            && let Some(index) = rows
                .iter()
                .position(|&(i, _, _)| self.current.doc.nodes[i].id == id)
        {
            let height = ui.available_height();
            let max_offset = ((headers + rows.len()) as f32 * ROW - height).max(0.);
            let offset = ((headers + index) as f32 + 0.5) * ROW - height * 0.5;
            scroll = scroll.vertical_scroll_offset(offset.clamp(0., max_offset));
        }
        scroll.show_rows(ui, ROW, rows.len().max(1) + headers, |ui, visible| {
            for i in visible {
                if compact && i == 0 {
                    self.tree_tools(ui, l, editing);
                    continue;
                }
                if compact && i == 1 {
                    drop = self.tree_root(ui, l, editing, &count, &rows);
                    continue;
                }
                if rows.is_empty() {
                    let (rect, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
                    caption(
                        ui,
                        rect.shrink2(vec2(5., 0.)),
                        if filtered {
                            l.t("Eşleşen nesne yok", "No matching objects")
                        } else {
                            l.t("Sahne boş", "Empty scene")
                        },
                        FontId::proportional(12.),
                        MUTED,
                    );
                } else if let Some(target) =
                    self.tree_node(ui, l, editing, rows[i - headers], &rows, action)
                {
                    drop = Some(target);
                }
            }
        });
        if editing
            && let Some((id, parent)) = drop
            && self
                .current
                .doc
                .index(&id)
                .is_ok_and(|i| self.selectable(i))
        {
            let mut v = self.current.clone();
            if !v.contains_selected(&id) {
                v.select_only(Some((*id).clone()));
            }
            match v.reparent_selected(parent.as_deref()) {
                Ok(()) => {
                    self.next = Some(v);
                    self.reveal_node = true;
                    self.show_details = true;
                }
                Err(e) => self.message = Some(e),
            }
        }
    }
}

#[cfg(test)]
mod tests;
