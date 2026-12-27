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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    Casting,
    Waiting,
    Off,
    Inactive,
}

impl Status {
    pub(super) fn of(l: &LightInstance) -> Self {
        if !l.active {
            Self::Inactive
        } else if !l.spec.shadow {
            Self::Off
        } else if l.shadow_faces > 0 {
            Self::Casting
        } else {
            Self::Waiting
        }
    }
    pub(super) fn help(self, l: Lang) -> &'static str {
        match self {
            Self::Casting => l.t(
                "Atlasta yeri olan yerel ışıklar",
                "Local lights with shadow faces in the atlas",
            ),
            Self::Waiting => l.t(
                "Gölge istiyor, atlasta yeterli yer yok",
                "Shadow requested, not enough space in the atlas",
            ),
            Self::Off => l.t(
                "Gölgesi kapalı etkin lambalar",
                "Active local lights with shadows disabled",
            ),
            Self::Inactive => l.t(
                "Şu anda aydınlatmaya katılmayan lambalar",
                "Local lights that are not currently active",
            ),
        }
    }
    fn option(self, l: Lang) -> &'static str {
        match self {
            Self::Casting => l.t("Gölgeli", "Casting"),
            Self::Waiting => l.t("Sırada", "Waiting"),
            Self::Off => l.t("Kapalı", "Off"),
            Self::Inactive => l.t("Pasif", "Inactive"),
        }
    }
}

// Draw a small, noninteractive badge. The icon and number stay visible
// independent of the editor language and never replace the stable light ID.
pub(super) fn light_badge(p: &Painter, at: Pos2, light: &LightInstance) -> f32 {
    use super::super::theme::{GREEN, WARM};
    let (label, color) = match Status::of(light) {
        Status::Off => return 0.,
        Status::Waiting => ("!", WARM),
        Status::Inactive => ("–", MUTED),
        Status::Casting => (
            if light.shadow_faces == 6 { "6" } else { "1" },
            if light.shadow_faces_updated == 0 {
                GREEN
            } else {
                BLUE
            },
        ),
    };
    let rect = Rect::from_center_size(at - vec2(15., 0.), vec2(22., 15.5));
    p.rect_filled(rect, 4, FIELD);
    p.circle_filled(rect.center() - vec2(5., 0.), 3.4, color);
    p.circle_filled(rect.center() - vec2(3., 1.), 2.3, FIELD);
    p.text(
        rect.center() + vec2(5., 0.),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(10.5),
        color,
    );
    29.
}

fn choices<T: PartialEq + Copy>(ui: &mut Ui, id: &str, current: &mut T, items: &[(T, &str, &str)]) {
    let r = row(ui, 26.).shrink2(vec2(8., 2.));
    let width = r.width() / items.len() as f32;
    for (i, &(key, label, tip)) in items.iter().enumerate() {
        let rect = Rect::from_min_size(
            r.min + vec2(i as f32 * width, 0.),
            vec2(width - 2., r.height()),
        );
        let active = *current == key;
        let res = click(ui, rect, (id, i), label).on_hover_text(tip);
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
        ui.painter()
            .with_clip_rect(rect.intersect(ui.clip_rect()))
            .text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                bold(font),
                if active { BLUE } else { MUTED },
            );
        if res.clicked() {
            *current = key;
        }
    }
}

#[derive(Default)]
pub(super) struct Filter {
    status: Option<Status>,
    expanded: bool,
    group: Group,
    editable: bool,
    pub by_name: bool,
}

impl Filter {
    pub(super) fn clear(&mut self) {
        self.group = Group::All;
        self.status = None;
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
            Group::Lights => match e {
                Entry::Sun => self.status.is_none(),
                Entry::Light(light) => self.status.is_none_or(|wanted| Status::of(light) == wanted),
                _ => false,
            },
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
            let groups = [
                (Group::All, l.t("Tümü", "All")),
                (Group::Models, l.t("Model", "Models")),
                (Group::Geometry, l.t("Şekil", "Shapes")),
                (Group::Lights, l.t("Işık", "Lights")),
                (Group::Sounds, l.t("Ses", "Audio")),
            ]
            .map(|(key, name)| (key, name, name));
            choices(ui, "scope", &mut self.group, &groups);
            if self.group == Group::Lights {
                let mut statuses = [(
                    None,
                    l.t("Tümü", "All"),
                    l.t("Güneş ve tüm yerel ışıklar", "Sun and all local lights"),
                ); 5];
                for (i, s) in [
                    Status::Casting,
                    Status::Waiting,
                    Status::Off,
                    Status::Inactive,
                ]
                .into_iter()
                .enumerate()
                {
                    statuses[i + 1] = (Some(s), s.option(l), s.help(l));
                }
                choices(ui, "shadows", &mut self.status, &statuses);
            } else {
                self.status = None;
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

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    #[test]
    fn light_filter_matches_only_the_last_rendered_state() {
        let mut filter = Filter {
            group: Group::Lights,
            ..Default::default()
        };
        let mut l = LightInstance {
            id: 9,
            spec: LightSpec::default_point([0., 2., 1.]),
            active: true,
            shadow_faces: 0,
            shadow_faces_updated: 0,
        };
        assert!(filter.accepts(Entry::Sun));
        for (want, active, requested, faces) in [
            (Status::Off, true, false, 0),
            (Status::Waiting, true, true, 0),
            (Status::Casting, true, true, 6),
            (Status::Inactive, false, true, 0),
            (Status::Inactive, false, false, 0),
        ] {
            l.active = active;
            l.spec.shadow = requested;
            l.shadow_faces = faces;
            for which in [
                Status::Casting,
                Status::Waiting,
                Status::Off,
                Status::Inactive,
            ] {
                filter.status = Some(which);
                assert!(!filter.accepts(Entry::Sun));
                assert_eq!(filter.accepts(Entry::Light(&l)), which == want);
            }
        }
        filter.clear();
        assert!(!filter.limited());
        assert!(filter.status.is_none());
    }

    #[test]
    fn narrow_light_toolbar_is_clickable_in_both_languages() {
        for (lang, w) in [(Lang::En, 232.), (Lang::Tr, 311.)] {
            let ctx = egui::Context::default();
            super::super::super::theme::setup(&ctx);
            let mut f = Filter::default();
            let render = |f: &mut Filter, events| {
                let input = RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, 238.))),
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.;
                            search(ui, &mut String::new(), lang, f);
                        });
                });
            };
            let press = |f: &mut Filter, x, y| {
                render(f, vec![]);
                let pos = pos2(x, y);
                for pressed in [true, false] {
                    render(
                        f,
                        vec![
                            Event::PointerMoved(pos),
                            Event::PointerButton {
                                pos,
                                button: PointerButton::Primary,
                                pressed,
                                modifiers: Modifiers::NONE,
                            },
                        ],
                    );
                }
            };
            press(&mut f, w - 50., 18.);
            assert!(f.expanded);
            press(&mut f, w * 0.7, 50.);
            assert!(f.group == Group::Lights);
            for (column, want) in [
                Some(Status::Casting),
                Some(Status::Waiting),
                Some(Status::Off),
                Some(Status::Inactive),
                None,
            ]
            .into_iter()
            .enumerate()
            {
                press(
                    &mut f,
                    8. + (w - 16.) * (((column + 1) % 5) as f32 + 0.5) / 5.,
                    73.,
                );
                assert_eq!(f.status, want);
            }
            press(&mut f, w * 0.3, 73.);
            press(&mut f, w * 0.3, 50.);
            assert!(f.group == Group::Models && f.status.is_none());
        }
    }
}
