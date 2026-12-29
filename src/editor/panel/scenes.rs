//! Read the scene index once on open. Switching still goes through the
//! normal unsaved-changes guard, then reopens the file from the project.
use super::*;
use crate::editor::level::{Level, files};
use egui::{Key, RichText, ScrollArea, TextEdit};

#[derive(Default)]
pub(super) struct Picker {
    keys: Vec<String>,
    error: Option<String>,
    filter: String,
    focus: bool,
    cursor: usize,
}
impl Picker {
    pub(super) fn read(level: &Level) -> Self {
        match files::list(&level.source.root) {
            Ok(keys) => Self {
                cursor: keys
                    .iter()
                    .position(|k| k == &level.source.key)
                    .unwrap_or(0),
                keys,
                focus: true,
                ..Default::default()
            },
            Err(message) => Self {
                error: Some(message),
                ..Default::default()
            },
        }
    }
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        level: &mut Level,
        out: &mut Option<Action>,
    ) -> bool {
        ui.horizontal(|ui| {
            ui.label(RichText::new(l.t("Proje sahneleri", "Project scenes")).strong());
            ui.colored_label(MUTED, self.keys.len().to_string());
        });
        if let Some(err) = &self.error {
            ui.colored_label(WARM, err);
        } else {
            let first = std::mem::take(&mut self.focus);
            let field = ui.add(
                TextEdit::singleline(&mut self.filter)
                    .id_salt("project-scene-filter")
                    .desired_width(f32::INFINITY)
                    .hint_text(l.t("Sahne ara", "Search scenes")),
            );
            if first {
                field.request_focus();
            }
            let query = content::fold(self.filter.trim());
            let options: Vec<_> = self
                .keys
                .iter()
                .filter(|key| query.is_empty() || content::fold(key).contains(&query))
                .collect();
            let mut scroll = field.changed() || first;
            if field.changed() {
                self.cursor = 0;
            }
            if options.is_empty() {
                ui.colored_label(MUTED, l.t("Eşleşen sahne yok", "No matching scenes"));
            } else {
                let n = options.len();
                self.cursor = self.cursor.min(n - 1);
                let mut chosen = None;
                if field.has_focus() || field.lost_focus() {
                    for (key, step) in [(Key::ArrowUp, n - 1), (Key::ArrowDown, 1)] {
                        if ui.input(|i| i.key_pressed(key)) {
                            self.cursor = (self.cursor + step) % n;
                            scroll = true;
                        }
                    }
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        chosen = Some(options[self.cursor]);
                    }
                }
                ScrollArea::vertical()
                    .id_salt("project-scenes")
                    .max_height(242.)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (index, &key) in options.iter().enumerate() {
                            let active = key == &level.source.key;
                            let (area, response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 28.),
                                Sense::click(),
                            );
                            if response.hovered() || index == self.cursor {
                                ui.painter().rect_filled(
                                    area,
                                    4,
                                    if response.hovered() { HOVER } else { FIELD },
                                );
                            }
                            icons::tab(
                                ui.painter(),
                                area.left_center() + vec2(13., 0.),
                                Tab::Content,
                                if active { GREEN } else { MUTED },
                            );
                            crate::editor::inspect::caption(
                                ui,
                                Rect::from_min_max(
                                    area.min + vec2(28., 0.),
                                    area.max - vec2(if active { 70. } else { 6. }, 0.),
                                ),
                                key,
                                bold(12.5),
                                if active { GREEN } else { TEXT },
                            );
                            if active {
                                ui.painter().text(
                                    area.right_center() - vec2(9., 0.),
                                    Align2::RIGHT_CENTER,
                                    l.t("Açık", "Open"),
                                    bold(11.),
                                    GREEN,
                                );
                            }
                            if scroll && index == self.cursor {
                                response.scroll_to_me(None);
                            }
                            if response
                                .on_hover_text(format!("scenes/{key}.luma.scene.json"))
                                .clicked()
                            {
                                chosen = Some(key);
                            }
                        }
                    });
                if let Some(key) = chosen {
                    if key != &level.source.key {
                        level.switch = Some(key.clone());
                        *out = Some(Action::OpenDocument);
                    }
                    return true;
                }
            }
        }
        ui.separator();
        if ui
            .button(l.t("Proje Merkezi…", "Project Center…"))
            .clicked()
        {
            *out = Some(Action::Projects);
            return true;
        }
        false
    }
}
