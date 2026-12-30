//! UI15 · Kural taslağı belgeyi değiştirmez. Sonuçlar seçim anında tekrar hesaplanır.
use super::*;
use crate::editor::level::sets::rule::{Collision, Kind, Rule};

#[derive(Default)]
pub(super) struct Page {
    draft: Option<Draft>,
    search: String,
    message: Option<String>,
}

#[derive(Default)]
struct Draft {
    index: Option<usize>,
    name: String,
    rule: Rule,
    picker: Option<Picker>,
    find_parent: String,
    confirm: bool,
}

#[derive(Clone, Copy, Debug)]
enum Picker {
    Kind,
    Collision,
    Parent,
}

pub(in crate::editor::level::sets) enum RuleAction {
    Edit(Option<usize>),
    Back,
    Save,
    Delete(usize),
    Apply(Rule, bool),
}

impl Page {
    pub(super) fn keep_draft(&mut self) -> bool {
        let Some(d) = self.draft.as_mut() else {
            return false;
        };
        d.confirm = false;
        d.picker = None;
        self.message = None;
        true
    }

    pub(super) fn cancel_confirmation(&mut self) {
        if let Some(d) = &mut self.draft {
            d.confirm = false;
        }
    }

    pub(super) fn handle(&mut self, command: RuleAction, level: &mut Level, l: Lang) {
        self.message = None;
        match command {
            RuleAction::Edit(index) => {
                let mut d = Draft::default();
                if let Some(i) = index {
                    let Some(saved) = level.rules.entries.get(i) else {
                        return;
                    };
                    d.index = Some(i);
                    d.rule = saved.rule.clone();
                    d.name = saved.name.clone();
                }
                self.draft = Some(d);
            }
            RuleAction::Back => self.draft = None,
            RuleAction::Save => {
                let Some(d) = &self.draft else { return };
                if !d.can_store(level) {
                    return;
                }
                match level.rules.save(d.index, &d.name, &d.rule, l) {
                    Ok(()) => {
                        self.draft = None;
                        self.search.clear();
                    }
                    Err(e) => self.message = Some(e),
                }
            }
            RuleAction::Delete(i) => {
                if self
                    .draft
                    .as_ref()
                    .is_some_and(|d| d.index == Some(i) && d.confirm)
                {
                    match level.rules.delete(i) {
                        Ok(()) => self.draft = None,
                        Err(e) => self.message = Some(e),
                    }
                }
            }
            RuleAction::Apply(rule, add) => {
                self.cancel_confirmation();
                if let Some(p) = level.apply_rule(&rule, add)
                    && p.status.available == 0
                {
                    let text = if p.missing_parent {
                        l.t(
                            "Üst nesne bulunamadı. Seçim korundu.",
                            "Parent missing. Selection kept.",
                        )
                    } else if p.rows.is_empty() {
                        l.t("Eşleşme yok. Seçim korundu.", "No matches. Selection kept.")
                    } else {
                        l.t(
                            "Seçilebilir sonuç yok. Seçim korundu.",
                            "No available matches. Selection kept.",
                        )
                    };
                    self.message = Some(text.into());
                }
            }
        }
    }

    pub(super) fn draw(&mut self, ui: &mut Ui, level: &Level, l: Lang) -> Option<RuleAction> {
        if let Some(e) = &level.rules.error {
            ui.colored_label(
                WARM,
                l.t(
                    "Kurallar okunamadı. Dosya korundu.",
                    "Cannot read rules. File preserved.",
                ),
            );
            ui.label(e);
            return None;
        }
        if let Some(e) = &self.message {
            ui.colored_label(WARM, e);
        }
        // Keep actions reachable when the tree is docked near a window edge.
        let h = (ui.ctx().screen_rect().height() - 178.).clamp(114., 535.);
        let page = self.draft.as_ref().map(|d| (d.index, d.picker.is_some()));
        ScrollArea::vertical()
            .id_salt(("rule-page", page))
            .min_scrolled_height(h)
            .max_height(h)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_width((ui.available_width() - 8.).max(205.));
                if let Some(d) = &mut self.draft {
                    d.draw(ui, level, l)
                } else {
                    self.list(ui, level, l)
                }
            })
            .inner
    }

    fn list(&mut self, ui: &mut Ui, level: &Level, l: Lang) -> Option<RuleAction> {
        let mut action = None;
        let rows = &level.rules.entries;
        let make = ui.add_sized(
            [ui.available_width(), 29.],
            Button::new(RichText::new(l.t("+ Yeni kural", "+ New rule")).color(BLUE)).fill(FIELD),
        );
        target(ui, "rules-new", make.rect);
        if make.clicked() {
            action = Some(RuleAction::Edit(None));
        }
        if rows.is_empty() {
            ui.label(RichText::new(l.t(
                "Örneğin tüm sabit küpleri bul. Kuralı her çağırdığında yeni nesneler de taranır.",
                "Find all fixed cubes, for example. Each use includes newly added objects."
            )).color(MUTED));
            return action;
        }
        if rows.len() > 5 {
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text(l.t("Kurallarda ara", "Find a rule"))
                    .desired_width(f32::INFINITY),
            );
        } else {
            self.search.clear()
        }
        let query = fold(self.search.trim());
        let mut any = false;
        for (i, saved) in rows.iter().enumerate() {
            if !query.is_empty() && !fold(&saved.name).contains(&query) {
                continue;
            }
            any = true;
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 49.), Sense::hover());
            ui.painter().rect_filled(row, 5, FIELD);
            let edit = row.with_min_x(row.right() - 34.);
            let add = row
                .with_min_x(edit.left() - 32.)
                .with_max_x(edit.left() - 2.);
            let main = row.with_max_x(add.left() - 2.);
            let recall = button(
                ui,
                main,
                ("rule-recall", i),
                &format!("{} · {}", l.t("Seç", "Select"), saved.name),
            );
            let plus = button(
                ui,
                add,
                ("rule-append", i),
                l.t("Seçime ekle", "Add to selection"),
            );
            let more = button(
                ui,
                edit,
                ("rule-edit", i),
                l.t("Önizle ve düzenle", "Preview and edit"),
            );
            let area = main.shrink2(vec2(9., 2.));
            caption(
                ui,
                area.with_max_y(area.top() + 23.),
                &saved.name,
                bold(13.),
                TEXT,
            );
            let rule = &saved.rule;
            let mut tags = vec![];
            if rule.kind != Kind::Any {
                tags.push(rule.kind.label(l))
            }
            if rule.collision != Collision::Any {
                tags.push(rule.collision.label(l))
            }
            if let Some(root) = rule.parent.as_deref() {
                tags.push(root)
            }
            if !rule.text.trim().is_empty() {
                tags.push(rule.text.trim())
            }
            caption(
                ui,
                area.with_min_y(area.top() + 23.),
                &tags.join("  ·  "),
                FontId::proportional(11.5),
                MUTED,
            );
            ui.painter()
                .text(add.center(), Align2::CENTER_CENTER, "+", bold(18.), BLUE);
            ui.painter()
                .text(edit.center(), Align2::CENTER_CENTER, "···", bold(16.), TEXT);
            if recall.clicked() || plus.clicked() {
                action = Some(RuleAction::Apply(rule.clone(), plus.clicked()));
            }
            if more.clicked() {
                action = Some(RuleAction::Edit(Some(i)))
            }
        }
        if !any {
            ui.label(l.t("Kural bulunamadı", "No matching rules"));
        }
        action
    }
}

fn label(n: &Node) -> &str {
    if n.name.is_empty() { &n.id } else { &n.name }
}
fn field_label(ui: &mut Ui, title: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(86., 26.), Sense::hover());
    caption(ui, rect, title, FontId::proportional(12.), MUTED);
}

fn field(ui: &mut Ui, key: &str, title: &str, value: &str) -> bool {
    ui.horizontal(|ui| {
        field_label(ui, title);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.), Sense::hover());
        ui.painter().rect_filled(rect, 4, FIELD);
        let r = button(ui, rect, key, value);
        caption(
            ui,
            rect.shrink2(vec2(8., 0.)).with_max_x(rect.right() - 23.),
            value,
            FontId::proportional(12.5),
            TEXT,
        );
        ui.painter().text(
            rect.right_center() - vec2(12., 0.),
            Align2::CENTER_CENTER,
            "›",
            bold(16.),
            MUTED,
        );
        r.clicked()
    })
    .inner
}

impl Draft {
    fn can_store(&self, level: &Level) -> bool {
        self.rule.valid()
            && valid_name(self.name.trim())
            && self.rule.parent.as_ref().is_none_or(|id| {
                level.sets.stable.contains(id) && level.current.doc.index(id).is_ok()
            })
    }

    fn draw(&mut self, ui: &mut Ui, level: &Level, l: Lang) -> Option<RuleAction> {
        if let Some(picker) = self.picker {
            self.options(ui, level, l, picker);
            return None;
        }
        let mut action = None;
        ui.horizontal(|ui| {
            let back = ui.button(l.t("‹ Geri", "‹ Back"));
            target(ui, "rule-back", back.rect);
            if back.clicked() {
                action = Some(RuleAction::Back);
            }
            let edit = ui.add_sized(
                [ui.available_width(), 26.],
                TextEdit::singleline(&mut self.name)
                    .id_salt(("rule-name", self.index))
                    .hint_text(l.t("Kural adı", "Rule name"))
                    .char_limit(64),
            );
            target(ui, "rule-name", edit.rect);
        });
        ui.separator();
        ui.small(l.t("Tüm koşulları karşılayan nesneler", "Match all conditions"));
        if field(ui, "rule-kind", l.t("Tür", "Type"), self.rule.kind.label(l)) {
            self.picker = Some(Picker::Kind)
        }
        ui.horizontal(|ui| {
            field_label(ui, l.t("Ad / Kimlik", "Name / ID"));
            let text = ui.add_sized(
                [ui.available_width(), 26.],
                TextEdit::singleline(&mut self.rule.text)
                    .id_salt(("rule-text", self.index))
                    .hint_text(l.t("Aranacak metin…", "Contains…"))
                    .char_limit(96),
            );
            target(ui, "rule-text", text.rect);
        });
        let doc = &level.current.doc;
        let parent = self
            .rule
            .parent
            .as_deref()
            .map(|id| {
                doc.index(id)
                    .ok()
                    .map(|i| label(&doc.nodes[i]))
                    .unwrap_or(id)
            })
            .unwrap_or(l.t("Tüm sahne", "Whole scene"));
        if field(ui, "rule-parent", l.t("Üst nesne", "Parent"), parent) {
            self.find_parent.clear();
            self.picker = Some(Picker::Parent)
        }
        if field(
            ui,
            "rule-collision",
            l.t("Çarpışma", "Collision"),
            self.rule.collision.label(l),
        ) {
            self.picker = Some(Picker::Collision)
        }
        if self.picker.is_some() {
            self.confirm = false;
        }
        ui.separator();
        let preview = level.rule_preview(&self.rule);
        let status = preview.status;
        let count = preview.rows.len();
        if self.rule.is_empty() {
            ui.small(l.t(
                "Sonuçları görmek için bir koşul gir.",
                "Enter a condition to preview results.",
            ));
        } else if preview.missing_parent {
            ui.colored_label(
                WARM,
                l.t(
                    "Üst nesne bulunamadı. Başka bir dal seç.",
                    "Parent missing. Choose another branch.",
                ),
            );
        } else {
            let ready = status.available;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(l.t("Önizleme", "Preview"))
                        .font(bold(13.))
                        .color(TEXT),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{ready} / {count}  {}",
                            l.t("seçilebilir", "selectable")
                        ))
                        .font(bold(12.))
                        .color(if ready == count { BLUE } else { WARM }),
                    );
                });
            });
            if count == 0 {
                ui.small(l.t("Eşleşen nesne yok.", "No matches."));
            }
            if ready < count {
                ui.colored_label(WARM, summary(status, l));
            }
            if self
                .rule
                .parent
                .as_ref()
                .is_some_and(|id| !level.sets.stable.contains(id))
            {
                ui.colored_label(
                    WARM,
                    l.t(
                        "Üst nesne yeni. Önce sahneyi kaydet.",
                        "New parent. Save the scene first.",
                    ),
                );
            }
            results(ui, level, l, &preview.rows);
        }
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 5.) * 0.5;
            for (add, key, title) in [
                (false, "rule-select", l.t("Seç", "Select")),
                (true, "rule-add", l.t("Seçime ekle", "Add to selection")),
            ] {
                let r = ui.add_enabled(
                    status.available > 0,
                    Button::new(RichText::new(title).color(if add { TEXT } else { BLUE }))
                        .min_size(vec2(width, 28.)),
                );
                target(ui, key, r.rect);
                if r.clicked() {
                    action = Some(RuleAction::Apply(self.rule.clone(), add))
                }
            }
        });
        ui.separator();
        if self.confirm
            && let Some(index) = self.index
        {
            ui.label(l.t(
                "Yalnızca bu kural silinecek.",
                "Only this rule will be deleted.",
            ));
            ui.horizontal(|ui| {
                if ui.button(l.t("Vazgeç", "Cancel")).clicked() {
                    self.confirm = false;
                }
                let r =
                    ui.button(RichText::new(l.t("Silmeyi onayla", "Confirm deletion")).color(WARM));
                target(ui, "rule-confirm", r.rect);
                if r.clicked() {
                    action = Some(RuleAction::Delete(index))
                }
            });
        } else {
            ui.horizontal(|ui| {
                if self.index.is_some() {
                    let r =
                        ui.button(RichText::new(l.t("Kuralı sil…", "Delete rule…")).color(WARM));
                    target(ui, "rule-delete", r.rect);
                    if r.clicked() {
                        self.confirm = true;
                    }
                }
                let r = ui.add_enabled(
                    self.can_store(level),
                    Button::new(RichText::new(l.t("Kuralı kaydet", "Save rule")).font(bold(12.5)))
                        .min_size(vec2(ui.available_width(), 28.))
                        .fill(BLUE.gamma_multiply(0.4)),
                );
                target(ui, "rule-save", r.rect);
                if r.clicked() {
                    action = Some(RuleAction::Save)
                }
            });
        }
        action
    }

    // Use a nested page instead of opening another egui popup, which would
    // close the bookmark and discard the draft on this version of egui.
    fn options(&mut self, ui: &mut Ui, level: &Level, l: Lang, picker: Picker) {
        ui.horizontal(|ui| {
            if ui.button(l.t("‹ Geri", "‹ Back")).clicked() {
                self.picker = None;
            }
            let title = match picker {
                Picker::Kind => l.t("Nesne türü", "Object type"),
                Picker::Parent => l.t("Üst nesne ve alt dallar", "Parent and descendants"),
                Picker::Collision => l.t("Çarpışma", "Collision"),
            };
            ui.label(RichText::new(title).font(bold(13.)));
        });
        ui.separator();
        match picker {
            Picker::Kind => {
                for &k in Kind::ALL {
                    if choice(
                        ui,
                        ("rule-kind", format!("{k:?}")),
                        k.label(l),
                        self.rule.kind == k,
                    ) {
                        self.rule.kind = k;
                        self.picker = None;
                    }
                }
            }
            Picker::Collision => {
                for &c in Collision::ALL {
                    if choice(
                        ui,
                        ("rule-collision", format!("{c:?}")),
                        c.label(l),
                        self.rule.collision == c,
                    ) {
                        self.rule.collision = c;
                        self.picker = None;
                    }
                }
            }
            Picker::Parent => {
                ui.small(l.t(
                    "Yalnız alt nesneler taranır.",
                    "Search descendants, excluding the parent.",
                ));
                ui.add(
                    TextEdit::singleline(&mut self.find_parent)
                        .hint_text(l.t("Üst nesne ara", "Find a parent"))
                        .desired_width(f32::INFINITY),
                );
                if choice(
                    ui,
                    ("rule-parent", ""),
                    l.t("Tüm sahne", "Whole scene"),
                    self.rule.parent.is_none(),
                ) {
                    self.rule.parent = None;
                    self.picker = None;
                }
                let nodes = &level.current.doc.nodes;
                let parents: HashSet<_> =
                    nodes.iter().filter_map(|n| n.parent.as_deref()).collect();
                let query = fold(self.find_parent.trim());
                let candidates: Vec<_> = nodes
                    .iter()
                    .filter(|n| {
                        (Kind::Group.matches(n) || parents.contains(n.id.as_str()))
                            && (query.is_empty()
                                || fold(&n.name).contains(&query)
                                || fold(&n.id).contains(&query))
                    })
                    .collect();
                if candidates.is_empty() {
                    ui.small(l.t("Üst nesne bulunamadı.", "No parents found."));
                }
                let h = (ui.ctx().screen_rect().height() - 315.).clamp(88., 313.);
                ScrollArea::vertical()
                    .id_salt("parent-options")
                    .min_scrolled_height(h)
                    .max_height(h)
                    .auto_shrink([false, true])
                    .show_rows(ui, 26., candidates.len(), |ui, range| {
                        for i in range {
                            let n = candidates[i];
                            let name = if n.name.is_empty() {
                                n.id.clone()
                            } else {
                                format!("{}   ·   {}", n.name, n.id)
                            };
                            if choice(
                                ui,
                                ("rule-parent", n.id.as_str()),
                                &name,
                                self.rule.parent.as_deref() == Some(&n.id),
                            ) {
                                self.rule.parent = Some(n.id.clone());
                                self.picker = None;
                            }
                        }
                    });
            }
        }
    }
}

fn choice(ui: &mut Ui, id: impl std::hash::Hash, title: &str, checked: bool) -> bool {
    let label = RichText::new(title).color(if checked { BLUE } else { TEXT });
    let r = ui.add_sized(
        [ui.available_width() - 6., 26.],
        Button::new(label).truncate().fill(if checked {
            BLUE.gamma_multiply(0.17)
        } else {
            FIELD
        }),
    );
    target(ui, id, r.rect);
    r.on_hover_text(title).clicked()
}

fn results(ui: &mut Ui, level: &Level, l: Lang, rows: &[Member]) {
    if rows.is_empty() {
        return;
    }
    egui::Frame::new()
        .fill(FIELD)
        .corner_radius(5)
        .inner_margin(6.)
        .show(ui, |ui| {
            let h = (ui.ctx().screen_rect().height() - 535.).clamp(72., 119.);
            ui.spacing_mut().item_spacing.y = 2.;
            ScrollArea::vertical()
                .id_salt("rule-hits")
                .min_scrolled_height(h)
                .max_height(h)
                .auto_shrink([false, true])
                .show_rows(ui, 22., rows.len(), |ui, range| {
                    for i in range {
                        let m = rows[i];
                        let n = &level.current.doc.nodes[m.index];
                        let (rect, info) = ui.allocate_exact_size(
                            vec2(ui.available_width() - 9., 22.),
                            Sense::hover(),
                        );
                        let (tag, tint) = m.tag(l, false);
                        let font = FontId::proportional(11.5);
                        let w = ui
                            .painter()
                            .layout_no_wrap(tag.clone(), font.clone(), tint)
                            .size()
                            .x;
                        let split = rect.right() - w.min(rect.width() * 0.50) - 1.;
                        caption(
                            ui,
                            rect.with_max_x(split - 8.),
                            label(n),
                            FontId::proportional(12.),
                            TEXT,
                        );
                        caption(ui, rect.with_min_x(split), &tag, font, tint);
                        info.on_hover_text(format!("{}\n{} · {tag}", label(n), n.id));
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::level::tests::sandbox;
    #[test]
    fn branch_must_be_saved_before_it_can_be_referenced_by_a_stored_rule() {
        let root = sandbox("rule-draft-parent");
        files::create(&root, "main").unwrap();
        let mut level = Level::open(&root, "main").unwrap();
        level.current.add("group", Node::default());
        let draft = Draft {
            name: "Branch".into(),
            rule: Rule {
                parent: level.current.selected.clone(),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(!draft.can_store(&level));
        level.save().unwrap();
        assert!(draft.can_store(&level));
        level.current.doc.nodes.pop();
        assert!(!draft.can_store(&level));
        std::fs::remove_dir_all(root).unwrap();
    }
}
