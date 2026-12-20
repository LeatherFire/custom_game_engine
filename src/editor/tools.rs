//! Controls in the workspace complement the native menu bar.
use super::{
    Action,
    edit::{Change, Pose, Session},
    gizmo::{Gizmo, Tool},
    theme::*,
};
use egui::{Align2, Color32, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use glam::{Mat4, Vec3};
use luma_engine::Engine;

#[derive(Default)]
pub(super) struct Tools {
    pub doc: Session,
    pub editing: bool,
    pub tool: Tool,
    pub gizmo: Gizmo,
    pub local: bool,
    pub delta: Option<(u64, Change)>,
    pub cancel: bool,
    pub confirm: Option<Action>,
    pub resolution: Option<bool>,
    pub confirmed: Option<Action>,
    pub selected: Option<(u64, Pose)>,
    pub saved: bool,
    pub blocked_message: Option<String>,
    camera: Mat4,
    origin: [f64; 3],
    bounds: Option<[[f32; 3]; 8]>,
}

impl Tools {
    pub fn refresh(&mut self, engine: &Engine, key: Option<u64>) {
        let selected = key
            .filter(|_| self.editing)
            .and_then(|k| self.doc.target(k).map(|(_, pose)| (k, pose)));
        if self.selected.map(|s| s.0) != selected.map(|s| s.0) {
            self.gizmo.cancel();
            self.cancel |= self.doc.pending();
        }
        self.selected = selected;
        self.bounds = selected.and_then(|(k, _)| engine.editor_bounds(k));
        (self.camera, self.origin) = engine.editor_camera();
    }
    pub fn overlay(&mut self, ui: &mut Ui, view: Rect) {
        let Some((key, pose)) = self.selected else {
            return;
        };
        if let Some(points) = self.bounds {
            let p = ui.painter().with_clip_rect(view);
            let dots = points.map(|v| {
                let clip = self.camera * Vec3::from_array(v).extend(1.);
                let ndc = clip.truncate() / clip.w;
                (clip.w > 0. && (0. ..=1.).contains(&ndc.z))
                    .then_some(view.center() + vec2(ndc.x, -ndc.y) * view.size() * 0.5)
            });
            for (a, start) in dots.iter().enumerate() {
                let Some(start) = *start else { continue };
                for bit in [1, 2, 4] {
                    if a & bit == 0
                        && let Some(end) = dots[a | bit]
                    {
                        let edge = end - start;
                        let frac = (11. / edge.length().max(1.)).min(0.5);
                        p.line_segment([start, end], Stroke::new(0.8, WARM.gamma_multiply(0.42)));
                        for seg in [[start, start + edge * frac], [end, end - edge * frac]] {
                            p.line_segment(seg, Stroke::new(2.8, Color32::from_black_alpha(115)));
                            p.line_segment(seg, Stroke::new(1.55, WARM));
                        }
                    }
                }
            }
        }
        if let Some(change) = self.gizmo.show(
            ui,
            view,
            self.camera,
            self.origin,
            pose,
            self.tool,
            self.local || self.tool == Tool::Scale,
        ) {
            self.delta = Some((key, change));
        }
    }
    pub fn toolbar(&mut self, ui: &mut Ui, l: Lang, w: f32, out: &mut Option<Action>) {
        let p = ui.painter().clone();
        let small = w < 905.;
        let mut x = 108.;
        let y = 17.;
        let mut button = |icon: Icon, text: &str, tip: &str, active: bool, enabled: bool| {
            let size = if small || text.is_empty() {
                0.
            } else {
                p.layout_no_wrap(text.into(), bold(11.5), TEXT).size().x + 6.
            };
            let b = Rect::from_min_size(pos2(x, 4.), vec2(30. + size, 26.));
            x = b.right() + 2.;
            let r = ui.interact(b, ui.id().with(("edit", icon)), egui::Sense::click());
            let color = if !enabled {
                LINE
            } else if active {
                BLUE
            } else if r.hovered() {
                TEXT
            } else {
                MUTED
            };
            if enabled && (active || r.hovered()) {
                p.rect_filled(
                    b,
                    4,
                    if active {
                        Color32::from_rgb(38, 63, 91)
                    } else {
                        HOVER
                    },
                );
            }
            icon.paint(&p, pos2(b.left() + 15., y), color);
            if size > 0. {
                p.text(
                    b.left_center() + vec2(27., 0.),
                    Align2::LEFT_CENTER,
                    text,
                    bold(11.5),
                    color,
                );
            }
            let r = if enabled {
                r.on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                r
            };
            let clicked = r.on_hover_text(tip).clicked() && enabled;
            if matches!(icon, Icon::Space | Icon::Reset | Icon::Redo) && !small {
                x += 6.;
                p.vline(x, 8. ..=26., Stroke::new(1., LINE));
                x += 6.;
            }
            clicked
        };
        for (mode, icon, name) in [
            (Tool::Select, Icon::Pointer, l.t("Seç", "Select")),
            (Tool::Move, Icon::Move, l.t("Taşı", "Move")),
            (Tool::Rotate, Icon::Rotate, l.t("Döndür", "Rotate")),
            (Tool::Scale, Icon::Scale, l.t("Ölçek", "Scale")),
        ] {
            if button(icon, name, name, self.tool == mode, self.editing) {
                self.tool = mode;
                self.gizmo.cancel();
            }
        }
        let local = self.local || self.tool == Tool::Scale;
        let space = if local {
            l.t("Yerel", "Local")
        } else {
            l.t("Dünya", "World")
        };
        if button(
            Icon::Space,
            space,
            l.t("Yerel veya dünya eksenleri", "Local or world axes"),
            local,
            self.editing && self.tool != Tool::Scale,
        ) {
            self.local = !self.local;
        }
        let can = self.selected.is_some();
        if button(
            Icon::Drop,
            "",
            l.t("Zemine oturt", "Snap to ground"),
            false,
            can,
        ) {
            *out = Some(Action::Ground)
        }
        if button(
            Icon::Reset,
            "",
            l.t("Nesneyi sıfırla", "Reset transform"),
            false,
            can,
        ) {
            *out = Some(Action::Revert)
        }
        if button(
            Icon::Undo,
            "",
            l.t("Geri al · ⌘Z", "Undo · ⌘Z"),
            false,
            self.editing && self.doc.can_undo(),
        ) {
            *out = Some(Action::Undo)
        }
        if button(
            Icon::Redo,
            "",
            l.t("Yinele · ⇧⌘Z", "Redo · ⇧⌘Z"),
            false,
            self.editing && self.doc.can_redo(),
        ) {
            *out = Some(Action::Redo)
        }
        if button(
            Icon::Save,
            l.t("Kaydet", "Save"),
            l.t("Sahneyi kaydet · ⌘S", "Save scene · ⌘S"),
            self.doc.dirty(),
            self.doc.can_save(),
        ) {
            *out = Some(Action::Save)
        }
        if w - x > 260. || small {
            let (label, color) = if self.doc.blocked() {
                (l.t("Çakışma", "Conflict"), WARM)
            } else if self.doc.dirty() {
                (l.t("Değiştirildi", "Modified"), WARM)
            } else if self.saved {
                (l.t("Kaydedildi", "Saved"), GREEN)
            } else if self.editing {
                (l.t("Düzenleme", "Editing"), MUTED)
            } else {
                (l.t("Önizleme", "Preview"), GREEN)
            };
            let r = Rect::from_min_max(pos2(x + 4., 4.), pos2(w - 103., 30.));
            p.text(
                r.right_center(),
                Align2::RIGHT_CENTER,
                label,
                bold(11.5),
                color,
            );
            ui.interact(r, ui.id().with("edit-state"), egui::Sense::hover())
                .on_hover_text(self.doc.path().display().to_string());
        }
    }

    pub fn confirm_dialog(&mut self, ctx: &egui::Context, l: Lang) {
        egui::Modal::new(egui::Id::new("unsaved-scene")).show(ctx, |ui| {
            ui.set_width(380.);
            ui.heading(l.t("Değişiklikler kaydedilsin mi?", "Save changes?"));
            ui.label(l.t(
                "Kaydetmeden devam edersen bu sahnedeki son değişiklikler silinir.",
                "Continuing without saving discards your changes to this scene.",
            ));
            ui.small(self.doc.path().display().to_string());
            if let Some(msg) = &self.blocked_message {
                ui.colored_label(WARM, msg);
            }
            ui.add_space(10.);
            ui.horizontal(|ui| {
                if ui.button(l.t("Vazgeç", "Cancel")).clicked() {
                    self.confirm = None;
                }
                if ui
                    .button(l.t("Kaydetmeden devam et", "Discard changes"))
                    .clicked()
                {
                    self.resolution = Some(false);
                }
                if ui
                    .button(
                        egui::RichText::new(l.t("Kaydet", "Save"))
                            .color(BLUE)
                            .strong(),
                    )
                    .clicked()
                {
                    self.resolution = Some(true);
                }
            });
        });
    }
}

#[derive(Hash, Copy, Clone)]
enum Icon {
    Pointer,
    Move,
    Rotate,
    Scale,
    Space,
    Drop,
    Reset,
    Undo,
    Redo,
    Save,
}
impl Icon {
    fn paint(self, p: &egui::Painter, c: Pos2, color: Color32) {
        let s = Stroke::new(1.4, color);
        let line = |points: &[(f32, f32)]| {
            p.add(egui::Shape::line(
                points.iter().map(|&(x, y)| c + vec2(x, y)).collect(),
                s,
            ));
        };
        match self {
            Self::Pointer => line(&[
                (-5., -7.),
                (6., 0.),
                (1., 1.),
                (4., 6.),
                (1., 7.),
                (-2., 2.),
                (-5., 5.),
                (-5., -7.),
            ]),
            Self::Move => {
                for v in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
                    p.line_segment([c, c + v * 8.], s);
                    p.add(egui::Shape::line(
                        vec![
                            c + v * 5. + v.rot90() * 3.,
                            c + v * 8.,
                            c + v * 5. - v.rot90() * 3.,
                        ],
                        s,
                    ));
                }
            }
            Self::Scale => {
                p.rect_stroke(
                    Rect::from_center_size(c, vec2(13., 13.)),
                    1,
                    s,
                    StrokeKind::Middle,
                );
                line(&[(-3., 3.), (3., -3.), (-1., -3.), (3., -3.), (3., 1.)]);
            }
            Self::Space => {
                p.circle_stroke(c, 7., s);
                line(&[(-7., 0.), (7., 0.)]);
                for a in [-3., 3.] {
                    line(&[(0., -7.), (a, -3.), (a, 3.), (0., 7.)]);
                }
            }
            Self::Rotate | Self::Reset => {
                let d = if matches!(self, Self::Reset) { -1. } else { 1. };
                p.add(egui::Shape::line(
                    (0..24)
                        .map(|i| c + vec2(d, 1.) * Vec2::angled(-0.65 + i as f32 * 0.224) * 6.5)
                        .collect(),
                    s,
                ));
                line(&[(0., -2.5), (0., -6.5), (-4. * d, -6.5)]);
            }
            Self::Undo | Self::Redo => {
                let d = if matches!(self, Self::Undo) { 1. } else { -1. };
                line(&[(-2. * d, -7.), (-7. * d, -2.), (-2. * d, 3.)]);
                line(&[
                    (-7. * d, -2.),
                    (2. * d, -2.),
                    (5. * d, -1.),
                    (7. * d, 2.),
                    (7. * d, 6.),
                ]);
            }
            Self::Drop => {
                line(&[(0., -7.), (0., 3.)]);
                line(&[(-4., -1.), (0., 3.), (4., -1.)]);
                line(&[(-7., 6.), (7., 6.)]);
            }
            Self::Save => {
                line(&[
                    (-6., -7.),
                    (3., -7.),
                    (7., -3.),
                    (7., 7.),
                    (-6., 7.),
                    (-6., -7.),
                ]);
                line(&[(-3., -7.), (-3., -2.), (3., -2.), (3., -7.)]);
                line(&[(-3., 7.), (-3., 2.), (4., 2.), (4., 7.)]);
            }
        }
    }
}
