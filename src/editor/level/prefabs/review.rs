use super::*;
use crate::editor::theme::*;
use egui::{Id, Key, RichText, ScrollArea, Ui};
use merge::Kind;

impl Review {
    fn heading(&self, ui: &mut Ui, l: Lang, count: usize) -> Option<Request> {
        ui.heading(if self.publish.is_some() {
            l.t("Ana şablona aktar", "Apply to prefab")
        } else {
            l.t("Şablon değişiklikleri", "Prefab changes")
        });
        ui.colored_label(BLUE, format!("prefabs/{}.luma.prefab.json", self.key));
        ui.separator();
        if self.publish.is_some() {
            ui.label(l.t(
                "Bu işlem kaynak dosyasını değiştirir. Sahneyi geri almak dosyayı geri almaz. Diğer örnekleri ayrıca güncelle.",
                "This writes the source file. Scene undo won’t undo the file. Update other instances separately."
            ));
            return None;
        }
        let mut scope = None;
        ui.horizontal_wrapped(|ui| {
            ui.strong(&self.root);
            if count > 1 {
                ui.separator();
                let mut all = self.all;
                let label = l.t("Bu sahnedeki tüm örnekler", "All in this scene");
                let cb = ui.checkbox(&mut all, format!("{label} ({count})"));
                #[cfg(test)]
                ui.ctx()
                    .data_mut(|d| d.insert_temp(Id::new("prefab-all"), cb.rect));
                if cb.changed() {
                    scope = Some(Request::Scope(all));
                }
            }
        });
        ui.label(l.t(
            "Yerleşim ve yerel düzenlemeler korunur. Çakışmada soldaki yerel değer kalır.",
            "Placement and local edits are kept. For conflicts the local value on the left wins.",
        ));
        scope
    }

    fn summary(&self, ui: &mut Ui, l: Lang, changed: bool) {
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            for (kind, label, color) in [
                (Kind::Incoming, l.t("Değişiklik", "Changes"), BLUE),
                (Kind::Local, l.t("Yerel", "Local"), GREEN),
                (Kind::Conflict, l.t("Çakışma", "Conflicts"), WARM),
            ] {
                let count = self.changes.iter().filter(|row| row.kind == kind).count();
                ui.colored_label(color, RichText::new(format!("{label}  {count}")).strong());
                ui.add_space(10.);
            }
        });
        ui.separator();
        ScrollArea::vertical()
            .max_height(ui.ctx().screen_rect().height() * 0.4)
            .show(ui, |ui| {
                if !changed {
                    ui.label(l.t("Kaynakla güncel", "Up to date"));
                }
                for (kind, color, tag) in [
                    (Kind::Conflict, WARM, "!"),
                    (Kind::Incoming, BLUE, "›"),
                    (Kind::Local, GREEN, "•"),
                ] {
                    for row in self.changes.iter().filter(|row| row.kind == kind) {
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(
                                color,
                                RichText::new(format!("{tag}  {}", row.path)).monospace(),
                            );
                            ui.label(&row.value);
                        });
                    }
                }
            });
        ui.separator();
    }
}

impl Level {
    pub(in crate::editor) fn prefab_dialog(&mut self, ctx: &egui::Context, l: Lang) {
        let Some(r) = &self.prefabs.review else {
            return;
        };
        let count = self
            .current
            .doc
            .nodes
            .iter()
            .filter(|n| n.prefab.as_ref().is_some_and(|p| p.source == r.key))
            .count();
        let changed = r.next.doc != self.current.doc;
        let mut cancel = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut request = None;
        egui::Modal::new(Id::new("prefab-preview")).show(ctx, |ui| {
            ui.set_width(520_f32.min(ctx.screen_rect().width() - 52.));
            request = r.heading(ui, l, count);
            r.summary(ui, l, changed);
            ui.horizontal_wrapped(|ui| {
                let back = ui.button(l.t("Vazgeç", "Cancel"));
                #[cfg(test)]
                ctx.data_mut(|d| d.insert_temp(Id::new("prefab-cancel"), back.rect));
                cancel |= back.clicked();
                let label = if r.publish.is_some() {
                    l.t("Kaynağı kaydet", "Save source")
                } else {
                    l.t("Güncellemeyi uygula", "Apply update")
                };
                let button = egui::Button::new(RichText::new(label).strong().color(BLUE));
                let apply = ui.add_enabled(changed && request.is_none(), button);
                #[cfg(test)]
                ctx.data_mut(|d| d.insert_temp(Id::new("prefab-apply"), apply.rect));
                if apply.clicked() {
                    request = Some(Request::Apply);
                }
            });
        });
        if cancel {
            self.prefabs.review = None;
        } else if request.is_some() {
            self.prefabs.request = request;
        }
    }
}
