//! UI16 · Katalog, seçili örnek ve kaynak işlemlerinin native paneli.
//! Disk okuması ve belge değişikliği yalnızca istek işlenirken yapılır.
use super::{Level, Panel, Request};
use crate::editor::{
    content::{Content, PlaceKind, fold, project_tile},
    inspect::caption,
    theme::*,
};
use egui::{Button, Response, RichText, ScrollArea, Stroke, TextEdit, Ui, vec2};
use luma_engine::document::valid_id;
use std::collections::HashMap;

#[derive(Default)]
pub(in crate::editor::level) struct Controls {
    pub(in crate::editor::level) open: bool,
    search: String,
    exact: bool,
    draft: Option<String>,
    focus: bool,
}

impl Controls {
    pub(super) fn created(&mut self) {
        self.draft = None;
        self.search.clear();
        self.exact = false;
    }
}

fn target(_ui: &Ui, _id: impl std::hash::Hash, _r: &Response) {
    #[cfg(test)]
    _ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new(_id), _r.rect.intersect(_ui.clip_rect())));
}

// Two stacked planes distinguish a linked group from the primitive cube.
fn symbol(ui: &Ui, at: egui::Pos2, scale: f32) {
    let point = |x, y| at + vec2(x, y) * scale;
    let top = [
        point(-7., -3.),
        point(0., -7.),
        point(7., -3.),
        point(0., 1.),
    ];
    ui.painter().add(egui::Shape::convex_polygon(
        top.to_vec(),
        BLUE.gamma_multiply(0.3),
        Stroke::new(1.3, BLUE),
    ));
    for y in [0., 3.] {
        ui.painter().line(
            vec![point(-7., y), point(0., y + 4.), point(7., y)],
            Stroke::new(1.3, BLUE),
        );
    }
}

impl Panel {
    pub(in crate::editor::level) fn content_height(&self, width: f32) -> f32 {
        if self.controls.open
            && (width < 464. || self.controls.draft.is_some() || self.error.is_some())
        {
            138.
        } else {
            84.
        }
    }

    pub(in crate::editor::level) fn tab(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        width: f32,
        editing: bool,
    ) {
        let label = l.t("Şablonlar", "Prefabs");
        let icon = egui::Atom::custom(ui.id().with("prefab-icon"), vec2(16., 16.));
        let compact = width < 360.;
        let button = if compact {
            Button::new(icon)
        } else {
            Button::new((icon, label))
        };
        let r = ui
            .add_enabled(editing, button.selected(self.controls.open))
            .on_hover_text(label);
        target(ui, "prefab-tab", &r);
        symbol(
            ui,
            if compact {
                r.rect.center()
            } else {
                r.rect.left_center() + vec2(13., 0.)
            },
            0.92,
        );
        if r.clicked() && !self.controls.open {
            self.controls.open = true;
            self.request.get_or_insert(Request::Refresh);
        }
    }

    fn search(&mut self, ui: &mut Ui, l: Lang) {
        let room = (ui.available_width() - 34.).max(32.);
        let field = ui.add(
            TextEdit::singleline(&mut self.controls.search)
                .hint_text(l.t("Şablon ara", "Search prefabs"))
                .desired_width(room),
        );
        target(ui, "prefab-search", &field);
        if field.changed() {
            self.controls.exact = false;
        }
        if std::mem::take(&mut self.controls.focus) {
            field.request_focus();
        }
        if !self.controls.search.is_empty()
            && ui
                .small_button("×")
                .on_hover_text(l.t("Temizle", "Clear"))
                .clicked()
        {
            self.controls.search.clear();
            self.controls.exact = false;
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, l: Lang, editing: bool, selected: bool) {
        let width = ui.available_width();
        let split = width < 464.;
        let creating = self.controls.draft.is_some();
        ui.horizontal(|ui| {
            if ui.button(l.t("Modeller", "Models")).clicked() {
                self.controls.open = false;
            }
            self.tab(ui, l, width, editing);
            if !split && !creating {
                let w = (ui.available_width() - 156.).max(50.);
                ui.allocate_ui(vec2(w, 22.), |ui| {
                    ui.set_width(w);
                    self.search(ui, l);
                });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if creating {
                    if ui.button(l.t("Vazgeç", "Cancel")).clicked() {
                        self.controls.draft = None;
                    }
                    return;
                }
                let label = l.t("+ Seçimden", "+ From selection");
                let create = ui
                    .add_enabled(
                        editing && selected,
                        Button::new(
                            RichText::new(if width < 292. { "+" } else { label }).color(GREEN),
                        ),
                    )
                    .on_hover_text(l.t(
                        "Seçimden şablon oluştur",
                        "Create a prefab from the selection",
                    ))
                    .on_disabled_hover_text(l.t(
                        "Düzenleme modunda bir nesne veya grup seçin.",
                        "Select objects or a group in Edit mode.",
                    ));
                target(ui, "prefab-new", &create);
                if create.clicked() {
                    self.controls.draft = Some(String::new());
                    self.controls.focus = true;
                }
                let refresh = ui
                    .add_enabled(
                        editing,
                        Button::new(if width < 292. {
                            "↻"
                        } else {
                            l.t("Yenile", "Refresh")
                        }),
                    )
                    .on_hover_text(l.t(
                        "Şablon klasörünü yeniden tara",
                        "Scan the prefab folder again",
                    ));
                target(ui, "prefab-refresh", &refresh);
                if refresh.clicked() {
                    self.request.get_or_insert(Request::Refresh);
                }
            });
        });
        if self.controls.draft.is_some() {
            self.create_form(ui, l, editing && selected);
        } else if split {
            ui.horizontal(|ui| self.search(ui, l));
        }
        if let Some(error) = &self.error {
            ui.add(egui::Label::new(RichText::new(error).color(WARM)).truncate())
                .on_hover_text(error);
        }
    }

    fn create_form(&mut self, ui: &mut Ui, l: Lang, enabled: bool) {
        let Some(key) = &mut self.controls.draft else {
            return;
        };
        let rule = l.t(
            "1–80 karakter · A–Z, a–z, 0–9, _ veya - kullanın. Harf veya rakamla başlayın.",
            "1–80 characters · A–Z, a–z, 0–9, _ or -. Start with a letter or number.",
        );
        let warning = ui
            .horizontal(|ui| {
                let edit = ui
                    .add(
                        TextEdit::singleline(key)
                            .id_salt("prefab-key")
                            .hint_text(l.t("Şablon adı", "Prefab name"))
                            .desired_width((ui.available_width() - 76.).max(32.)),
                    )
                    .on_hover_text(rule);
                target(ui, "prefab-key", &edit);
                if std::mem::take(&mut self.controls.focus) {
                    edit.request_focus();
                }
                let duplicate = self.keys.iter().any(|k| k.eq_ignore_ascii_case(key));
                let valid = enabled && valid_id(key) && !duplicate;
                let save = ui.add_enabled(
                    valid,
                    Button::new(RichText::new(l.t("Oluştur", "Create")).color(GREEN)),
                );
                target(ui, "prefab-create", &save);
                if save.clicked()
                    || valid && edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    self.request = Some(Request::Create(key.clone()));
                }
                if !enabled {
                    Some(l.t(
                        "Önce düzenleme modunda seçim yapın.",
                        "Make a selection in Edit mode.",
                    ))
                } else if duplicate {
                    Some(l.t("Bu ad kullanılıyor.", "Name already in use."))
                } else {
                    (!key.is_empty() && !valid_id(key)).then_some(rule)
                }
            })
            .inner;
        if let Some(message) = warning {
            ui.add(egui::Label::new(RichText::new(message).color(WARM)).truncate())
                .on_hover_text(message);
        }
    }
}

impl Level {
    pub(in crate::editor) fn show_models(&mut self) {
        self.prefabs.controls.open = false;
    }

    pub(in crate::editor) fn reveal_prefab(&mut self, key: String) {
        let panel = &mut self.prefabs;
        panel.controls.open = true;
        panel.controls.search = key;
        panel.controls.exact = true;
        panel.request.get_or_insert(Request::Refresh);
    }

    pub(in crate::editor::level) fn prefab_browser(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        assets: &mut Content,
    ) {
        let panel = &mut self.prefabs;
        if std::mem::take(&mut self.find_model) {
            panel.controls.focus = true;
        }
        panel.toolbar(ui, l, editing, self.current.selected.is_some());
        let query = fold(panel.controls.search.trim());
        let keys = panel
            .keys
            .iter()
            .filter(|k| {
                if panel.controls.exact {
                    k.as_str() == panel.controls.search
                } else {
                    query.is_empty() || fold(k).contains(&query)
                }
            })
            .collect::<Vec<_>>();
        if keys.is_empty() {
            if panel.error.is_none() && panel.controls.draft.is_none() {
                ui.colored_label(
                    MUTED,
                    if panel.controls.exact {
                        l.t("Şablon kaynağı bulunamadı.", "Missing source prefab.")
                    } else if panel.keys.is_empty() {
                        l.t(
                            "Nesneleri seçip + Seçimden ile ilk şablonu oluşturun.",
                            "Select objects and use + From selection to create your first prefab.",
                        )
                    } else {
                        l.t("Eşleşen şablon yok.", "No matching prefabs.")
                    },
                );
            }
            return;
        }
        let mut counts = HashMap::new();
        for link in self
            .current
            .doc
            .nodes
            .iter()
            .filter_map(|n| n.prefab.as_deref())
        {
            *counts.entry(link.source.as_str()).or_insert(0usize) += 1;
        }
        let columns = ((ui.available_width() / 180.).floor() as usize).max(1);
        let height = 46.;
        ScrollArea::vertical()
            .id_salt((
                "prefab-grid",
                &self.source.root,
                &query,
                panel.controls.exact,
            ))
            .min_scrolled_height(0.)
            .auto_shrink([false; 2])
            .show_rows(ui, height, keys.len().div_ceil(columns), |ui, rows| {
                let width = ((ui.available_width() + 4.) / columns as f32).floor() - 4.;
                for row in rows {
                    ui.horizontal(|ui| {
                        for key in keys.iter().skip(row * columns).take(columns).copied() {
                            let count = counts.get(key.as_str()).copied().unwrap_or_default();
                            let r = ui
                                .add_enabled_ui(editing && panel.controls.draft.is_none(), |ui| {
                                    project_tile(ui, key, vec2(width, height))
                                })
                                .inner;
                            target(ui, ("prefab-tile", key), &r);
                            symbol(ui, r.rect.left_center() + vec2(23., 0.), 1.7);
                            let rect = r.rect.shrink(5.).with_min_x(r.rect.left() + 46.);
                            caption(ui, rect.translate(vec2(0., -8.)), key, bold(12.), TEXT);
                            let label = format!("{}   ·   {count}", l.t("Sahnede", "In scene"));
                            caption(
                                ui,
                                rect.translate(vec2(0., 8.)),
                                &label,
                                egui::FontId::proportional(11.),
                                if count == 0 { MUTED } else { GREEN },
                            );
                            let r = r.on_hover_ui(|ui| {
                                ui.strong(format!("prefabs/{key}.luma.prefab.json"));
                                ui.label(l.t(
                                    "Görünüme sürükle veya merkeze eklemek için tıkla.",
                                    "Drag into the viewport or click to place at its centre.",
                                ));
                            });
                            assets.placement(r, key, || PlaceKind::Prefab(key.clone()));
                        }
                    });
                }
            });
    }

    pub(in crate::editor::level) fn prefab_details(&mut self, ui: &mut Ui, l: Lang) {
        let Some(root) = self.prefab_root() else {
            return;
        };
        let Some(link) = &root.prefab else { return };
        let mut request = None;
        egui::Frame::new()
            .fill(FIELD)
            .corner_radius(4)
            .inner_margin(6)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (icon, _) = ui.allocate_exact_size(vec2(16., 16.), egui::Sense::hover());
                    symbol(ui, icon.center(), 1.);
                    ui.label(
                        RichText::new(l.t("Şablon", "Prefab"))
                            .color(BLUE)
                            .font(bold(12.)),
                    );
                    ui.add(egui::Label::new(&link.source).truncate())
                        .on_hover_text(format!("prefabs/{}.luma.prefab.json", link.source));
                });
                if self.current.selected.as_ref() != Some(&root.id) {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{}   ·   {}",
                                l.t("Örnek", "Instance"),
                                root.id
                            ))
                            .color(MUTED)
                            .size(11.),
                        )
                        .truncate(),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    let update = ui
                        .button(l.t("Değişiklikleri gör", "Review changes"))
                        .on_hover_text(l.t(
                            "Bu örneği ana şablonla karşılaştır",
                            "Compare this instance with the source prefab",
                        ));
                    target(ui, "prefab-update", &update);
                    if update.clicked() {
                        request = Some(Request::Update(root.id.clone()));
                    }
                    let publish = ui
                        .button(l.t("Kaynağa aktar", "Publish to prefab"))
                        .on_hover_text(l.t(
                            "Bu örnekteki değişiklikleri ana şablona aktar",
                            "Apply this instance’s changes to the source prefab",
                        ));
                    target(ui, "prefab-publish", &publish);
                    if publish.clicked() {
                        request = Some(Request::Publish(root.id.clone()));
                    }
                    let detach = ui
                        .button(RichText::new(l.t("Bağı kopar", "Unlink")).color(WARM))
                        .on_hover_text(l.t(
                            "Nesneler sahnede bağımsız kalsın",
                            "Keep the objects in the scene as independent nodes",
                        ));
                    target(ui, "prefab-detach", &detach);
                    if detach.clicked() {
                        request = Some(Request::Detach(root.id.clone()));
                    }
                });
            });
        if request.is_some() {
            self.prefabs.request = request;
        }
    }
}
