//! UI13 · The two controls are separate hit targets, outside the selectable row.
use super::*;

pub(super) struct Columns {
    pub status: Rect,
    pub controls: Rect,
    pub kind: f32,
}

impl Columns {
    pub fn new(row: Rect, editing: bool) -> Self {
        // Keep both targets 24pt wide and clear of the floating scrollbar.
        let end = row.right() - if editing { 56. } else { 0. };
        let width = end - row.left();
        let status = if !editing {
            82.
        } else if width >= 170. {
            74.
        } else {
            30.
        };
        Self {
            status: row.with_min_x(end - status).with_max_x(end),
            controls: row.with_min_x(end).with_max_x(end + 48.),
            kind: if width >= 274. { 54. } else { 0. },
        }
    }

    pub fn compact(&self) -> bool {
        self.status.width() < 50.
    }
}

fn eye(p: &Painter, c: Pos2, hidden: bool, tint: Color32) {
    let pen = Stroke::new(1.35, tint);
    let side = |y: f32| {
        [-7., -5., -2.5, 0., 2.5, 5., 7.]
            .into_iter()
            .zip([0., 2.3, 3.7, 4.2, 3.7, 2.3, 0.])
            .map(|(x, dy)| c + vec2(x, dy * y))
            .collect()
    };
    p.line(side(1.), pen);
    if hidden {
        for x in [-5., 0., 5.] {
            let at = c + vec2(x, if x == 0. { 4.2 } else { 2.3 });
            p.line_segment([at, at + vec2(x * 0.25, 2.)], pen);
        }
    } else {
        p.line(side(-1.), pen);
        p.circle_filled(c, 2.2, tint);
    }
}

fn lock(p: &Painter, c: Pos2, locked: bool, tint: Color32) {
    let pen = Stroke::new(1.35, tint);
    let body = Rect::from_center_size(c + vec2(0., 2.8), vec2(10., 7.4));
    p.rect_stroke(body, 2, pen, StrokeKind::Middle);
    let hook = c + vec2(if locked { 0. } else { 0.4 }, if locked { 0. } else { -1. });
    p.line(
        vec![
            c + vec2(-3., -1.),
            hook + vec2(-3., -3.4),
            hook + vec2(-2.1, -5.5),
            hook + vec2(0., -6.3),
            hook + vec2(2.1, -5.5),
            hook + vec2(3., -3.4),
            hook + vec2(3., if locked { -1. } else { -3.4 }),
        ],
        pen,
    );
    if locked {
        p.circle_filled(body.center(), 1.25, tint);
    }
}

impl Level {
    pub(super) fn filter_menu(&mut self, ui: &mut Ui, l: Lang) {
        let selected = self.current.selected.is_some();
        let (hidden, locked) = self.filter_counts();
        let active = !self.filters_suspended();
        ui.separator();
        for (enabled, action, text) in [
            (
                selected,
                FilterAction::HideSelected,
                l.t("Seçimi gizle", "Hide selection"),
            ),
            (
                selected,
                FilterAction::LockSelected,
                l.t("Seçimi kilitle", "Lock selection"),
            ),
            (
                hidden > 0,
                FilterAction::ShowAll,
                l.t("Gizlenenleri göster", "Show hidden objects"),
            ),
            (
                locked > 0,
                FilterAction::UnlockAll,
                l.t("Tüm kilitleri aç", "Unlock all"),
            ),
            (
                hidden + locked > 0,
                FilterAction::Reset,
                l.t(
                    "Gizlemeleri ve kilitleri sıfırla",
                    "Reset visibility and locks",
                ),
            ),
        ] {
            if ui
                .add_enabled(active && enabled, egui::Button::new(text))
                .clicked()
            {
                self.filter_action = Some(action);
                ui.close();
            }
        }
    }

    pub(super) fn filter_header(&mut self, ui: &Ui, rect: Rect, l: Lang) {
        let p = ui.painter();
        let (hidden, locked) = self.filter_counts();
        let count = hidden + locked;
        if count == 0 || self.filters_suspended() {
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                l.t("Görünüm", "View"),
                bold(10.5),
                MUTED,
            );
            return;
        }
        let r = ui.interact(rect, ui.id().with("tree-filter-reset"), Sense::click());
        #[cfg(test)]
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new("tree-filter-reset"), rect));
        let reset = l.t(
            "Gizlemeleri ve kilitleri sıfırla",
            "Reset visibility and locks",
        );
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, reset));
        let tint = if r.hovered() { TEXT } else { WARM };
        let button = rect.shrink2(vec2(0., 3.));
        p.rect_filled(
            button,
            4,
            if r.hovered() {
                HOVER
            } else {
                WARM.gamma_multiply(0.12)
            },
        );
        if r.has_focus() {
            p.rect_stroke(button, 4, (1., tint), StrokeKind::Inside);
        }
        let center = rect.left_center() + vec2(10., 0.);
        let pen = Stroke::new(1.35, tint);
        p.line(
            (0..=16)
                .map(|step| center + egui::Vec2::angled(-2.55 + step as f32 * 0.33) * 5.)
                .collect(),
            pen,
        );
        p.line(
            vec![
                center + vec2(-4., -6.),
                center + vec2(-4., -2.),
                center + vec2(0., -2.),
            ],
            pen,
        );
        p.text(
            rect.center() + vec2(8., 0.),
            Align2::CENTER_CENTER,
            if count > 999 {
                "999+".to_owned()
            } else {
                count.to_string()
            },
            bold(11.),
            tint,
        );
        if r.on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_ui(|ui| {
                ui.strong(reset);
                ui.label(format!(
                    "{hidden} {}   ·   {locked} {}",
                    l.t("gizli", "hidden"),
                    l.t("kilitli", "locked")
                ));
                ui.small(self.filter_scope(l));
            })
            .clicked()
        {
            self.filter_action = Some(FilterAction::Reset);
        }
    }

    fn filter_scope(&self, l: Lang) -> &'static str {
        if self.filters_suspended() {
            l.t(
                "Görünüm araçları şu anda devre dışı",
                "View controls are currently unavailable",
            )
        } else if self.isolated() {
            l.t(
                "Yalnızca bu yalıtım sırasında",
                "Only during this isolation",
            )
        } else {
            l.t("Bu Mac’te, bu sahneye özel", "For this scene on this Mac")
        }
    }

    fn state_hint(&self, ui: &mut Ui, l: Lang, i: usize, is_eye: bool) {
        let flags = self.row_flags(i);
        let (title, inherited) = if is_eye {
            (l.t("Gizli", "Hidden"), flags.inherited_hidden)
        } else {
            (
                l.t("Seçime kilitli", "Selection locked"),
                flags.inherited_locked,
            )
        };
        if !inherited {
            ui.label(title);
            return;
        }
        // Resolve the responsible ancestor only on hover, including in a flat search.
        let nodes = &self.current.doc.nodes;
        let index: HashMap<_, _> = nodes
            .iter()
            .enumerate()
            .map(|(k, n)| (n.id.as_str(), k))
            .collect();
        let mut owner = i;
        while let Some(parent) = nodes[owner].parent.as_deref().and_then(|id| index.get(id)) {
            owner = *parent;
            let f = self.row_flags(owner);
            if !(if is_eye {
                f.inherited_hidden
            } else {
                f.inherited_locked
            }) {
                break;
            }
        }
        ui.label(format!(
            "{title} · {} · {}",
            l.t("Üst nesne", "Parent"),
            label(&nodes[owner])
        ));
    }

    pub(super) fn filter_hint(&self, ui: &mut Ui, l: Lang, i: usize) {
        let flags = self.row_flags(i);
        if flags.hidden {
            self.state_hint(ui, l, i, true);
        }
        if flags.locked {
            self.state_hint(ui, l, i, false);
        }
    }

    pub(super) fn filter_row(&mut self, ui: &Ui, rect: Rect, l: Lang, i: usize) {
        let flags = self.row_flags(i);
        let id = self.current.doc.nodes[i].id.as_str();
        let suspended = self.filters_suspended();
        let p = ui.painter();
        for (key, area, active, inherited, action, title, accent) in [
            (
                "eye",
                rect.with_max_x(rect.center().x),
                flags.hidden,
                flags.inherited_hidden,
                FilterAction::Hide(i),
                if flags.hidden {
                    l.t("Göster", "Show")
                } else {
                    l.t("Gizle", "Hide")
                },
                BLUE,
            ),
            (
                "lock",
                rect.with_min_x(rect.center().x),
                flags.locked,
                flags.inherited_locked,
                FilterAction::Lock(i),
                if flags.locked {
                    l.t("Kilidi aç", "Unlock")
                } else {
                    l.t("Seçimi kilitle", "Lock selection")
                },
                WARM,
            ),
        ] {
            let is_eye = key == "eye";
            let enabled = !inherited && !suspended;
            let r = ui.interact(
                area,
                ui.id().with(("tree-filter", id, key)),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            #[cfg(test)]
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::new(("tree-filter", id, key)), area));
            r.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, active, title)
            });
            let hover = enabled && r.hovered();
            let tint = if suspended && !active {
                LINE
            } else if inherited {
                accent.gamma_multiply(0.58)
            } else if active {
                accent
            } else if hover {
                TEXT
            } else {
                MUTED
            };
            let button = area.shrink2(vec2(1., 2.));
            if hover || (active && enabled) {
                p.rect_filled(
                    button,
                    4,
                    if hover {
                        HOVER
                    } else {
                        accent.gamma_multiply(0.13)
                    },
                );
            }
            if r.has_focus() {
                p.rect_stroke(button, 4, (1., tint), StrokeKind::Inside);
            }
            if is_eye {
                eye(p, area.center(), active, tint);
            } else {
                lock(p, area.center(), active, tint);
            }
            if hover {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if r.on_hover_ui(|ui| {
                let node = &self.current.doc.nodes[i];
                ui.strong(label(node));
                if inherited {
                    self.state_hint(ui, l, i, is_eye);
                } else if enabled {
                    ui.label(title);
                }
                if is_eye && (node.sun.is_some() || node.light.is_some()) {
                    ui.small(l.t("Aydınlatma açık kalır", "Lighting stays on"));
                } else if is_eye && node.camera.is_some() {
                    ui.small(l.t("Oyun kamerası değişmez", "Game camera is unchanged"));
                }
                ui.small(self.filter_scope(l));
            })
            .clicked()
                && enabled
            {
                self.filter_action = Some(action);
            }
        }
    }
}
