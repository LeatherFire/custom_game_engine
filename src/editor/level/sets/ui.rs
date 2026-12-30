//! Proje ağacında kişisel seçim listeleri.
use super::*;
use crate::editor::{content::fold, inspect::caption, theme::*};
use egui::{
    Align2, Button, Color32, FontId, Popup, PopupCloseBehavior, Rect, Response, RichText,
    ScrollArea, Sense, Stroke, TextEdit, Ui, vec2,
};

mod smart;
pub(super) use smart::RuleAction;

#[derive(Default)]
pub(super) struct Controls {
    smart: smart::Page,
    rules_tab: bool,
    name: String,
    search: String,
    rename: String,
    manage: Option<usize>,
    confirm: bool,
    message: Option<String>,
}

fn target(_ui: &Ui, _id: impl std::hash::Hash, _rect: Rect) {
    #[cfg(test)]
    _ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new(_id), _rect.intersect(_ui.clip_rect())));
}

fn bookmark(ui: &Ui, rect: Rect, color: Color32) {
    let c = rect.center();
    let path = [
        (-5., 7.),
        (-5., -6.),
        (5., -6.),
        (5., 7.),
        (0., 3.),
        (-5., 7.),
    ];
    ui.painter().line(
        path.map(|(x, y)| c + vec2(x, y)).to_vec(),
        Stroke::new(1.4, color),
    );
}
impl Level {
    pub(in crate::editor::level) fn sets_button(&mut self, ui: &Ui, rect: Rect, l: Lang) {
        let label = l.t("Kayıtlı seçimler", "Saved selections");
        let r = ui.interact(
            rect,
            ui.id().with((
                "sets-open",
                &self.source.root,
                &self.source.project_id,
                &self.source.key,
            )),
            Sense::click(),
        );
        target(ui, "sets-open", rect);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        let popup = Popup::from_toggle_button_response(&r);
        let active = popup.is_open();
        let count = self.sets.entries.len() + self.rules.entries.len();
        let tint = if active || count > 0 { BLUE } else { TEXT };
        ui.painter().rect_filled(
            rect,
            4,
            if active {
                BLUE.gamma_multiply(0.22)
            } else if r.hovered() || r.has_focus() {
                HOVER
            } else {
                FIELD
            },
        );
        let wide = rect.width() > 34.;
        bookmark(
            ui,
            if wide {
                rect.with_max_x(rect.left() + 23.)
            } else {
                rect
            },
            tint,
        );
        if wide {
            ui.painter().text(
                rect.center() + vec2(10., 0.),
                Align2::CENTER_CENTER,
                if count > 99 {
                    "99+".into()
                } else {
                    count.to_string()
                },
                bold(11.),
                tint,
            );
        }
        r.on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(label);
        let width = (ui.ctx().screen_rect().width() - 40.).clamp(260., 344.);
        let mut controls = std::mem::take(&mut self.sets.controls);
        let shown = popup
            .width(width)
            .align(egui::emath::RectAlign::BOTTOM_END)
            .gap(5.)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = vec2(5., 5.);
                ui.spacing_mut().interact_size.y = 25.;
                controls.draw(ui, self, l)
            });
        if let Some(shown) = shown {
            if let Some(action) = shown.inner {
                controls.message = None;
                match action {
                    Command::Rule(cmd) => controls.smart.handle(cmd, self, l),
                    Command::Recall(i, add) => {
                        if let Some(state) = self.recall_set(i, add) {
                            if state.available == 0 {
                                controls.message = Some(
                                    l.t(
                                        "Seçilebilir üye yok. Seçim korundu.",
                                        "No available members. Selection kept.",
                                    )
                                    .to_owned(),
                                );
                            } else {
                                self.sets.recalled = true;
                            }
                        }
                    }
                    cmd => {
                        let created = matches!(cmd, Command::Create(_));
                        let deleted = matches!(cmd, Command::Delete(_));
                        let renamed = matches!(cmd, Command::Rename(..));
                        match self.sets.change(cmd, self.current.selection_snapshot(), l) {
                            Err(msg) => controls.message = Some(msg),
                            Ok(()) => {
                                if created {
                                    controls.name.clear();
                                }
                                if created || renamed {
                                    controls.search.clear();
                                }
                                if created || deleted {
                                    controls.manage = None;
                                }
                                controls.confirm = false;
                            }
                        }
                    }
                }
                ui.ctx().request_repaint();
            }
            self.sets.controls = controls;
        } else if controls.smart.keep_draft() {
            // A new parent must be saved through the document toolbar before
            // the rule can be stored. Keep its draft in this Level only.
            self.sets.controls.smart = controls.smart;
            self.sets.controls.rules_tab = controls.rules_tab;
        }
    }
}

fn summary(s: Status, l: Lang) -> String {
    let mut parts = vec![];
    for (n, tag) in [
        (s.hidden, l.t("gizli", "hidden")),
        (s.locked, l.t("kilitli", "locked")),
        (s.missing, l.t("silinmiş", "missing")),
        (s.outside, l.t("yalıtım dışında", "outside isolation")),
    ] {
        if n > 0 {
            parts.push(format!("{n} {tag}"));
        }
    }
    parts.join("   ·   ")
}
fn submit(ui: &mut Ui, l: Lang, text: &mut String, rename: bool, enabled: bool) -> bool {
    ui.horizontal(|ui| {
        let input = if rename { "sets-rename" } else { "sets-name" };
        let save = if rename {
            "sets-rename-save"
        } else {
            "sets-save"
        };
        let width = if rename { 98. } else { 78. };
        let edit = ui.add_sized(
            [ui.available_width() - width - 5., 26.],
            TextEdit::singleline(text)
                .id_salt(input)
                .char_limit(64)
                .hint_text(if rename {
                    l.t("Yeni ad", "New name")
                } else {
                    l.t("Seçime ad ver", "Name this selection")
                }),
        );
        target(ui, input, edit.rect);
        let title = if rename {
            l.t("Adı değiştir", "Rename")
        } else {
            l.t("Kaydet", "Save")
        };
        let valid = enabled && !text.trim().is_empty();
        let button = ui.add_enabled(valid, Button::new(title).min_size(vec2(width, 26.)));
        target(ui, save, button.rect);
        button.clicked()
            || valid && edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
    })
    .inner
}

fn button(ui: &Ui, rect: Rect, id: impl std::hash::Hash + Copy, title: &str) -> Response {
    let r = ui.interact(rect, ui.id().with(id), Sense::click());
    target(ui, id, rect);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 4, HOVER);
    }
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(title)
}

impl Controls {
    fn draw(&mut self, ui: &mut Ui, level: &Level, l: Lang) -> Option<Command> {
        let sets = &level.sets;
        let mut action = None;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(l.t("Kayıtlı seçimler", "Saved selections"))
                    .font(bold(14.))
                    .color(TEXT),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        level.selection_count(),
                        l.t("seçili", "selected")
                    ))
                    .color(BLUE)
                    .size(12.),
                );
            });
        });
        ui.small(l.t("Bu Mac’te, bu sahneye özel", "For this scene on this Mac"));
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 5.) / 2.;
            for (tab, label, count, key) in [
                (
                    false,
                    l.t("Listeler", "Lists"),
                    sets.entries.len(),
                    "sets-tab",
                ),
                (
                    true,
                    l.t("Kurallar", "Rules"),
                    level.rules.entries.len(),
                    "rules-tab",
                ),
            ] {
                let selected = self.rules_tab == tab;
                let text = RichText::new(format!("{label}   {count}"))
                    .font(bold(12.))
                    .color(if selected { BLUE } else { TEXT });
                let r = ui.add_sized(
                    [w, 27.],
                    Button::new(text).fill(if selected {
                        BLUE.gamma_multiply(0.17)
                    } else {
                        FIELD
                    }),
                );
                target(ui, key, r.rect);
                if r.clicked() {
                    self.rules_tab = tab;
                    self.confirm = false;
                    self.smart.cancel_confirmation();
                }
            }
        });
        if self.rules_tab {
            return self.smart.draw(ui, level, l).map(Command::Rule);
        }
        if let Some(error) = &sets.error {
            ui.colored_label(
                WARM,
                l.t(
                    "Kayıt okunamadı. Dosya korundu.",
                    "Cannot read lists. The file was preserved.",
                ),
            );
            ui.label(error);
            return None;
        }
        if submit(ui, l, &mut self.name, false, level.selection_count() > 0) {
            action = Some(Command::Create(self.name.clone()));
        }
        if let Some(message) = &self.message {
            ui.colored_label(WARM, message);
        }
        if let Some(error) = &sets.write_error {
            ui.colored_label(
                WARM,
                l.t(
                    "Sahne kaydedildi. Listeler yalnız bu pencerede değişti.",
                    "Scene saved. List changes are only in this window.",
                ),
            )
            .on_hover_text(error);
            if ui
                .button(l.t("Yazmayı yeniden dene", "Retry saving lists"))
                .clicked()
            {
                action = Some(Command::Retry);
            }
        } else if sets.pending {
            ui.colored_label(
                WARM,
                l.t(
                    "Yeni nesneler sahne kaydedilince saklanır.",
                    "New objects are kept when you save the scene.",
                ),
            );
        }
        ui.separator();
        if sets.entries.is_empty() {
            ui.label(
                RichText::new(l.t(
                    "Ağaçtan veya sahneden nesneleri seçip listeyi kaydet.",
                    "Select objects in the tree or viewport and save the list.",
                ))
                .color(MUTED),
            );
            return action;
        }
        if sets.entries.len() > 5 {
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .desired_width(f32::INFINITY)
                    .hint_text(l.t("Listelerde ara", "Find a list")),
            );
        } else {
            self.search.clear();
        }
        let filter = fold(self.search.trim());
        let index = members(level);
        let chosen = level.current.selected_ids();
        let height = (ui.ctx().screen_rect().height() - 269.).clamp(112., 438.);
        ScrollArea::vertical()
            .id_salt("sets")
            // egui remembers the collapsed popup size. Let the list grow
            // to the window limit when opening member controls.
            .min_scrolled_height(height)
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let mut found = false;
                for (i, set) in sets.entries.iter().enumerate() {
                    if !filter.is_empty() && !fold(&set.name).contains(&filter) {
                        continue;
                    }
                    found = true;
                    let s = set.status(&index);
                    let selected = s.available > 0
                        && set
                            .members
                            .iter()
                            .filter(|id| index.get(id.as_str()).is_some_and(|m| m.available()))
                            .map(String::as_str)
                            .eq(chosen.iter().copied());
                    let more = self.manage == Some(i);
                    let (row, _) = ui.allocate_exact_size(
                        vec2(
                            ui.available_width() - 9.,
                            if s.available == set.members.len() {
                                32.
                            } else {
                                51.
                            },
                        ),
                        Sense::hover(),
                    );
                    if selected || more {
                        ui.painter().rect_filled(
                            row,
                            4,
                            if selected {
                                BLUE.gamma_multiply(0.16)
                            } else {
                                FIELD
                            },
                        );
                    }
                    let top = row.with_max_y(row.top() + 32.);
                    let menu = top.with_min_x(top.right() - 28.);
                    let add = top
                        .with_min_x(menu.left() - 30.)
                        .with_max_x(menu.left() - 2.);
                    let recall = row.with_max_x(add.left() - 2.);
                    let r = button(
                        ui,
                        recall,
                        ("sets-recall", i),
                        &format!("{} · {}", l.t("Listeyi seç", "Select list"), set.name),
                    );
                    let plus = button(
                        ui,
                        add,
                        ("sets-add", i),
                        l.t("Mevcut seçime ekle", "Add to current selection"),
                    );
                    let toggle = button(
                        ui,
                        menu,
                        ("sets-more", i),
                        l.t("Üyeleri ve adı düzenle", "Manage members and name"),
                    );
                    let p = ui.painter();
                    let tint = if selected { BLUE } else { MUTED };
                    bookmark(ui, top.with_max_x(top.left() + 25.), tint);
                    let count = if set.members.len() == s.available {
                        s.available.to_string()
                    } else {
                        format!("{}/{}", s.available, set.members.len())
                    };
                    let num = p.text(
                        egui::pos2(recall.right() - 6., top.center().y),
                        Align2::RIGHT_CENTER,
                        count,
                        bold(11.),
                        if s.available < set.members.len() {
                            WARM
                        } else {
                            tint
                        },
                    );
                    caption(
                        ui,
                        top.with_min_x(top.left() + 26.).with_max_x(num.left() - 6.),
                        &set.name,
                        bold(12.5),
                        if selected { BLUE } else { TEXT },
                    );
                    if s.available < set.members.len() {
                        caption(
                            ui,
                            recall
                                .with_min_x(recall.left() + 9.)
                                .with_min_y(recall.top() + 28.),
                            &summary(s, l),
                            FontId::proportional(11.),
                            WARM,
                        );
                    }
                    let pen = Stroke::new(1.5, BLUE);
                    for d in [vec2(5., 0.), vec2(0., 5.)] {
                        p.line_segment([add.center() - d, add.center() + d], pen);
                    }
                    for dx in [-5., 0., 5.] {
                        p.circle_filled(
                            menu.center() + vec2(dx, 0.),
                            1.45,
                            if more { BLUE } else { TEXT },
                        );
                    }
                    if r.clicked() || plus.clicked() {
                        action = Some(Command::Recall(i, plus.clicked()));
                        self.confirm = false;
                    }
                    if toggle.clicked() {
                        self.manage = (!more).then_some(i);
                        self.rename = set.name.clone();
                        self.confirm = false;
                        self.message = None;
                    }
                    if self.manage == Some(i) {
                        ui.push_id(i, |ui| {
                            if let Some(cmd) = self.manage_set(ui, level, i, &index, l) {
                                action = Some(cmd);
                            }
                        });
                    }
                }
                if !found {
                    ui.label(l.t("Liste bulunamadı", "No matching lists"));
                }
            });
        action
    }

    fn manage_set(
        &mut self,
        ui: &mut Ui,
        level: &Level,
        i: usize,
        index: &HashMap<&str, Member>,
        l: Lang,
    ) -> Option<Command> {
        let set = &level.sets.entries[i];
        let mut action = None;
        egui::Frame::new()
            .fill(FIELD)
            .corner_radius(5)
            .inner_margin(8.)
            .show(ui, |ui| {
                ui.set_width((ui.available_width() - 9.).max(200.));
                let renamed = self.rename.trim() != set.name;
                if submit(ui, l, &mut self.rename, true, renamed) {
                    action = Some(Command::Rename(i, self.rename.clone()));
                }
                let selected = level.current.selected_ids();
                let old: HashSet<_> = set.members.iter().map(String::as_str).collect();
                let include = selected.iter().any(|id| !old.contains(id));
                let exclude = selected.iter().any(|id| old.contains(id));
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 5.) * 0.5;
                    for (can, key, title, cmd) in [
                        (
                            include,
                            "sets-include",
                            l.t("+ Seçilileri ekle", "+ Add selected"),
                            Command::Include(i),
                        ),
                        (
                            exclude,
                            "sets-exclude",
                            l.t("− Seçilileri çıkar", "− Remove selected"),
                            Command::Exclude(i),
                        ),
                    ] {
                        let r = ui.add_enabled(can, Button::new(title).min_size(vec2(w, 25.)));
                        target(ui, key, r.rect);
                        if r.clicked() {
                            action = Some(cmd);
                        }
                    }
                });
                ui.separator();
                ui.small(format!(
                    "{}   ·   {}",
                    l.t("Üyeler", "Members"),
                    set.members.len()
                ));
                ScrollArea::vertical()
                    .id_salt("members")
                    .min_scrolled_height(146.)
                    .max_height(146.)
                    .auto_shrink([false, true])
                    .show_rows(ui, 22., set.members.len(), |ui, range| {
                        for k in range {
                            let id = &set.members[k];
                            let (rect, _) = ui.allocate_exact_size(
                                vec2(ui.available_width() - 8., 22.),
                                Sense::hover(),
                            );
                            let remove = rect.with_min_x(rect.right() - 21.);
                            if set.members.len() > 1 {
                                let r = button(
                                    ui,
                                    remove,
                                    ("sets-remove", i, k),
                                    l.t("Üyeyi listeden çıkar", "Remove member from list"),
                                );
                                ui.painter().text(
                                    remove.center(),
                                    Align2::CENTER_CENTER,
                                    "×",
                                    bold(15.),
                                    MUTED,
                                );
                                if r.clicked() {
                                    action = Some(Command::Remove(i, k));
                                }
                            }
                            let (name, status, tint) = if let Some(m) = index.get(id.as_str()) {
                                let node = &level.current.doc.nodes[m.index];
                                let name = if node.name.is_empty() { id } else { &node.name };
                                let (status, tint) = m.tag(l, !level.sets.stable.contains(id));
                                (name, status, tint)
                            } else {
                                (id, l.t("Silinmiş", "Missing").to_string(), WARM)
                            };
                            let area = rect.with_max_x(remove.left() - 5.);
                            let split = area.right() - (area.width() * 0.48).min(132.);
                            let info =
                                ui.interact(area, ui.id().with(("member", k)), Sense::hover());
                            let font = FontId::proportional(11.5);
                            let w = ui
                                .painter()
                                .layout_no_wrap(status.clone(), font.clone(), tint)
                                .size()
                                .x;
                            let x = (area.right() - w - 1.).max(split);
                            caption(ui, area.with_min_x(x), &status, font, tint);
                            caption(
                                ui,
                                area.with_max_x(x - 8.),
                                name,
                                FontId::proportional(12.),
                                TEXT,
                            );
                            info.on_hover_text(format!("{name}\n{id} · {status}"));
                        }
                    });
                ui.separator();
                if self.confirm {
                    ui.label(l.t(
                        "Yalnızca liste silinecek. Nesneler korunur.",
                        "Only the list will be deleted. Objects stay in the scene.",
                    ));
                    ui.horizontal(|ui| {
                        let cancel = ui.button(l.t("Vazgeç", "Cancel"));
                        target(ui, "sets-cancel", cancel.rect);
                        if cancel.clicked() {
                            self.confirm = false;
                        }
                        let r = ui.button(
                            RichText::new(l.t("Silmeyi onayla", "Confirm deletion")).color(WARM),
                        );
                        target(ui, "sets-confirm", r.rect);
                        if r.clicked() {
                            action = Some(Command::Delete(i));
                        }
                    });
                } else {
                    let r =
                        ui.button(RichText::new(l.t("Listeyi sil…", "Delete list…")).color(WARM));
                    target(ui, "sets-delete", r.rect);
                    if r.clicked() {
                        self.confirm = true;
                    }
                }
            });
        action
    }
}

impl Member {
    fn tag(self, l: Lang, pending: bool) -> (String, Color32) {
        let mut flags = vec![];
        if self.hidden {
            flags.push(l.t("Gizli", "Hidden"));
        }
        if self.locked {
            flags.push(l.t("Kilitli", "Locked"));
        }
        if self.outside {
            flags.push(l.t("Dışarıda", "Isolated out"));
        }
        if pending {
            flags.push(l.t("Geçici", "Pending"));
        }
        if flags.is_empty() {
            (l.t("Hazır", "Ready").to_string(), GREEN)
        } else {
            (flags.join(" · "), WARM)
        }
    }
}
