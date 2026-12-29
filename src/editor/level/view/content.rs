//! Project assets come only from this document's manifest. Keep search and
//! placement shared with the editor shortcuts, even when docked on the side.
use super::*;
use crate::editor::{
    content::{fold, placement_icon},
    icons,
    inspect::caption,
};
use egui::{Align2, Button, CursorIcon, FontId, Rect, Response, Sense, Stroke, StrokeKind};
use std::collections::BTreeSet;

impl Level {
    pub(super) fn content(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        action: &mut Option<Action>,
        assets: &mut Content,
    ) {
        ui.spacing_mut().item_spacing = vec2(4., 3.);
        ui.spacing_mut().button_padding.x = 5.;
        // An almost collapsed side dock can be shorter than the two toolbars.
        // Let those scroll out of the way instead of covering the only row.
        if ui.available_height() < 84. {
            ScrollArea::vertical()
                .id_salt("short-project-browser")
                .min_scrolled_height(0.)
                .show(ui, |ui| {
                    self.placement_bar(ui, l, editing, action, assets);
                    ui.set_min_height(120.);
                    self.model_browser(ui, l, editing, assets);
                });
        } else {
            self.placement_bar(ui, l, editing, action, assets);
            self.model_browser(ui, l, editing, assets);
        }
    }

    fn placement_bar(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        action: &mut Option<Action>,
        assets: &mut Content,
    ) {
        let w = ui.available_width();
        let compact = w < 550.;
        let dirty = self.dirty();
        ui.horizontal(|ui| {
            if w < 220. {
                ui.spacing_mut().item_spacing.x = 2.;
                ui.spacing_mut().button_padding.x = 3.;
            }
            ui.add_enabled_ui(editing, |ui| {
                if w >= 624. {
                    ui.label(
                        Text::new(l.t("YERLEŞTİR", "PLACE"))
                            .font(bold(10.5))
                            .color(MUTED),
                    );
                }
                for (label, item) in [
                    (l.t("Küp", "Cube"), PlaceKind::Object(SpawnKind::Box)),
                    (l.t("Küre", "Sphere"), PlaceKind::Object(SpawnKind::Sphere)),
                    (l.t("Nokta", "Point"), PlaceKind::Light(LightKind::Point)),
                    ("Spot", PlaceKind::Light(LightKind::Spot)),
                ] {
                    let width = if w < 446. { 24. } else { 68. };
                    let r = tile(ui, label, vec2(width, 24.));
                    let rect = r.rect.shrink(2.);
                    placement_icon(
                        ui.painter(),
                        Rect::from_min_size(rect.min, vec2(20., 20.)),
                        Some(&item),
                    );
                    if width > 24. {
                        let mut text = rect;
                        text.min.x += 24.;
                        caption(ui, text, label, FontId::proportional(12.), TEXT);
                    }
                    let r = r.on_hover_ui(|ui| {
                        ui.strong(label);
                        if matches!(item, PlaceKind::Object(_)) {
                            ui.colored_label(
                                GREEN,
                                l.t("Sabit çarpışma açık", "Fixed collision enabled"),
                            );
                        }
                        ui.label(gesture(l));
                    });
                    assets.placement(r, label, || item);
                }
                let vehicle = l.t("+ Araç", "+ Vehicle");
                if ui
                    .button(
                        Text::new(if w < 220. {
                            l.t("Araç", "Vehicle")
                        } else {
                            vehicle
                        })
                        .color(GREEN),
                    )
                    .on_hover_text(l.t("Araç ekle", "Add vehicle"))
                    .clicked()
                {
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
                    self.show_details = true;
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let title = if w < 446. {
                    "•••"
                } else {
                    l.t("Proje ▾", "Project ▾")
                };
                ui.menu_button(title, |ui| {
                    ui.strong(&self.source.title);
                    ui.label(format!("scenes/{}.luma.scene.json", self.source.key));
                    ui.separator();
                    if ui.button(l.t("Projeler", "Projects")).clicked() {
                        *action = Some(Action::Projects);
                        ui.close();
                    }
                    if dirty
                        && ui
                            .button(l.t("Değişiklikleri göster", "Review changes"))
                            .clicked()
                    {
                        self.reviewing = true;
                        ui.close();
                    }
                    if compact && self.project_tools(ui, l, editing, action) {
                        ui.close();
                    }
                })
                .response
                .on_hover_text(l.t("Proje işlemleri", "Project actions"));
                if !compact {
                    self.project_tools(ui, l, editing, action);
                }
                if dirty
                    && w >= 820.
                    && ui
                        .button(Text::new(l.t("Değişiklikler", "Changes")).color(WARM))
                        .clicked()
                {
                    self.reviewing = true;
                }
            });
        });
    }

    fn project_tools(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        action: &mut Option<Action>,
    ) -> bool {
        if ui
            .add_enabled(editing, Button::new(l.t("Girdiler", "Input")))
            .clicked()
        {
            *action = Some(Action::Inputs);
            return true;
        }
        if ui
            .add_enabled(editing, Button::new(Text::new("PCG").color(BLUE)))
            .on_hover_text(l.t(
                "Modelleri bir alana veya çizgiye dağıt",
                "Scatter models across an area or along a path",
            ))
            .clicked()
        {
            self.distribute(None);
            return true;
        }
        false
    }

    fn model_browser(&mut self, ui: &mut Ui, l: Lang, editing: bool, assets: &mut Content) {
        let id = ui.make_persistent_id("project-content-list");
        let mut list = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        let width = ui.available_width();
        self.thumbnails.update(&self.source.root, ui.ctx());
        let models = &self.source.models;
        let files = ui
            .horizontal(|ui| {
                let folder = egui::Atom::custom(ui.id().with("folder"), vec2(14., 14.));
                let folders = if width < 286. {
                    "▾"
                } else {
                    l.t("Modeller ▾", "Models ▾")
                };
                let button = ui
                    .menu_button((folder, folders), |ui| {
                        if ui
                            .selectable_label(
                                self.filter.is_empty(),
                                l.t("Tüm modeller", "All models"),
                            )
                            .clicked()
                        {
                            self.filter.clear();
                            ui.close();
                        }
                        ui.separator();
                        let dirs = models
                            .iter()
                            .filter_map(|f| f.rsplit_once('/').map(|(dir, _)| dir))
                            .collect::<BTreeSet<_>>();
                        ScrollArea::vertical().max_height(260.).show(ui, |ui| {
                            for dir in dirs {
                                let path = format!("{dir}/");
                                if ui.selectable_label(self.filter == path, &path).clicked() {
                                    self.filter = path;
                                    ui.close();
                                }
                            }
                        });
                    })
                    .response
                    .on_hover_text(l.t("Klasöre göre süz", "Filter by folder"));
                icons::tab(
                    ui.painter(),
                    button.rect.left_center() + vec2(12., 0.),
                    Tab::Content,
                    WARM,
                );
                let room = (ui.available_width() - if width >= 400. { 153. } else { 80. }).max(20.);
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text(l.t("Model veya klasör ara", "Search models or folders"))
                        .desired_width(room),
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
                let files = matching(models, self.filter.trim());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let toggle = if list {
                        l.t("Izgara", "Grid")
                    } else {
                        l.t("Liste", "List")
                    };
                    if ui.button(toggle).clicked() {
                        list = !list;
                        ui.data_mut(|d| d.insert_temp(id, list));
                    }
                    if width >= 400. {
                        ui.label(
                            Text::new(format!("{} / {}", files.len(), models.len()))
                                .color(MUTED)
                                .size(11.5),
                        )
                        .on_hover_text(l.t(
                            "Eşleşen ve toplam model sayısı",
                            "Matching and total models",
                        ));
                    }
                });
                files
            })
            .inner;
        let mut uses = HashMap::new();
        for path in self.current.doc.nodes.iter().flat_map(Node::assets) {
            *uses.entry(path).or_insert(0usize) += 1;
        }
        let columns = if list {
            1
        } else {
            ((width / 176.).floor() as usize).max(1)
        };
        let height = if list { 26. } else { 50. };
        let scroll = ScrollArea::vertical()
            .id_salt(("project-content", &self.source.root, &self.filter, list))
            .auto_shrink([false; 2])
            .min_scrolled_height(0.);
        if files.is_empty() {
            scroll.show(ui, |ui| {
                ui.colored_label(
                    MUTED,
                    if models.is_empty() {
                        l.t(
                            "Modelleri Game.json içindeki assets listesine ekleyin.",
                            "Register models in the assets list in Game.json.",
                        )
                    } else {
                        l.t("Eşleşen model yok.", "No matching models.")
                    },
                );
            });
            return;
        }
        let mut folder = None;
        scroll.show_rows(ui, height, files.len().div_ceil(columns), |ui, rows| {
            let cell = ((ui.available_width() + 4.) / columns as f32).floor() - 4.;
            for row in rows {
                ui.horizontal(|ui| {
                    for &file in files.iter().skip(row * columns).take(columns) {
                        let count = uses.get(file).copied().unwrap_or_default();
                        let preview = self.thumbnails.visible(file);
                        let r = ui
                            .add_enabled_ui(editing, |ui| {
                                model_tile(ui, file, vec2(cell, height), count, list, preview)
                            })
                            .inner;
                        let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
                        r.context_menu(|ui| {
                            if ui.button(l.t("Yolu kopyala", "Copy path")).clicked() {
                                ui.ctx().copy_text(file.to_owned());
                                ui.close();
                            }
                            if ui
                                .button(l.t("Bu klasörü göster", "Show this folder"))
                                .clicked()
                            {
                                folder = Some(format!("{dir}/"));
                                ui.close();
                            }
                        });
                        let r = r.on_hover_ui(|ui| {
                            if let Some(thumb) = preview {
                                ui.image((thumb.texture.id(), vec2(144., 144.)));
                                ui.label(format!(
                                    "{} {}",
                                    thumb.triangles,
                                    l.t("üçgen", "triangles")
                                ));
                            }
                            ui.strong(file);
                            ui.label(format!(
                                "{} · {count}",
                                l.t("Sahnedeki kullanım", "Scene references")
                            ));
                            ui.colored_label(
                                WARM,
                                l.t(
                                    "Yeni modelin çarpışması kapalı",
                                    "New models have collision off",
                                ),
                            );
                            ui.label(gesture(l));
                        });
                        assets.placement(r, name, || {
                            PlaceKind::Object(SpawnKind::Model {
                                path: file.to_owned(),
                            })
                        });
                    }
                });
            }
        });
        if let Some(path) = folder {
            self.filter = path;
        }
    }
}

fn model_tile(
    ui: &mut Ui,
    file: &str,
    size: egui::Vec2,
    count: usize,
    list: bool,
    preview: Option<&thumbnails::Thumbnail>,
) -> Response {
    let r = tile(ui, file, size);
    let mut text = r.rect.shrink2(vec2(7., 0.));
    let side = if list { 22. } else { 42. };
    let area = Rect::from_center_size(
        text.left_center() + vec2(side / 2., 0.),
        egui::Vec2::splat(side),
    );
    if let Some(img) = preview {
        ui.painter()
            .rect_filled(area, 3, Color32::from_rgb(43, 48, 57));
        ui.painter().image(
            img.texture.id(),
            area,
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
    } else {
        placement_icon(ui.painter(), area, None);
    }
    text.min.x += side + 8.;
    if count > 0 {
        let bounds = ui.painter().text(
            text.right_center(),
            Align2::RIGHT_CENTER,
            format!("×{count}"),
            FontId::proportional(11.),
            GREEN,
        );
        text.max.x -= bounds.width() + 5.;
    }
    if list {
        caption(ui, text, file, FontId::proportional(12.), TEXT);
    } else {
        let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
        caption(ui, text.translate(vec2(0., -8.)), name, bold(12.), TEXT);
        caption(
            ui,
            text.translate(vec2(0., 9.)),
            dir.rsplit('/').next().unwrap_or(dir),
            FontId::proportional(11.),
            MUTED,
        );
    }
    r
}

fn gesture(l: Lang) -> &'static str {
    l.t(
        "Görünüme sürükle veya merkeze eklemek için tıkla",
        "Drag into the viewport or click to add at its centre",
    )
}

fn tile(ui: &mut Ui, label: &str, size: egui::Vec2) -> Response {
    let (_, rect) = ui.allocate_space(size);
    let r = ui
        .interact(rect, ui.id().with(label), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::Grab);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    let active = r.hovered() || r.has_focus();
    ui.painter().rect(
        rect,
        4,
        if active { HOVER } else { FIELD },
        Stroke::new(1., if active { BLUE } else { LINE }),
        StrokeKind::Inside,
    );
    r
}

fn matching<'a>(models: &'a [String], query: &str) -> Vec<&'a str> {
    // Keep exact path reveals (⌘B) and folder selections distinct even if
    // two different Unicode filenames have the same folded spelling.
    let exact = models.iter().any(|file| file == query);
    let folded = fold(query);
    models
        .iter()
        .map(String::as_str)
        .filter(|file| {
            if exact {
                *file == query
            } else if query.starts_with("assets/") && query.ends_with('/') {
                file.starts_with(query)
            } else {
                folded.is_empty() || fold(file).contains(&folded)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::matching;
    #[test]
    fn project_search_distinguishes_reveals_and_folders() {
        let files = [
            "assets/bir/çoğalt.glb",
            "assets/bir/cogalt.glb",
            "assets/iki/çoğalt.glb",
        ]
        .map(str::to_owned);
        assert_eq!(matching(&files, "cogalt").len(), 3);
        assert_eq!(matching(&files, "assets/bir/").len(), 2);
        assert_eq!(matching(&files, &files[0]), [files[0].as_str()]);
    }
}
