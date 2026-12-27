// The scene occupies a single native rectangle. Resize it only on drop, so
// dragging a divider never rebuilds the renderer on every pointer event.
use super::theme::*;
use egui::{Align2, Color32, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};

pub(super) const TOP: f32 = 78.;
pub(super) const STATUS: f32 = 26.;
pub(super) const HEADER: f32 = 30.;
pub(super) const SIDE: f32 = 320.;
pub(super) const TRAY: f32 = 210.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(super) enum Tab {
    Tree,
    Details,
    World,
    Content,
    Log,
    Stats,
}
impl Tab {
    pub const ALL: [Self; 6] = [
        Self::Tree,
        Self::Details,
        Self::World,
        Self::Content,
        Self::Log,
        Self::Stats,
    ];
    pub fn name(self, l: Lang) -> &'static str {
        match self {
            Self::Tree => l.t("Sahne ağacı", "Outliner"),
            Self::Details => l.t("Ayrıntılar", "Details"),
            Self::World => l.t("Dünya", "World"),
            Self::Content => l.t("İçerik", "Content"),
            Self::Log => l.t("Çıktı günlüğü", "Output log"),
            Self::Stats => l.t("Performans", "Performance"),
        }
    }
    fn home(self) -> usize {
        match self {
            Self::Tree => RIGHT,
            Self::Details | Self::World => LOWER,
            _ => BOTTOM,
        }
    }
}
const LEFT: usize = 0;
const RIGHT: usize = 1;
const LOWER: usize = 2;
const BOTTOM: usize = 3;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Layout {
    pub(super) lang: Lang,
    groups: [Vec<Tab>; 4],
    active: [Option<Tab>; 4],
    left: f32,
    right: f32,
    split: f32,
    bottom: f32,
}
impl Default for Layout {
    fn default() -> Self {
        use Tab::*;
        Self {
            lang: Lang::Tr,
            groups: [
                vec![],
                vec![Tree],
                vec![Details, World],
                vec![Content, Log, Stats],
            ],
            active: [None, Some(Tree), Some(Details), Some(Content)],
            left: 268.,
            right: SIDE,
            split: 0.425,
            bottom: TRAY,
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Geometry {
    pub view: Rect,
    groups: [Option<Rect>; 4],
    body: Rect,
}
impl Layout {
    pub(super) fn path() -> Option<PathBuf> {
        if let Some(folder) = std::env::var_os("LUMA_EDITOR_LAYOUT") {
            return Some(PathBuf::from(folder).join("layout-v1.json"));
        }
        Some(
            PathBuf::from(std::env::var_os("HOME")?)
                .join("Library/Application Support/Luma/Editor/layout-v1.json"),
        )
    }
    pub(super) fn valid(&self) -> bool {
        let bounded = [self.left, self.right, self.bottom]
            .iter()
            .all(|v| (80.0..=4096.).contains(v))
            && (0.1..=0.9).contains(&self.split);
        let unique = Tab::ALL
            .iter()
            .all(|t| self.groups.iter().flatten().filter(|v| *v == t).count() <= 1);
        bounded
            && unique
            && self
                .groups
                .iter()
                .zip(self.active)
                .all(|(g, t)| t.map_or(g.is_empty(), |v| g.contains(&v)))
    }
    pub fn load() -> Self {
        Self::path()
            .as_deref()
            .map(Self::load_from)
            .unwrap_or_default()
    }
    pub(super) fn load_from(path: &std::path::Path) -> Self {
        super::workspace::read_settings(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(Self::valid)
            .unwrap_or_default()
    }
    pub fn save(&self) -> io::Result<()> {
        let path = Self::path().ok_or_else(|| io::Error::other("HOME"))?;
        self.save_to(&path)
    }
    pub(super) fn save_to(&self, path: &std::path::Path) -> io::Result<()> {
        if !self.valid() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "layout-v1.json",
            ));
        }
        super::workspace::save_settings(path, self)
    }
    pub(super) fn preset(&mut self, i: usize) {
        self.reset();
        if i == 1 {
            self.place(Tab::Tree, LEFT);
            self.left = 244.;
            self.right = 332.;
            self.bottom = 174.;
        } else if i == 2 {
            self.groups[BOTTOM].clear();
            self.active[BOTTOM] = None;
            self.right = 288.;
            self.split = 0.36;
        }
    }
    pub fn reset(&mut self) {
        *self = Self {
            lang: self.lang,
            ..Self::default()
        };
    }
    fn group(&self, t: Tab) -> Option<usize> {
        self.groups.iter().position(|g| g.contains(&t))
    }
    pub(super) fn current(&self, t: Tab) -> bool {
        self.active.contains(&Some(t))
    }
    pub(super) fn open(&mut self, t: Tab) {
        let i = self.group(t).unwrap_or_else(|| {
            let i = t.home();
            self.groups[i].push(t);
            i
        });
        self.active[i] = Some(t);
    }
    pub(super) fn close(&mut self, t: Tab) {
        if let Some(i) = self.group(t) {
            self.groups[i].retain(|x| *x != t);
            if self.active[i] == Some(t) {
                self.active[i] = self.groups[i].first().copied();
            }
        }
    }
    fn place(&mut self, t: Tab, i: usize) {
        if self.group(t) != Some(i) {
            self.close(t);
            self.groups[i].push(t);
        }
        self.active[i] = Some(t);
    }
    pub(super) fn geometry(&self, screen: Rect) -> Geometry {
        let body = Rect::from_min_max(screen.min + vec2(0., TOP), screen.max - vec2(0., STATUS));
        if screen.width() < 280. || screen.height() < 272. {
            return Geometry {
                view: screen,
                groups: [None; 4],
                body: screen,
            };
        }
        let mut groups = [None; 4];
        let mut view = body;
        let left = self.active[LEFT].is_some();
        let right = self.active[RIGHT].is_some() || self.active[LOWER].is_some();
        let max_width =
            ((body.width() - 200.) / (u8::from(left) + u8::from(right)).max(1) as f32).max(1.);
        if left {
            view.min.x += self.left.max(208.).min(max_width).round();
            groups[LEFT] = Some(Rect::from_min_max(
                body.min,
                pos2(view.left(), body.bottom()),
            ));
        }
        if right {
            view.max.x -= self.right.max(224.).min(max_width).round();
            let r = Rect::from_min_max(pos2(view.right(), body.top()), body.max);
            if self.active[RIGHT].is_some() && self.active[LOWER].is_some() {
                let y = (r.top() + r.height() * self.split.clamp(0.2, 0.8))
                    .round()
                    .clamp(r.top() + 80., r.bottom() - 80.);
                groups[RIGHT] = Some(Rect::from_min_max(r.min, pos2(r.right(), y)));
                groups[LOWER] = Some(Rect::from_min_max(pos2(r.left(), y), r.max));
            } else {
                groups[if self.active[RIGHT].is_some() {
                    RIGHT
                } else {
                    LOWER
                }] = Some(r)
            }
        }
        if self.active[BOTTOM].is_some() {
            let end = view.right_bottom();
            view.max.y -= self
                .bottom
                .max(112.)
                .min((body.height() - 148.).max(80.))
                .round();
            groups[BOTTOM] = Some(Rect::from_min_max(view.left_bottom(), end));
        }
        Geometry { view, groups, body }
    }
    pub fn physical(&self, w: u32, h: u32, scale: f64) -> [u32; 4] {
        let scale = scale as f32;
        if w == 0 || h == 0 || h as f32 / scale < 272. || w as f32 / scale < 240. {
            return [0, 0, w.max(1), h.max(1)];
        }
        let r = self
            .geometry(Rect::from_min_size(
                Pos2::ZERO,
                vec2(w as f32, h as f32) / scale,
            ))
            .view;
        let x = (r.left() * scale).round() as u32;
        let y = (r.top() * scale).round() as u32;
        [
            x,
            y,
            ((r.right() * scale).round() as u32)
                .saturating_sub(x)
                .max(1),
            ((r.bottom() * scale).round() as u32)
                .saturating_sub(y)
                .max(1),
        ]
    }
}

#[derive(Default)]
pub(super) struct Drag {
    tab: Option<Tab>,
}
impl Drag {
    pub fn active(&self) -> bool {
        self.tab.is_some()
    }
    pub fn cancel(&mut self) {
        self.tab = None
    }
}

fn text(ui: &Ui, p: Pos2, value: &str, color: Color32) {
    ui.painter()
        .text(p, Align2::LEFT_CENTER, value, bold(12.), color);
}

fn target(g: Geometry, p: Pos2) -> Option<(usize, Rect)> {
    let r = g.body;
    if !r.contains(p) {
        return None;
    }
    for (i, rect) in g.groups.iter().enumerate() {
        if let Some(rect) = rect
            && rect.contains(p)
        {
            if i == RIGHT && g.groups[LOWER].is_none() && p.y > rect.center().y {
                return Some((LOWER, Rect::from_min_max(rect.left_center(), rect.max)));
            }
            if i == LOWER && g.groups[RIGHT].is_none() && p.y < rect.center().y {
                return Some((RIGHT, Rect::from_min_max(rect.min, rect.right_center())));
            }
            return Some((i, *rect));
        }
    }
    let v = g.view;
    let edge = (v.width() * 0.24).min(168.);
    if p.x < v.left() + edge {
        Some((LEFT, Rect::from_min_size(v.min, vec2(edge, v.height()))))
    } else if p.x > v.right() - edge {
        Some((
            RIGHT,
            Rect::from_min_max(pos2(v.right() - edge, v.top()), v.max),
        ))
    } else if p.y > v.bottom() - (v.height() * 0.3).min(120.) {
        Some((
            BOTTOM,
            Rect::from_min_max(pos2(v.left(), v.bottom() - v.height() * 0.3), v.max),
        ))
    } else {
        None
    }
}

impl Layout {
    pub(super) fn panels(
        &mut self,
        ui: &mut Ui,
        g: Geometry,
        drag: &mut Drag,
        mut show: impl FnMut(Tab, &mut Ui),
    ) {
        for (i, area) in g.groups.into_iter().enumerate() {
            let (Some(r), Some(active)) = (area, self.active[i]) else {
                continue;
            };
            let head = Rect::from_min_size(r.min, vec2(r.width(), HEADER));
            let p = ui.painter();
            p.rect_filled(r, 0, PANEL);
            p.rect_filled(head, 0, BG);
            let bar = Rect::from_min_max(head.min + vec2(3., 0.), head.max - vec2(27., 0.));
            let mut header =
                ui.new_child(egui::UiBuilder::new().id_salt(("tabs", i)).max_rect(bar));
            header.set_clip_rect(bar);
            // Reveal a newly activated tab once. Horizontal scrolling must
            // still reach the other tabs while this one remains selected.
            let key = header.id().with("visible-tab");
            let reveal = ui.data_mut(|d| {
                let changed = d.get_temp::<Tab>(key) != Some(active);
                d.insert_temp(key, active);
                changed
            });
            egui::ScrollArea::horizontal()
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .auto_shrink([false, false])
                .show(&mut header, |ui| {
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    ui.horizontal(|ui| {
                        let full_width: f32 = self.groups[i]
                            .iter()
                            .map(|t| {
                                ui.painter()
                                    .layout_no_wrap(t.name(self.lang).into(), bold(12.), TEXT)
                                    .size()
                                    .x
                                    + 42.
                            })
                            .sum();
                        for tab in self.groups[i].clone() {
                            let label = if full_width > bar.width() {
                                match tab {
                                    Tab::Log => self.lang.t("Günlük", "Log"),
                                    Tab::Stats => self.lang.t("Ölçüm", "Stats"),
                                    Tab::Tree => self.lang.t("Sahne", "Scene"),
                                    _ => tab.name(self.lang),
                                }
                            } else {
                                tab.name(self.lang)
                            };
                            let selected = active == tab;
                            let w = ui
                                .painter()
                                .layout_no_wrap(label.into(), bold(12.), TEXT)
                                .size()
                                .x
                                + 42.;
                            let (b, res) =
                                ui.allocate_exact_size(vec2(w, HEADER), Sense::click_and_drag());
                            let res = res.on_hover_cursor(CursorIcon::Grab);
                            if selected || res.hovered() {
                                ui.painter().rect_filled(
                                    b,
                                    0,
                                    if selected { PANEL } else { FIELD },
                                );
                            }
                            if selected {
                                ui.painter().rect_filled(
                                    Rect::from_min_size(b.min, vec2(b.width(), 2.)),
                                    0,
                                    BLUE,
                                );
                                if reveal
                                    && !bar.contains_rect(b)
                                    && drag.tab.is_none()
                                    && !ui.input(|i| i.pointer.any_down())
                                {
                                    res.scroll_to_me(None);
                                }
                            }
                            let color = if selected { TEXT } else { MUTED };
                            super::icons::tab(
                                ui.painter(),
                                b.left_center() + vec2(16., 0.),
                                tab,
                                if selected { BLUE } else { color },
                            );
                            text(ui, b.left_center() + vec2(30., 0.), label, color);
                            if res.clicked() {
                                self.active[i] = Some(tab);
                            }
                            if res.drag_started() {
                                drag.tab = Some(tab);
                            }
                            res.on_hover_text(self.lang.t(
                                "Taşımak için sekmeyi kenara sürükle",
                                "Drag tab to an edge to dock",
                            ));
                        }
                    });
                });
            let b = Rect::from_center_size(head.right_center() - vec2(14., 0.), vec2(22., 22.));
            let close = ui
                .interact(b, ui.id().with(("close", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let color = if close.hovered() { TEXT } else { MUTED };
            for sign in [1., -1.] {
                ui.painter().line_segment(
                    [
                        b.center() - vec2(3.5, 3.5 * sign),
                        b.center() + vec2(3.5, 3.5 * sign),
                    ],
                    Stroke::new(1.2, color),
                );
            }
            if close
                .on_hover_text(self.lang.t("Sekmeyi kapat", "Close tab"))
                .clicked()
            {
                self.close(active);
            }
            let rect = Rect::from_min_max(r.min + vec2(3., HEADER + 2.), r.max - vec2(3., 2.));
            let mut child = ui.new_child(egui::UiBuilder::new().id_salt(active).max_rect(rect));
            child.set_clip_rect(rect);
            show(active, &mut child);
        }
        self.dividers(ui, g);
        if let Some(tab) = drag.tab {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let drop = pointer.and_then(|p| target(g, p));
            if let Some((_, dest)) = drop {
                let dest = dest.shrink(3.);
                let p = ui
                    .ctx()
                    .layer_painter(egui::LayerId::new(egui::Order::Tooltip, "drop".into()));
                p.rect_filled(dest, 5, Color32::from_rgba_unmultiplied(43, 132, 236, 65));
                p.rect_stroke(dest, 5, Stroke::new(2., BLUE), StrokeKind::Inside);
                p.text(
                    dest.center(),
                    Align2::CENTER_CENTER,
                    tab.name(self.lang),
                    bold(14.),
                    TEXT,
                );
            } else if let Some(p) = pointer {
                ui.painter().text(
                    p + vec2(0., 20.),
                    Align2::CENTER_CENTER,
                    self.lang
                        .t("Kenara veya sekmeye bırak", "Drop on an edge or tab"),
                    bold(13.),
                    TEXT,
                );
            }
            if !ui.input(|i| i.pointer.primary_down()) {
                if ui.input(|i| i.pointer.primary_released())
                    && let Some((i, _)) = drop
                {
                    self.place(tab, i);
                }
                drag.cancel();
            }
        }
    }

    fn dividers(&mut self, ui: &mut Ui, g: Geometry) {
        let r = g.body;
        for (i, rect) in g.groups.into_iter().enumerate() {
            let Some(rect) = rect else { continue };
            let horizontal = i == BOTTOM || i == LOWER && g.groups[RIGHT].is_some();
            let (a, b) = if horizontal {
                (rect.left_top(), rect.right_top())
            } else if i == LEFT {
                (rect.right_top(), rect.right_bottom())
            } else {
                (rect.left_top(), r.right_bottom() - vec2(rect.width(), 0.))
            };
            let line = Rect::from_two_pos(a, b);
            let area = line.expand2(if horizontal {
                vec2(0., 3.)
            } else {
                vec2(3., 0.)
            });
            let response = ui
                .interact(area, ui.id().with(("resize", i)), Sense::drag())
                .on_hover_cursor(if horizontal {
                    CursorIcon::ResizeVertical
                } else {
                    CursorIcon::ResizeHorizontal
                });
            let active = response.hovered() || response.dragged();
            ui.painter()
                .with_clip_rect(rect)
                .line_segment([a, b], Stroke::new(2., if active { BLUE } else { BG }));
            if (response.dragged() || response.drag_stopped())
                && let Some(p) = response.interact_pointer_pos()
            {
                let (delta, val) = if horizontal {
                    let y = p.y.clamp(r.top() + 80., r.bottom() - 80.);
                    (
                        vec2(0., y - a.y),
                        if i == BOTTOM {
                            r.bottom() - y
                        } else {
                            ((y - r.top()) / r.height()).clamp(0.2, 0.8)
                        },
                    )
                } else {
                    let x = p.x.clamp(r.left() + 140., r.right() - 140.);
                    (
                        vec2(x - a.x, 0.),
                        if i == LEFT {
                            x - r.left()
                        } else {
                            r.right() - x
                        },
                    )
                };
                if response.drag_stopped() {
                    match i {
                        LEFT => self.left = val.min(4096.),
                        BOTTOM => self.bottom = val.min(4096.),
                        LOWER if horizontal => self.split = val,
                        _ => self.right = val.min(4096.),
                    }
                } else {
                    let p = ui
                        .ctx()
                        .layer_painter(egui::LayerId::new(egui::Order::Tooltip, "split".into()));
                    p.line_segment([a + delta, b + delta], Stroke::new(1., BLUE));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "dock_tests.rs"]
mod tests;
