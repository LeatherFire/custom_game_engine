//! Filters don't change scene order, entity keys or the current selection.
use super::*;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Group {
    #[default]
    All,
    Models,
    Geometry,
    Lights,
    Sounds,
}

#[derive(Default)]
pub(super) struct Filter {
    expanded: bool,
    group: Group,
    editable: bool,
    pub by_name: bool,
}

impl Filter {
    pub(super) fn clear(&mut self) {
        self.group = Group::All;
        self.editable = false;
    }
    pub(super) fn limited(&self) -> bool {
        self.group != Group::All || self.editable
    }
    pub(super) fn accepts(&self, e: Entry<'_>) -> bool {
        if self.editable
            && !matches!(e, Entry::Light(_))
            && !matches!(e,Entry::Object(o) if o.editable())
        {
            return false;
        }
        match self.group {
            Group::All => true,
            Group::Models => matches!(e,Entry::Object(o) if o.kind==Kind::Model),
            Group::Geometry => {
                matches!(e,Entry::Object(o) if matches!(o.kind,Kind::Ground|Kind::Box|Kind::Sphere))
            }
            Group::Lights => matches!(e, Entry::Sun | Entry::Light(_)),
            Group::Sounds => matches!(e, Entry::Sound(_)),
        }
    }
    pub(super) fn toolbar(&mut self, ui: &mut Ui, l: Lang, r: Rect) {
        let sorted = Rect::from_center_size(r.right_center() - vec2(13., 0.), vec2(26., 26.));
        let filter = sorted.translate(vec2(-29., 0.));
        let toggle = |b: Rect, title: &str, key, active| {
            let response = click(ui, b, ("outliner", key), title).on_hover_text(title);
            let p = ui.painter();
            if active || response.hovered() || response.has_focus() {
                p.rect_filled(
                    b,
                    4,
                    if active {
                        Color::from_rgb(37, 66, 99)
                    } else {
                        HOVER
                    },
                );
            }
            (
                response.clicked(),
                if active {
                    BLUE
                } else if response.hovered() {
                    TEXT
                } else {
                    MUTED
                },
            )
        };
        let (open, color) = toggle(
            filter,
            l.t("Tür ve düzenleme filtresi", "Filter by type or editability"),
            0,
            self.expanded,
        );
        let p = ui.painter();
        for (i, half) in [7., 5., 2.5].into_iter().enumerate() {
            let c = filter.center() + vec2(0., (i as f32 - 1.) * 4.);
            p.line_segment([c - vec2(half, 0.), c + vec2(half, 0.)], (1.5, color));
        }
        if open {
            self.expanded = !self.expanded;
            if !self.expanded {
                self.clear();
            }
        }
        let (sort, color) = toggle(
            sorted,
            l.t(
                "Ada göre sırala veya sahne sırasına dön",
                "Sort by name or restore scene order",
            ),
            1,
            self.by_name,
        );
        p.text(
            sorted.center(),
            Align2::CENTER_CENTER,
            "A-Z",
            bold(11.),
            color,
        );
        if sort {
            self.by_name = !self.by_name;
        }
        if self.expanded {
            let r = row(ui, 27.).shrink2(vec2(8., 2.));
            let labels = [
                (Group::All, l.t("Tümü", "All")),
                (Group::Models, l.t("Model", "Models")),
                (Group::Geometry, l.t("Şekil", "Shapes")),
                (Group::Lights, l.t("Işık", "Lights")),
                (Group::Sounds, l.t("Ses", "Audio")),
            ];
            let width = r.width() / labels.len() as f32;
            for (i, (group, label)) in labels.into_iter().enumerate() {
                let rect = Rect::from_min_size(
                    r.min + vec2(i as f32 * width, 0.),
                    vec2(width - 2., r.height()),
                );
                let active = self.group == group;
                let res = click(ui, rect, ("scope", i), label);
                if active || res.hovered() || res.has_focus() {
                    ui.painter().rect_filled(
                        rect,
                        4,
                        if active {
                            Color::from_rgb(37, 66, 99)
                        } else {
                            HOVER
                        },
                    );
                }
                let font = if width < 46. { 10. } else { 11.5 };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    label,
                    bold(font),
                    if active { BLUE } else { MUTED },
                );
                if res.clicked() {
                    self.group = group;
                }
            }
            let line = row(ui, 25.).shrink2(vec2(12., 1.));
            let label = l.t("Yalnız düzenlenebilir öğeler", "Editable items only");
            let res = click(ui, line, "only-editable", label);
            let at = line.left_center() + vec2(7., 0.);
            let p = ui.painter();
            p.rect(
                Rect::from_center_size(at, vec2(13., 13.)),
                3,
                if self.editable { BLUE } else { FIELD },
                (
                    1.,
                    if res.hovered() || res.has_focus() {
                        BLUE
                    } else {
                        LINE
                    },
                ),
                StrokeKind::Inside,
            );
            if self.editable {
                p.line(
                    vec![at + vec2(-3., 0.), at + vec2(-1., 2.5), at + vec2(3., -3.)],
                    Stroke::new(1.5, BG),
                );
            }
            p.text(
                at + vec2(13., 0.),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(11.5),
                if self.editable { TEXT } else { MUTED },
            );
            if res.clicked() {
                self.editable = !self.editable;
            }
        }
    }
}
