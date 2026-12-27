//! Private editor labels. Keeping the origin visible lets the user find the
//! same asset or light after a rename, language change or alphabetical sort.
use super::*;
use egui::text::{CCursor, CCursorRange};
use std::borrow::Cow;

impl Entry<'_> {
    pub(super) fn name_key(self) -> Option<NameKey> {
        match self {
            Entry::Object(o) => Some(NameKey::Object(o.id)),
            Entry::Light(l) => Some(NameKey::Light(l.id)),
            _ => None,
        }
    }
    pub(super) fn custom_name(self, doc: &Session) -> Option<&str> {
        doc.display_name(self.name_key()?)
    }
}
impl<'a> Entry<'a> {
    pub(super) fn display(self, doc: &'a Session, lang: Lang) -> Cow<'a, str> {
        self.custom_name(doc)
            .map_or_else(|| self.label(lang), Cow::Borrowed)
    }
}

#[derive(Default)]
pub(super) struct NameEdit {
    owner: Option<Target>,
    fresh: bool,
    value: String,
}

impl NameEdit {
    pub(super) fn begin(&mut self, target: Target) {
        self.owner = Some(target);
        self.fresh = true;
    }

    pub(super) fn title(
        &mut self,
        ui: &mut Ui,
        sel: Entry<'_>,
        doc: &Session,
        lang: Lang,
        editable: bool,
    ) -> Option<DetailsEdit> {
        let title = row(ui, 36.);
        let at = title.right_center() - vec2(18., 0.);
        let mut name = title;
        name.min.x += 34.;
        name.max.x -= 35.;
        let label = sel.display(doc, lang);
        sel.icon(ui.painter(), title.left_center() + vec2(17., 0.));
        let key = sel.name_key();
        if self.owner != Some(sel.target()) || !editable || key.is_none() || name.width() < 44. {
            self.owner = None;
        }
        if let (Some(owner), Some(key)) = (self.owner, key) {
            let id = ui.id().with(("display-name", owner));
            if self.fresh {
                self.value = label.to_string();
                let mut state = egui::text_edit::TextEditState::default();
                let all =
                    CCursorRange::two(CCursor::new(0), CCursor::new(self.value.chars().count()));
                state.cursor.set_char_range(Some(all));
                state.store(ui.ctx(), id);
                ui.memory_mut(|m| m.request_focus(id));
                self.fresh = false;
            }
            let field = name.expand2(vec2(5., -5.));
            ui.painter()
                .rect(field, 4, FIELD, (1., BLUE), StrokeKind::Inside);
            let mut child = ui.new_child(UiBuilder::new().max_rect(field.shrink2(vec2(6., 4.))));
            child.set_clip_rect(field.intersect(ui.clip_rect()));
            let input = child.add(
                TextEdit::singleline(&mut self.value)
                    .id(id)
                    .char_limit(MAX_NAME)
                    .font(FontId::proportional(13.))
                    .text_color(TEXT)
                    .frame(false)
                    .hint_text(sel.label(lang).as_ref())
                    .desired_width(child.available_width()),
            );
            let apply = click(
                ui,
                Rect::from_center_size(at, vec2(24., 25.)),
                ("apply-name", owner),
                lang.t("Adı uygula", "Apply name"),
            )
            .on_hover_text(lang.t(
                "Enter ile uygula, Esc ile vazgeç. Özgün ada dönmek için alanı boş bırak.",
                "Enter to apply, Esc to cancel. Leave blank to restore the original name.",
            ));
            ui.painter().line(
                vec![at + vec2(-5., 0.), at + vec2(-1., 4.), at + vec2(6., -4.)],
                (1.9, BLUE),
            );
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.owner = None;
            } else if apply.clicked()
                || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                self.owner = None;
                // Accepting an untouched localized default must not freeze
                // that translation into an override or dirty the document.
                ui.ctx().request_repaint();
                if self.value.trim() == label.as_ref() {
                    return None;
                }
                return Some(DetailsEdit::Rename(key, std::mem::take(&mut self.value)));
            } else if !input.has_focus() && !apply.is_pointer_button_down_on() && !apply.has_focus()
            {
                self.owner = None;
            }
            if self.owner.is_none() {
                ui.ctx().request_repaint();
            }
            return None;
        }

        // Keep a named selection identifiable after a filter hides its row.
        if name.width() >= 130. && sel.custom_name(doc).is_some() {
            let id = match sel {
                Entry::Object(o) => format!("#{:02}", o.id),
                Entry::Light(l) => format!("#L{:02}", l.id),
                _ => unreachable!(),
            };
            let tag = ui.painter().text(
                name.right_center(),
                Align2::RIGHT_CENTER,
                id,
                FontId::monospace(11.),
                MUTED,
            );
            name.max.x = tag.left() - 6.;
        }
        caption(ui, name, &label, bold(14.), TEXT);
        let p = ui.painter();
        if editable {
            let res = click(
                ui,
                title,
                ("rename", sel.target()),
                lang.t("Yeniden adlandır", "Rename"),
            );
            p.line_segment(
                [at + vec2(-4., 4.), at + vec2(5., -5.)],
                Stroke::new(3.5, BLUE),
            );
            p.line_segment(
                [at + vec2(3., -5.), at + vec2(5., -3.)],
                Stroke::new(1., BG),
            );
            p.circle_filled(at + vec2(-6., 6.), 1., BLUE);
            if res.clicked() {
                self.begin(sel.target());
                ui.ctx().request_repaint();
            }
            res.on_hover_text(format!(
                "{}\n{} · F2",
                sel.label(lang),
                lang.t("Editörde yeniden adlandır", "Rename in editor")
            ));
        } else {
            p.rect_stroke(
                Rect::from_center_size(at + vec2(0., 2.), vec2(10., 8.)),
                2,
                Stroke::new(1.3, MUTED),
                StrokeKind::Middle,
            );
            p.line(
                vec![
                    at + vec2(-3., -2.),
                    at + vec2(-3., -5.),
                    at + vec2(-1.4, -6.5),
                    at + vec2(1.4, -6.5),
                    at + vec2(3., -5.),
                    at + vec2(3., -2.),
                ],
                Stroke::new(1.3, MUTED),
            );
            ui.interact(title, ui.id().with("read-only"), Sense::hover())
                .on_hover_text(lang.t("Salt okunur · Canlı sahne", "Read only · Live scene"));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, RawInput};

    #[test]
    fn edit_name_takes_focus_and_discards_on_switch_or_escape() {
        let ctx = egui::Context::default();
        super::super::super::theme::setup(&ctx);
        let make = |id| LightInstance {
            id,
            spec: LightSpec::default_spot([0., 0., 1.]),
            active: true,
            shadow_faces: 0,
            shadow_faces_updated: 0,
        };
        let a = make(10);
        let b = make(11);
        let doc = Session::default();
        let mut edit = NameEdit::default();
        let key = |key| Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let frame = |edit: &mut NameEdit, light: &LightInstance, events| {
            let mut action = None;
            let input = RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(246., 156.))),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        if let Some(delta) =
                            edit.title(ui, Entry::Light(light), &doc, Lang::Tr, true)
                        {
                            action = Some(delta)
                        }
                    });
            });
            action
        };
        frame(&mut edit, &a, vec![]);
        edit.begin(Target::Light(a.id));
        frame(&mut edit, &a, vec![]);
        assert!(ctx.wants_keyboard_input());
        assert!(frame(&mut edit, &a, vec![key(Key::Enter)]).is_none());
        assert!(edit.owner.is_none());
        edit.begin(Target::Light(a.id));
        frame(&mut edit, &a, vec![]);
        frame(&mut edit, &a, vec![Event::Text("Pikap ışığı".into())]);
        assert_eq!(edit.value, "Pikap ışığı");
        let result = frame(&mut edit, &a, vec![key(Key::Enter)]);
        assert!(
            matches!(result,Some(DetailsEdit::Rename(NameKey::Light(10),s)) if s=="Pikap ışığı")
        );
        assert!(edit.owner.is_none());
        edit.begin(Target::Light(a.id));
        frame(&mut edit, &a, vec![]);
        assert!(frame(&mut edit, &a, vec![key(Key::Escape)]).is_none());
        assert!(edit.owner.is_none());
        edit.begin(Target::Light(a.id));
        frame(&mut edit, &a, vec![]);
        assert!(frame(&mut edit, &b, vec![key(Key::Enter)]).is_none());
        assert!(edit.owner.is_none());
        // The mouse path must work even when clicking the checkmark
        // removes keyboard focus from the edit on button down.
        let button = |edit: &mut NameEdit, x: f32| {
            let pos = pos2(x, 18.);
            let mut result = None;
            for pressed in [true, false] {
                let events = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ];
                if let Some(action) = frame(edit, &a, events) {
                    result = Some(action);
                }
            }
            result
        };
        frame(&mut edit, &a, vec![]);
        assert!(button(&mut edit, 84.).is_none());
        frame(&mut edit, &a, vec![]);
        assert!(ctx.wants_keyboard_input());
        frame(&mut edit, &a, vec![Event::Text("Akşam".into())]);
        let applied = button(&mut edit, 228.);
        assert!(matches!(applied,Some(DetailsEdit::Rename(NameKey::Light(10),s)) if s=="Akşam"));
        assert!(edit.owner.is_none());
    }
}
