use super::*;
use crate::editor::{
    content::{Content, fold},
    dock::Tab,
    theme::*,
    tools::Tools,
};
use egui::{Color32, ComboBox, DragValue, RichText as Text, ScrollArea, Ui, vec2};
use luma_engine::document::{Animation, Body, Camera, Material, Sound, Sun};

fn title(ui: &mut Ui, text: &str) {
    ui.add_space(5.);
    ui.label(Text::new(text).font(bold(13.)).color(TEXT));
}
fn illustrated(ui: &mut Ui, l: Lang, c: &mut Camera) {
    use luma_engine::game::{CameraStyle, StylePreset};
    ui.separator();
    ui.label(Text::new(l.t("Görsel stil", "Visual style")).strong());
    let old = c.style.map(|s| s.preset);
    let mut next = old;
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut next, None, l.t("Standart", "Standard"));
        ui.selectable_value(&mut next, Some(StylePreset::Line), l.t("Çizgi", "Line"));
        ui.selectable_value(&mut next, Some(StylePreset::Print), l.t("Baskı", "Print"));
    });
    if old != next {
        c.style = next.map(|preset| CameraStyle {
            preset,
            ..c.style.unwrap_or_else(CameraStyle::line)
        });
    }
    if let Some(s) = &mut c.style {
        ui.add(
            egui::Slider::new(&mut s.contour, 0..=100)
                .suffix("%")
                .text(l.t("Kontur", "Outline")),
        );
        ui.add(egui::Slider::new(&mut s.tones, 2..=12).text(l.t("Ton sayısı", "Tones")));
        let mut colors = s.colors();
        ui.horizontal_wrapped(|ui| {
            ui.label(l.t("Palet", "Palette"));
            for (i, label) in [
                l.t("Mürekkep", "Ink"),
                l.t("Gölge", "Shade"),
                l.t("Aydınlık", "Light"),
                l.t("Gökyüzü", "Sky"),
            ]
            .into_iter()
            .enumerate()
            {
                if ui
                    .color_edit_button_srgb(&mut colors[i])
                    .on_hover_text(label)
                    .changed()
                {
                    s.palette = Some(colors);
                }
            }
            if s.palette.is_some() && ui.small_button(l.t("Sıfırla", "Reset")).clicked() {
                s.palette = None;
            }
        });
    }
    ui.separator();
}
fn scene_fog(ui: &mut Ui, l: Lang, fog: &mut Option<bool>) {
    let name = |value| match value {
        None => l.t("Devral", "Inherit"),
        Some(true) => l.t("Açık", "On"),
        Some(false) => l.t("Kapalı", "Off"),
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(l.t("Sahne sisi", "Scene fog"));
        ComboBox::from_id_salt("level-fog")
            .selected_text(name(*fog))
            .show_ui(ui, |ui| {
                for value in [None, Some(true), Some(false)] {
                    ui.selectable_value(fog, value, name(value));
                }
            });
    });
}

fn label(n: &Node) -> &str {
    if n.name.is_empty() { &n.id } else { &n.name }
}
fn kind(n: &Node, l: Lang) -> (&'static str, Color32) {
    if n.vehicle.is_some() {
        return (l.t("Araç", "Vehicle"), GREEN);
    }
    if n.camera.is_some() {
        return (l.t("Kamera", "Camera"), GREEN);
    }
    if n.sun.is_some() {
        return (l.t("Güneş", "Sun"), WARM);
    }
    if let Some(light) = &n.light {
        return (
            if light.kind == LightKind::Spot {
                "Spot"
            } else {
                l.t("Nokta", "Point")
            },
            WARM,
        );
    }
    match &n.mesh {
        Some(Mesh::Model(_)) => ("glTF", BLUE),
        Some(Mesh::Ground) => (l.t("Zemin", "Ground"), MUTED),
        Some(Mesh::Sphere) => (l.t("Küre", "Sphere"), BLUE),
        Some(Mesh::Box) => (l.t("Kutu", "Box"), BLUE),
        None => (l.t("Grup", "Group"), MUTED),
    }
}
pub(super) fn axis(ui: &mut Ui, name: &str, v: &mut [f64; 3], speed: f64, scale: bool) {
    ui.label(Text::new(name).size(11.5).color(MUTED));
    let w = ((ui.available_width() - ui.spacing().item_spacing.x * 2.) / 3.).clamp(45., 110.);
    ui.horizontal(|ui| {
        for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
            let min = if scale { 0.00001 } else { -1.0e9 };
            ui.add_sized(
                [w, 22.],
                DragValue::new(&mut v[i])
                    .prefix(format!("{axis} "))
                    .speed(speed)
                    .max_decimals(5)
                    .range(min..=1.0e9),
            );
        }
    });
}
pub(super) fn number(ui: &mut Ui, name: &str, v: &mut f32, min: f32, max: f32, speed: f64) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [77., 21.],
            DragValue::new(v)
                .range(min..=max)
                .speed(speed)
                .max_decimals(4),
        );
        ui.label(Text::new(name).size(12.));
    });
}
fn color(ui: &mut Ui, name: &str, value: &mut String) {
    let mut rgb = [1, 3, 5].map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap_or(255));
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *value = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
        }
        ui.label(Text::new(value.as_str()).monospace());
        ui.label(name);
    });
}
fn remove(ui: &mut Ui, name: &str, l: Lang) -> bool {
    let mut delete = false;
    ui.add_space(4.);
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(Text::new(name).font(bold(13.)).color(BLUE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            delete = ui
                .small_button("−")
                .on_hover_text(l.t("Bileşeni kaldır", "Remove component"))
                .clicked();
        });
    });
    delete
}
// Traverse iteratively. A large PCG branch can be collapsed without changing
// the saved scene, and a query always searches inside collapsed branches.
fn tree_order(
    doc: &Document,
    folded: &HashSet<String>,
    filter: &str,
    l: Lang,
    studio: bool,
) -> Vec<(usize, usize, bool)> {
    let mut children = HashMap::<Option<&str>, Vec<usize>>::new();
    for (i, n) in doc.nodes.iter().enumerate() {
        children.entry(n.parent.as_deref()).or_default().push(i);
    }
    let mut stack: Vec<_> = children
        .remove(&None)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|i| (i, 0))
        .collect();
    let mut rows = Vec::new();
    let flat = studio || !filter.is_empty();
    while let Some((i, depth)) = stack.pop() {
        let n = &doc.nodes[i];
        let branch = children.remove(&Some(n.id.as_str()));
        if (!studio || n.vehicle.is_some())
            && (filter.is_empty()
                || fold(&format!(
                    "{} {} {} {}",
                    kind(n, l).0,
                    kind(n, Lang::En).0,
                    n.id,
                    n.name
                ))
                .contains(filter))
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

impl Level {
    pub fn cycle(&mut self, next: bool) {
        if let Ok(keys) = files::list(&self.source.root)
            && keys.len() > 1
            && let Some(i) = keys.iter().position(|k| k == &self.source.key)
        {
            let index = if next {
                (i + 1) % keys.len()
            } else {
                (i + keys.len() - 1) % keys.len()
            };
            self.switch = Some(keys[index].clone());
        }
    }
    pub fn panel(
        &mut self,
        tab: Tab,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        action: &mut Option<Action>,
        assets: &mut Content,
    ) {
        ui.spacing_mut().item_spacing = vec2(5., 4.);
        egui::Frame::new().inner_margin(7).show(ui, |ui| match tab {
            Tab::Tree => self.tree(ui, l, editing),
            Tab::Content => self.content(ui, l, editing, action, assets),
            Tab::Details => self.details(ui, l, editing),
            _ => {}
        });
    }
    fn tree(&mut self, ui: &mut Ui, l: Lang, editing: bool) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(editing, egui::Button::new(l.t("+ Grup", "+ Group")))
                .clicked()
            {
                let mut v = self.current.clone();
                v.add("group", Node::default());
                self.next = Some(v);
            }
            ui.label(
                Text::new(format!(
                    "{}  ·  {}",
                    self.source.key,
                    if self.in_studio() {
                        self.current
                            .doc
                            .nodes
                            .iter()
                            .filter(|n| n.vehicle.is_some())
                            .count()
                    } else {
                        self.current.doc.nodes.len()
                    }
                ))
                .color(BLUE),
            );
        });
        let studio = self.in_studio();
        let doc = &self.current.doc;
        ui.horizontal(|ui| {
            let groups = !studio && doc.nodes.iter().any(|n| n.parent.is_some());
            let w = (ui.available_width()
                - if groups { 32. } else { 0. }
                - if self.query.is_empty() { 0. } else { 25. })
            .max(62.);
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(l.t("Ada veya bileşene göre ara", "Filter name or component"))
                    .desired_width(w),
            );
            if !self.query.is_empty()
                && ui
                    .small_button("×")
                    .on_hover_text(l.t("Filtreyi temizle", "Clear filter"))
                    .clicked()
            {
                self.query.clear();
                self.reveal_node = true;
            }
            if groups {
                let open = self.folded.is_empty();
                let tip = if open {
                    l.t("Tümünü daralt", "Collapse all")
                } else {
                    l.t("Tümünü genişlet", "Expand all")
                };
                if ui
                    .add_enabled(
                        self.query.trim().is_empty(),
                        egui::Button::new(if open { "−" } else { "+" }),
                    )
                    .on_hover_text(tip)
                    .clicked()
                {
                    if open {
                        self.folded = doc.nodes.iter().filter_map(|n| n.parent.clone()).collect();
                    } else {
                        self.folded.clear();
                    }
                }
            }
        });
        let query = fold(self.query.trim());
        let focus = self.reveal_node && query.is_empty() && !studio;
        if focus {
            self.reveal_node = false;
            if let Some(id) = self.current.selected.as_deref() {
                reveal(doc, id, &mut self.folded);
            }
        }
        let rows = tree_order(doc, &self.folded, &query, l, studio);
        let mut reparent = None;
        let mut scroll = ScrollArea::vertical()
            .id_salt("project-tree")
            .auto_shrink([false; 2]);
        let height = 23.;
        let stride = height + ui.spacing().item_spacing.y;
        if focus
            && let Some(id) = self.current.selected.as_deref()
            && let Some(index) = rows.iter().position(|(i, _, _)| doc.nodes[*i].id == id)
        {
            scroll = scroll.vertical_scroll_offset(
                ((index as f32 + 1.5) * stride - ui.available_height() * 0.5).max(0.),
            );
        }
        scroll.show_rows(ui, height, rows.len() + 1, |ui, visible| {
            for row in visible {
                if row == 0 {
                    let name = if rows.is_empty() {
                        l.t("Eşleşen nesne yok", "No matching objects")
                    } else {
                        l.t("Sahne kökü", "Scene root")
                    };
                    let r = ui.add_sized(
                        [ui.available_width(), height],
                        egui::Label::new(Text::new(name).small().color(MUTED))
                            .sense(egui::Sense::click()),
                    );
                    if editing && r.clicked() {
                        self.current.selected = None;
                    }
                    if editing && let Some(id) = r.dnd_release_payload::<String>() {
                        reparent = Some((id, None));
                    }
                    continue;
                }
                let (i, depth, group) = rows[row - 1];
                let n = &doc.nodes[i];
                let (k, tint) = kind(n, l);
                let selected = self.current.selected.as_deref() == Some(&n.id);
                let (rect, r) = ui.allocate_exact_size(
                    vec2(ui.available_width(), 23.),
                    egui::Sense::click_and_drag(),
                );
                let at = rect.left_center() + vec2(9. + depth.min(7) as f32 * 12., 0.);
                if r.clicked() || r.double_clicked() {
                    if group && r.interact_pointer_pos().is_some_and(|p| p.x < at.x + 8.) {
                        if !self.folded.remove(&n.id) {
                            self.folded.insert(n.id.clone());
                        }
                    } else {
                        self.current.selected = Some(n.id.clone());
                        self.focus = !studio && r.double_clicked();
                    }
                    ui.ctx().request_repaint();
                }
                if editing {
                    r.dnd_set_drag_payload(n.id.clone());
                    if let Some(id) = r.dnd_release_payload::<String>() {
                        reparent = Some((id, Some(n.id.clone())));
                    }
                }
                let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                if selected || r.hovered() || r.dnd_hover_payload::<String>().is_some() {
                    p.rect_filled(
                        rect,
                        3,
                        if selected {
                            Color32::from_rgb(43, 69, 100)
                        } else {
                            HOVER
                        },
                    );
                }
                if group {
                    let triangle = if self.folded.contains(&n.id) {
                        vec![at + vec2(-3., -4.), at + vec2(3., 0.), at + vec2(-3., 4.)]
                    } else {
                        vec![at + vec2(-4., -3.), at + vec2(4., -3.), at + vec2(0., 3.)]
                    };
                    p.add(egui::Shape::convex_polygon(
                        triangle,
                        TEXT,
                        egui::Stroke::NONE,
                    ));
                } else {
                    p.circle_filled(at, 3., tint);
                }
                let mut left = p.clip_rect();
                left.max.x = rect.right() - 59.;
                p.with_clip_rect(left).text(
                    at + vec2(10., 0.),
                    egui::Align2::LEFT_CENTER,
                    label(n),
                    egui::FontId::proportional(12.5),
                    TEXT,
                );
                p.text(
                    rect.right_center() - vec2(5., 0.),
                    egui::Align2::RIGHT_CENTER,
                    k,
                    egui::FontId::proportional(11.),
                    tint,
                );
                r.on_hover_text(&n.id);
            }
        });
        if editing && let Some((id, parent)) = reparent {
            let mut v = self.current.clone();
            match v.doc.reparent(&id, parent.as_deref()) {
                Ok(()) => {
                    v.selected = Some((*id).clone());
                    self.next = Some(v);
                }
                Err(e) => self.message = Some(e),
            }
        }
    }
    fn content(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        action: &mut Option<Action>,
        assets: &mut Content,
    ) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(l.t("Projeler", "Projects")).clicked() {
                *action = Some(Action::Projects);
            }
            if ui
                .add_enabled(editing, egui::Button::new(l.t("Girdiler", "Input")))
                .clicked()
            {
                *action = Some(Action::Inputs);
            }
            if ui
                .add_enabled(
                    editing,
                    egui::Button::new(l.t("Dağıtım  ·  PCG", "Scatter  ·  PCG")),
                )
                .clicked()
            {
                self.distribute(None);
            }
            ui.colored_label(BLUE, &self.source.title);
            ui.label(
                Text::new(format!("scenes/{}.luma.scene.json", self.source.key))
                    .monospace()
                    .small(),
            );
            if self.dirty()
                && ui
                    .button(l.t("Değişiklikleri göster", "Review changes"))
                    .clicked()
            {
                self.reviewing = true;
            }
        });
        ui.add_enabled_ui(editing, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("+ Araç", "+ Vehicle")).clicked() {
                    let mut v = self.current.clone();
                    v.add(
                        "vehicle",
                        Node {
                            vehicle: Some(Default::default()),
                            transform: Local {
                                position: [0., 0.6, 0.],
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                    );
                    self.next = Some(v);
                }
                for (text, kind) in [
                    (l.t("+ Kutu", "+ Box"), PlaceKind::Object(SpawnKind::Box)),
                    (
                        l.t("+ Küre", "+ Sphere"),
                        PlaceKind::Object(SpawnKind::Sphere),
                    ),
                    (
                        l.t("+ Nokta", "+ Point"),
                        PlaceKind::Light(LightKind::Point),
                    ),
                    ("+ Spot", PlaceKind::Light(LightKind::Spot)),
                ] {
                    let r = ui
                        .add(egui::Button::new(text).sense(egui::Sense::click_and_drag()))
                        .on_hover_text(l.t(
                            "Görünüme sürükle veya merkeze eklemek için tıkla",
                            "Drag into the viewport or click to add at its centre",
                        ));
                    assets.placement(r, text, || kind);
                }
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text(l.t("Model ara", "Search models"))
                        .desired_width(134.),
                );
                if std::mem::take(&mut self.find_model) {
                    search.request_focus();
                    ui.ctx().request_repaint();
                }
                if !self.filter.is_empty()
                    && ui
                        .small_button("×")
                        .on_hover_text(l.t("Filtreyi temizle", "Clear filter"))
                        .clicked()
                {
                    self.filter.clear();
                }
            });
            let query = fold(self.filter.trim());
            ScrollArea::vertical()
                .id_salt("project-content")
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let mut matched = false;
                        for file in &self.source.models {
                            if !query.is_empty() && !fold(file).contains(&query) {
                                continue;
                            }
                            matched = true;
                            let stem = file.rsplit('/').next().unwrap_or(file);
                            let r = ui
                                .add(
                                    egui::Button::new(Text::new(format!("＋  {stem}")).color(BLUE))
                                        .min_size(vec2(90., 30.))
                                        .sense(egui::Sense::click_and_drag()),
                                )
                                .on_hover_ui(|ui| {
                                    ui.strong(file);
                                    ui.label(l.t(
                                        "Görünüme sürükle veya merkeze eklemek için tıkla",
                                        "Drag into the viewport or click to add at its centre",
                                    ));
                                });
                            assets.placement(r, stem, || {
                                PlaceKind::Object(SpawnKind::Model { path: file.clone() })
                            });
                        }
                        if !matched && !self.source.models.is_empty() {
                            ui.label(l.t("Eşleşen model yok.", "No matching models."));
                        }
                        if self.source.models.is_empty() {
                            ui.label(l.t(
                                "Modelleri Game.json içindeki assets listesine ekleyin.",
                                "Register models in the assets list in Game.json.",
                            ));
                        }
                    });
                });
        });
    }

    fn details(&mut self, ui: &mut Ui, l: Lang, editing: bool) {
        if self.simulation && self.ride.active() {
            ScrollArea::vertical()
                .id_salt("drive-preview")
                .show(ui, |ui| self.ride.dashboard(ui, l, &self.current.doc));
            return;
        }
        let mut fog = self.current.doc.fog;
        let Some(i) = self.selection() else {
            title(ui, l.t("Proje sahnesi", "Project scene"));
            ui.label(&self.source.title);
            ui.monospace(format!("{}.luma.scene.json", self.source.key));
            ui.add_enabled_ui(editing, |ui| scene_fog(ui, l, &mut fog));
            if self.current.doc.fog != fog {
                let mut v = self.current.clone();
                v.doc.fog = fog;
                self.next = Some(v);
            }
            ui.label(l.t(
                "Görünümden veya ağaçtan bir nesne seç. Ağaçta sürükleyerek üst nesneyi değiştir.",
                "Select an object in the viewport or tree. Drag in the tree to change parent.",
            ));
            return;
        };
        let mut n = self.current.doc.nodes[i].clone();
        if editing && n.scatter.is_some() {
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("Kuralı düzenle", "Edit scatter")).clicked() {
                    self.distribute(Some(n.id.clone()));
                }
                if ui
                    .button(l.t("Tek tek düzenle", "Make independent"))
                    .on_hover_text(l.t(
                        "Nesneler ve kimlikleri korunur. Kural kaldırılır.",
                        "Remove the rule, keep the objects and their IDs.",
                    ))
                    .clicked()
                {
                    n.scatter = None;
                }
            });
        }
        let mut parent = n.parent.clone();
        let mut frame = false;
        let rename = std::mem::take(&mut self.rename);
        ScrollArea::vertical()
            .id_salt(("level-details", &n.id))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(Text::new(&n.id).monospace().color(BLUE));
                    if ui.small_button(l.t("Odakla", "Frame")).clicked() {
                        frame = true
                    }
                    if editing
                        && n.vehicle.is_some()
                        && ui.small_button(l.t("Stüdyo", "Studio")).clicked()
                    {
                        self.studio_requested = true;
                    }
                });
                ui.add_enabled_ui(editing, |ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut n.name)
                            .hint_text(l.t("Görünen ad", "Display name"))
                            .desired_width(f32::INFINITY),
                    );
                    if rename {
                        r.request_focus();
                    }
                    let root = l.t("Sahne kökü", "Scene root");
                    ComboBox::from_id_salt("parent")
                        .width(ui.available_width())
                        .selected_text(parent.as_deref().unwrap_or(root))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut parent, None, root);
                            let branch = self.current.branch(&n.id);
                            for other in &self.current.doc.nodes {
                                if !branch.contains(&other.id)
                                    && other.vehicle.is_none()
                                    && !other.body.is_some_and(|b| b.dynamic)
                                {
                                    ui.selectable_value(
                                        &mut parent,
                                        Some(other.id.clone()),
                                        format!("{}    {}", label(other), other.id),
                                    );
                                }
                            }
                        });
                    title(ui, l.t("Yerel dönüşüm", "Local transform"));
                    axis(
                        ui,
                        l.t("Konum  /  m", "Position  /  m"),
                        &mut n.transform.position,
                        0.01,
                        false,
                    );
                    let mut rotation = n.transform.rotation.map(f64::to_degrees);
                    let old = rotation;
                    axis(
                        ui,
                        l.t("Dönüş  /  °", "Rotation  /  °"),
                        &mut rotation,
                        0.25,
                        false,
                    );
                    for j in 0..3 {
                        if rotation[j] != old[j] {
                            n.transform.rotation[j] = rotation[j].to_radians();
                        }
                    }
                    if let Some(v) = &mut n.vehicle {
                        if remove(ui, l.t("Araç", "Vehicle"), l) {
                            n.vehicle = None;
                        } else {
                            ui.push_id(&n.id, |ui| self.ride.edit(ui, l, v, &self.source));
                        }
                        return;
                    }
                    axis(
                        ui,
                        l.t("Ölçek", "Scale"),
                        &mut n.transform.scale,
                        0.01,
                        true,
                    );
                    if let Some(mesh) = &mut n.mesh {
                        if remove(ui, l.t("Geometri", "Geometry"), l) {
                            n.mesh = None;
                            n.material = None;
                            n.animation = None;
                            n.body = None;
                            n.sound = None;
                        } else {
                            ComboBox::from_id_salt("geometry")
                                .width(ui.available_width())
                                .selected_text(match mesh {
                                    Mesh::Box => l.t("Kutu", "Box"),
                                    Mesh::Sphere => l.t("Küre", "Sphere"),
                                    Mesh::Ground => l.t("Zemin", "Ground"),
                                    Mesh::Model(path) => path.as_str(),
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(mesh, Mesh::Box, l.t("Kutu", "Box"));
                                    ui.selectable_value(mesh, Mesh::Sphere, l.t("Küre", "Sphere"));
                                    ui.selectable_value(mesh, Mesh::Ground, l.t("Zemin", "Ground"));
                                    for file in &self.source.models {
                                        ui.selectable_value(mesh, Mesh::Model(file.clone()), file);
                                    }
                                });
                        }
                    }
                    if let Some(m) = &mut n.material {
                        if remove(ui, l.t("Malzeme", "Material"), l) {
                            n.material = None;
                        } else {
                            color(ui, l.t("Renk", "Color"), &mut m.color);
                            number(
                                ui,
                                l.t("Metalik", "Metallic"),
                                &mut m.metallic,
                                0.,
                                1.,
                                0.01,
                            );
                            number(
                                ui,
                                l.t("Pürüzlülük", "Roughness"),
                                &mut m.roughness,
                                0.,
                                1.,
                                0.01,
                            );
                        }
                    }
                    if let Some(b) = &mut n.body {
                        if remove(ui, l.t("Fizik gövdesi", "Rigid body"), l) {
                            n.body = None;
                        } else {
                            if let Some(size) = &mut b.box_size {
                                axis(
                                    ui,
                                    l.t("Çarpışma kutusu / m", "Collision box / m"),
                                    size,
                                    0.005,
                                    true,
                                );
                            } else if !matches!(n.mesh, Some(Mesh::Ground)) {
                                ui.checkbox(&mut b.dynamic, l.t("Dinamik", "Dynamic"));
                            }
                            number(
                                ui,
                                l.t("Lastik tutuşu", "Tire grip"),
                                &mut b.grip,
                                0.,
                                4.,
                                0.01,
                            );
                        }
                    }
                    if let Some(s) = &mut n.sun {
                        if remove(ui, l.t("Güneş", "Sun"), l) {
                            n.sun = None;
                        } else {
                            number(
                                ui,
                                l.t("Şiddet", "Intensity"),
                                &mut s.intensity,
                                0.,
                                1000.,
                                0.01,
                            );
                            scene_fog(ui, l, &mut fog);
                        }
                    }
                    if let Some(a) = &mut n.light {
                        if remove(ui, l.t("Işık", "Light"), l) {
                            n.light = None;
                        } else {
                            ui.horizontal(|ui| {
                                ui.selectable_value(
                                    &mut a.kind,
                                    LightKind::Point,
                                    l.t("Nokta", "Point"),
                                );
                                ui.selectable_value(&mut a.kind, LightKind::Spot, "Spot");
                            });
                            color(ui, l.t("Renk", "Color"), &mut a.color);
                            number(
                                ui,
                                l.t("Şiddet", "Intensity"),
                                &mut a.intensity,
                                0.,
                                1e8,
                                0.1,
                            );
                            number(
                                ui,
                                l.t("Menzil  /  m", "Range  /  m"),
                                &mut a.range,
                                0.01,
                                1e6,
                                0.05,
                            );
                            if a.kind == LightKind::Spot {
                                number(
                                    ui,
                                    l.t("Yarı açı  /  °", "Half angle  /  °"),
                                    &mut a.angle_deg,
                                    1.,
                                    89.,
                                    0.25,
                                );
                                number(
                                    ui,
                                    l.t("Yumuşaklık", "Penumbra"),
                                    &mut a.penumbra,
                                    0.,
                                    1.,
                                    0.01,
                                );
                            }
                            ui.checkbox(&mut a.shadow, l.t("Gölge üret", "Cast shadows"));
                        }
                    }
                    if let Some(c) = &mut n.camera {
                        if remove(ui, l.t("Kamera", "Camera"), l) {
                            n.camera = None;
                        } else {
                            number(
                                ui,
                                l.t("Dikey görüş  /  °", "Vertical FOV  /  °"),
                                &mut c.fov,
                                5.,
                                120.,
                                0.15,
                            );
                            ui.add(
                                DragValue::new(&mut c.distance)
                                    .range(0.01..=1e6)
                                    .speed(0.01)
                                    .suffix(" m"),
                            )
                            .on_hover_text(l.t("Hedef mesafesi", "Target distance"));
                            ui.checkbox(&mut c.manual, l.t("Oyun kontrolü", "Game controls"));
                            ui.checkbox(&mut c.natural, l.t("Doğal görünüm", "Natural look"));
                            illustrated(ui, l, c);
                            number(
                                ui,
                                l.t("Pozlama  /  EV", "Exposure  /  EV"),
                                &mut c.exposure_ev,
                                -8.,
                                8.,
                                0.01,
                            );
                            let mut focus = c.focus_distance.is_some() || c.f_stop.is_some();
                            if ui
                                .checkbox(&mut focus, l.t("Alan derinliği", "Depth of field"))
                                .changed()
                            {
                                c.focus_distance = focus.then_some(c.distance as f32);
                                c.f_stop = focus.then_some(2.8);
                            }
                            if let Some(d) = &mut c.focus_distance {
                                number(ui, l.t("Odak  /  m", "Focus  /  m"), d, 0.01, 1e6, 0.01);
                            }
                            if let Some(f) = &mut c.f_stop {
                                number(ui, "f/", f, 0.7, 64., 0.05);
                            }
                        }
                    }
                    if let Some(a) = &mut n.animation {
                        if remove(ui, l.t("Animasyon", "Animation"), l) {
                            n.animation = None;
                        } else {
                            ui.text_edit_singleline(&mut a.clip);
                            ui.checkbox(&mut a.looping, l.t("Tekrarla", "Loop"));
                            number(ui, l.t("Hız", "Speed"), &mut a.speed, 0., 100., 0.01);
                        }
                    }
                    if let Some(sound) = &mut n.sound {
                        if remove(ui, l.t("Ses", "Sound"), l) {
                            n.sound = None;
                        } else {
                            ComboBox::from_id_salt("sound-file")
                                .selected_text(&sound.path)
                                .show_ui(ui, |ui| {
                                    for path in &self.source.sounds {
                                        ui.selectable_value(&mut sound.path, path.clone(), path);
                                    }
                                });
                            ui.checkbox(&mut sound.looping, l.t("Tekrarla", "Loop"));
                        }
                    }
                    ui.separator();
                    ui.menu_button(l.t("+ Bileşen ekle", "+ Add component"), |ui| {
                        let mut add = |allow: bool, name: &str| {
                            if allow && ui.button(name).clicked() {
                                ui.close();
                                true
                            } else {
                                false
                            }
                        };
                        if add(
                            n.mesh.is_none()
                                && n.light.is_none()
                                && n.camera.is_none()
                                && n.sun.is_none()
                                && !self
                                    .current
                                    .doc
                                    .nodes
                                    .iter()
                                    .any(|x| x.parent.as_ref() == Some(&n.id)),
                            l.t("Araç", "Vehicle"),
                        ) {
                            n.vehicle = Some(Default::default());
                        }
                        if add(
                            n.body.is_none() && matches!(n.mesh, Some(Mesh::Model(_))),
                            l.t("Sabit çarpışma kutusu", "Fixed collision box"),
                        ) {
                            n.body = Some(Body {
                                box_size: Some([1.; 3]),
                                ..Default::default()
                            });
                        }
                        if add(n.mesh.is_none(), l.t("Geometri", "Geometry")) {
                            n.mesh = Some(Mesh::Box)
                        }
                        if add(
                            n.mesh.is_some() && n.material.is_none(),
                            l.t("Malzeme", "Material"),
                        ) {
                            let mut m = Material::default();
                            if matches!(n.mesh, Some(Mesh::Model(_))) {
                                m.metallic = 1.;
                                m.roughness = 1.;
                            }
                            n.material = Some(m)
                        }
                        if add(
                            n.body.is_none()
                                && matches!(n.mesh, Some(Mesh::Ground | Mesh::Box | Mesh::Sphere)),
                            l.t("Fizik gövdesi", "Rigid body"),
                        ) {
                            n.body = Some(Body::default());
                        }
                        if add(n.light.is_none(), l.t("Işık", "Light")) {
                            n.light = Some(Light::default());
                        }
                        if add(
                            !self.current.doc.nodes.iter().any(|k| k.sun.is_some()),
                            l.t("Güneş", "Sun"),
                        ) {
                            n.sun = Some(Sun { intensity: 1. });
                        }
                        if add(
                            !self.current.doc.nodes.iter().any(|k| k.camera.is_some()),
                            l.t("Kamera", "Camera"),
                        ) {
                            n.camera = Some(Camera::default());
                        }
                        if add(
                            matches!(n.mesh, Some(Mesh::Model(_))) && n.animation.is_none(),
                            l.t("Animasyon", "Animation"),
                        ) {
                            n.animation = Some(Animation {
                                clip: "Idle".into(),
                                speed: 1.,
                                looping: true,
                            });
                        }
                        if add(
                            n.mesh.is_some() && n.sound.is_none() && !self.source.sounds.is_empty(),
                            l.t("Ses", "Sound"),
                        ) {
                            n.sound = Some(Sound {
                                path: self.source.sounds[0].clone(),
                                looping: true,
                            });
                        }
                    });
                });
            });
        self.focus |= frame;
        if parent != n.parent {
            let mut v = self.current.clone();
            match v.doc.reparent(&n.id, parent.as_deref()) {
                Ok(()) => self.next = Some(v),
                Err(e) => self.message = Some(e),
            }
        } else if self.current.doc.nodes[i] != n || self.current.doc.fog != fog {
            let mut v = self.current.clone();
            v.doc.fog = fog;
            v.doc.nodes[i] = n;
            self.next = Some(v);
        }
    }

    pub fn review(&mut self, ctx: &egui::Context, l: Lang, tools: &mut Tools) {
        let rows = self.diff();
        egui::Modal::new(egui::Id::new("scene-changes")).show(ctx, |ui| {
            ui.set_width(400_f32.min(ctx.screen_rect().width() - 60.));
            ui.heading(l.t("Değişiklikleri incele", "Review changes"));
            ui.label(Text::new(format!("scenes/{}.luma.scene.json", self.source.key)).color(BLUE));
            ui.separator();
            ScrollArea::vertical()
                .max_height(ctx.screen_rect().height() * 0.4)
                .show(ui, |ui| {
                    for row in &rows {
                        ui.monospace(row);
                    }
                });
            ui.separator();
            if let Some(e) = &self.message {
                ui.colored_label(WARM, e);
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("Vazgeç", "Cancel")).clicked()
                    || ctx.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    tools.confirm = None;
                    self.reviewing = false;
                    self.switch = None;
                }
                if tools.confirm.is_some()
                    && ui
                        .button(l.t("Kaydetmeden devam et", "Discard changes"))
                        .clicked()
                {
                    tools.resolution = Some(false);
                }
                if ui
                    .button(Text::new(l.t("Kaydet", "Save")).strong().color(BLUE))
                    .clicked()
                {
                    tools.resolution = Some(true);
                }
            });
        });
    }

    pub fn notice(&mut self, ctx: &egui::Context, l: Lang) {
        if let Some(error) = self.message.clone() {
            egui::Window::new(l.t("Sahne işlemi", "Scene action"))
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.set_max_width(380.);
                    ui.colored_label(WARM, error);
                    if ui.button(l.t("Kapat", "Close")).clicked() {
                        self.message = None;
                    }
                });
        }
    }
}

#[test]
fn tree_finds_closed_branches_without_changing_the_scene() {
    let mut doc = Document::parse(
        r#"{"schema":1,"nodes":[
        {"id":"road"},{"id":"lamps","parent":"road"},{"id":"canal"}]}"#,
    )
    .unwrap();
    for i in 0..4096 {
        doc.nodes.push(Node {
            id: format!("pole-{i}"),
            name: format!("Işık / {i}"),
            parent: Some("lamps".into()),
            ..Default::default()
        });
    }
    let mut closed = HashSet::from(["road".to_string(), "lamps".to_string()]);
    assert_eq!(
        tree_order(&doc, &closed, "", Lang::Tr, false),
        [(0, 0, true), (2, 0, false)]
    );
    assert_eq!(
        tree_order(&doc, &closed, "isik / 3001", Lang::Tr, false),
        [(3004, 0, false)]
    );
    assert_eq!(closed.len(), 2);
    reveal(&doc, "pole-3888", &mut closed);
    let rows = tree_order(&doc, &closed, "", Lang::Tr, false);
    assert!(closed.is_empty());
    assert_eq!(rows.len(), 4099);
    assert_eq!(rows[3890], (3891, 2, false));
    assert_eq!(rows[4098], (2, 0, false));
}
