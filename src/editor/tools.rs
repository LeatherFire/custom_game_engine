//! Controls in the workspace complement the native menu bar.
use super::{
    Action,
    content::PlaceKind,
    edit::{Change, LightChange, LightSpec, Pose, Session, SurfaceChange},
    gizmo::{Gizmo, Tool},
    theme::*,
};
use egui::{Align2, Color32, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use glam::{EulerRot, Mat4, Quat, Vec3};
use luma_engine::{Engine, editor_scene::LightInstance, game::LightKind};

#[derive(Default)]
pub(super) struct Tools {
    pub doc: Session,
    pub editing: bool,
    pub marquee: bool,
    pub hide_bounds: bool,
    pub hide_lights: bool,
    pub light_radius: bool,
    pub icons_only: bool,
    pub tool: Tool,
    pub gizmo: Gizmo,
    pub local: bool,
    pub delta: Option<(u64, Change)>,
    pub light_delta: Option<(u32, LightChange)>,
    pub surface_delta: Option<(u64, SurfaceChange)>,
    pub spawn: Option<(PlaceKind, Option<[f32; 2]>)>,
    pub cancel: bool,
    pub confirm: Option<Action>,
    pub resolution: Option<bool>,
    pub confirmed: Option<Action>,
    pub selected: Option<(u64, Pose)>,
    pub selected_light: Option<(u32, LightSpec)>,
    pub saved: bool,
    pub blocked_message: Option<String>,
    light_view: Vec2,
    pub visible_nodes: Vec<bool>,
    pub locked_nodes: Vec<bool>,
    camera: Mat4,
    origin: [f64; 3],
    bounds: Option<[[f32; 3]; 8]>,
    pub secondary: Vec<[[f32; 3]; 8]>,
    pub markers: Vec<([f64; 3], bool)>,
}

impl Tools {
    pub fn refresh(&mut self, engine: &Engine, key: Option<u64>, light: Option<u32>) {
        let selected = key
            .filter(|_| self.editing)
            .and_then(|k| self.doc.target(k).map(|(_, pose)| (k, pose)));
        let selected_light = light
            .filter(|_| self.editing)
            .and_then(|id| self.doc.light_target(id).map(|spec| (id, spec)));
        if self.selected.map(|s| s.0) != selected.map(|s| s.0)
            || self.selected_light.map(|l| l.0) != selected_light.map(|l| l.0)
        {
            self.gizmo.cancel();
            self.cancel |= self.doc.pending();
        }
        self.secondary.clear();
        self.markers.clear();
        self.selected = selected;
        self.visible_nodes.clear();
        self.locked_nodes.clear();
        self.gizmo.selecting = false;
        self.selected_light = selected_light;
        self.bounds = selected.and_then(|(k, _)| engine.editor_bounds(k));
        (self.camera, self.origin) = engine.editor_camera();
    }
    pub fn refresh_level(
        &mut self,
        engine: &Engine,
        selected: Option<(u64, Pose)>,
        key: Option<u64>,
    ) {
        self.secondary.clear();
        self.markers.clear();
        self.selected = selected;
        self.visible_nodes.clear();
        self.locked_nodes.clear();
        self.gizmo.selecting = true;
        self.selected_light = None;
        self.bounds = key.and_then(|k| engine.editor_bounds(k));
        (self.camera, self.origin) = engine.editor_camera();
    }
    pub fn projection(&self) -> (Mat4, [f64; 3]) {
        (self.camera, self.origin)
    }
    pub(super) fn project(&self, view: Rect, world: [f64; 3]) -> Option<Pos2> {
        let local = Vec3::new(
            (world[0] - self.origin[0]) as f32,
            (world[1] - self.origin[1]) as f32,
            (world[2] - self.origin[2]) as f32,
        );
        let clip = self.camera * local.extend(1.);
        let ndc = clip.truncate() / clip.w;
        (clip.w > 0. && (0. ..=1.).contains(&ndc.z))
            .then_some(view.center() + vec2(ndc.x, -ndc.y) * view.size() * 0.5)
    }
    /// Pick a light marker in normalized viewport coordinates `(0..1, 0..1)`.
    pub fn pick_light(&self, x: f32, y: f32, lights: &[LightInstance]) -> Option<u32> {
        if !self.editing || self.hide_lights || lights.is_empty() {
            return None;
        }
        // Hit-test in logical pixels, using the same projection as the marker.
        // A normalized radius grows into an ellipse in a wide viewport.
        let view = Rect::from_min_size(Pos2::ZERO, self.light_view);
        if !view.is_positive() {
            return None;
        }
        self.marker_at(view, pos2(x * view.width(), y * view.height()), lights)
    }

    fn show_light(&self, id: u32) -> bool {
        self.visible_nodes.is_empty()
            || id
                .checked_sub(1)
                .and_then(|i| self.visible_nodes.get(i as usize))
                .copied()
                .unwrap_or(false)
    }
    fn marker_at(&self, view: Rect, pointer: Pos2, lights: &[LightInstance]) -> Option<u32> {
        lights
            .iter()
            .filter(|light| {
                self.show_light(light.id)
                    && !light
                        .id
                        .checked_sub(1)
                        .and_then(|i| self.locked_nodes.get(i as usize))
                        .copied()
                        .unwrap_or(false)
            })
            .filter_map(|light| {
                let pos = self.project(view, light.spec.position)?;
                let d = pointer.distance(pos);
                (view.contains(pos) && d <= 12.).then_some((d, light.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, id)| id)
    }
    pub fn overlay(&mut self, ui: &mut Ui, view: Rect, lights: &[LightInstance]) {
        self.light_view = view.size();
        if self.editing && !self.hide_lights && !lights.is_empty() {
            let p = ui.painter().with_clip_rect(view);
            let active_id = self.selected_light.map(|(id, _)| id);
            if self.light_radius
                && let Some((_, spec)) = self.selected_light
            {
                super::workspace::light_volume(&p, view, self.camera, self.origin, spec);
            }
            let hover = ui
                .input(|i| i.pointer.hover_pos())
                .filter(|pos| view.contains(*pos))
                .and_then(|pos| self.marker_at(view, pos, lights));
            for light in lights {
                if !self.show_light(light.id) {
                    continue;
                }
                let Some(pos) = self.project(view, light.spec.position) else {
                    continue;
                };
                let active = active_id == Some(light.id);
                let focus = active || hover == Some(light.id);
                if !focus && !view.contains(pos) {
                    continue;
                }
                let [r, g, b] = light.spec.color.map(egui::ecolor::gamma_u8_from_linear_f32);
                let tint = if light.active {
                    Color32::from_rgb(r.max(120), g.max(120), b.max(120))
                } else {
                    MUTED
                };
                let radius = if focus { 10. } else { 6. };
                let spot = light.spec.kind == LightKind::Spot;
                // Only a selected or hovered cone needs a direction line.
                // In dense rooms the remaining fixtures use compact silhouettes.
                if spot && focus {
                    let distance = light.spec.range.min(1.35) as f64;
                    let tip = std::array::from_fn(|i| {
                        light.spec.position[i] + f64::from(light.spec.direction[i]) * distance
                    });
                    if let Some(end) = self.project(view, tip) {
                        p.line_segment([pos, end], Stroke::new(1.6, tint.gamma_multiply(0.85)));
                        p.circle_filled(end, 2.8, tint);
                    }
                }
                p.circle_filled(
                    pos,
                    radius,
                    Color32::from_rgba_unmultiplied(16, 19, 25, 183),
                );
                p.circle_stroke(
                    pos,
                    radius,
                    Stroke::new(
                        if focus { 1.8 } else { 1. },
                        if active { BLUE } else { tint },
                    ),
                );
                if spot {
                    let h = radius * 0.51;
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            pos + vec2(0., -h),
                            pos + vec2(h, h * 0.7),
                            pos + vec2(-h, h * 0.7),
                        ],
                        tint,
                        Stroke::NONE,
                    ));
                } else {
                    p.circle_filled(pos, radius * 0.42, tint);
                }
            }
        }
        if let Some((id, spec)) = self.selected_light {
            if self.marquee {
                return;
            }
            let mode = match self.tool {
                Tool::Rotate if spec.kind == LightKind::Spot => Tool::Rotate,
                Tool::Select => Tool::Select,
                _ => Tool::Move,
            };
            let rotation = if spec.kind == LightKind::Spot {
                let dir = Vec3::from_array(spec.direction).normalize_or(Vec3::NEG_Y);
                let (y, x, z) = Quat::from_rotation_arc(Vec3::NEG_Y, dir).to_euler(EulerRot::YXZ);
                [x, y, z].map(f32::to_degrees)
            } else {
                [0.; 3]
            };
            let pose = Pose {
                position: spec.position,
                rotation,
                scale: [1.; 3],
            };
            if let Some(change) =
                self.gizmo
                    .show(ui, view, self.camera, self.origin, pose, mode, false)
            {
                let mut next = spec;
                next.position = change.pose.position;
                if mode == Tool::Rotate && spec.kind == LightKind::Spot {
                    let [rx, ry, rz] = change.pose.rotation.map(f32::to_radians);
                    let q = Quat::from_euler(EulerRot::YXZ, ry, rx, rz).normalize();
                    next.direction = (q * Vec3::NEG_Y).normalize_or(Vec3::NEG_Y).to_array();
                }
                self.light_delta = Some((
                    id,
                    LightChange {
                        spec: next,
                        finished: change.finished,
                    },
                ));
            }
            return;
        }
        let Some((key, pose)) = self.selected else {
            return;
        };
        if !self.hide_bounds {
            let p = ui.painter().with_clip_rect(view);
            for &(pos, primary) in &self.markers {
                if let Some(point) = self.project(view, pos) {
                    p.circle_stroke(
                        point,
                        12.,
                        Stroke::new(2., if primary { WARM } else { BLUE }),
                    );
                }
            }
            for (points, color) in self
                .secondary
                .iter()
                .map(|pts| (pts, BLUE))
                .chain(self.bounds.iter().map(|pts| (pts, WARM)))
            {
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
                            p.line_segment(
                                [start, end],
                                Stroke::new(0.8, color.gamma_multiply(0.42)),
                            );
                            for seg in [[start, start + edge * frac], [end, end - edge * frac]] {
                                p.line_segment(
                                    seg,
                                    Stroke::new(2.8, Color32::from_black_alpha(115)),
                                );
                                p.line_segment(seg, Stroke::new(1.55, color));
                            }
                        }
                    }
                }
            }
        }
        if self.marquee {
            return;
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
    pub fn toolbar(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        w: f32,
        out: &mut Option<Action>,
        level: Option<&super::level::Level>,
    ) {
        let dirty = level.map_or_else(|| self.doc.dirty(), |s| s.dirty());
        let p = ui.painter().clone();
        let small = w < 1040. || self.icons_only;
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
            if matches!(icon, Icon::Space | Icon::Reset | Icon::Redo | Icon::Save) && !small {
                x += 6.;
                p.vline(x, 8. ..=26., Stroke::new(1., LINE));
                x += 6.;
            }
            clicked
        };
        for (mode, icon, name, shortcut) in [
            (Tool::Select, Icon::Pointer, l.t("Seç", "Select"), "Q"),
            (Tool::Move, Icon::Move, l.t("Taşı", "Move"), "W"),
            (Tool::Rotate, Icon::Rotate, l.t("Döndür", "Rotate"), "E"),
            (Tool::Scale, Icon::Scale, l.t("Ölçek", "Scale"), "R"),
        ] {
            if button(
                icon,
                name,
                &format!("{name}   {shortcut}"),
                self.tool == mode,
                self.editing,
            ) {
                self.tool = mode;
                self.gizmo.cancel();
            }
        }
        let group = level.is_some_and(|doc| doc.current.multiple());
        let local = !group && (self.local || self.tool == Tool::Scale);
        let space = if local {
            l.t("Yerel", "Local")
        } else {
            l.t("Dünya", "World")
        };
        if button(
            Icon::Space,
            space,
            if group {
                l.t(
                    "Seçim merkezi · Dünya eksenleri ve eşit ölçek",
                    "Selection center · World axes and uniform scale",
                )
            } else {
                l.t("Yerel veya dünya eksenleri", "Local or world axes")
            },
            local,
            self.editing && !group && self.tool != Tool::Scale,
        ) {
            self.local = !self.local;
        }
        let can_object = self.selected.is_some();
        let can_any = can_object || self.selected_light.is_some();
        if button(
            Icon::Drop,
            "",
            l.t("Zemine oturt", "Snap to ground"),
            false,
            can_object,
        ) {
            *out = Some(Action::Ground)
        }
        if button(
            Icon::Reset,
            "",
            l.t("Nesneyi sıfırla", "Reset transform"),
            false,
            can_any,
        ) {
            *out = Some(Action::Revert)
        }
        if button(
            Icon::Undo,
            "",
            l.t("Geri al · ⌘Z", "Undo · ⌘Z"),
            false,
            self.editing && level.map_or_else(|| self.doc.can_undo(), |s| s.can_undo()),
        ) {
            *out = Some(Action::Undo)
        }
        if button(
            Icon::Redo,
            "",
            l.t("Yinele · ⇧⌘Z", "Redo · ⇧⌘Z"),
            false,
            self.editing && level.map_or_else(|| self.doc.can_redo(), |s| s.can_redo()),
        ) {
            *out = Some(Action::Redo)
        }
        if button(
            Icon::Save,
            l.t("Kaydet", "Save"),
            l.t("Sahneyi kaydet · ⌘S", "Save scene · ⌘S"),
            dirty,
            level.map_or_else(|| self.doc.can_save(), |_| self.editing && dirty),
        ) {
            *out = Some(Action::Save)
        }
        if w >= 782. {
            if button(
                Icon::AddBox,
                "",
                l.t("Küp ekle", "Add cube"),
                false,
                self.editing && !self.doc.blocked(),
            ) {
                *out = Some(Action::AddBox);
            }
            if button(
                Icon::AddSphere,
                "",
                l.t("Küre ekle", "Add sphere"),
                false,
                self.editing && !self.doc.blocked(),
            ) {
                *out = Some(Action::AddSphere);
            }
            if button(
                Icon::Duplicate,
                "",
                l.t("Çoğalt · ⌘D", "Duplicate · ⌘D"),
                false,
                can_any,
            ) {
                *out = Some(Action::Duplicate);
            }
            if button(
                Icon::Delete,
                "",
                l.t("Sil · ⌘⌫", "Delete · ⌘⌫"),
                false,
                can_any,
            ) {
                *out = Some(Action::Delete);
            }
        }
        if w - x > 323. {
            let (label, color) = if self.doc.blocked() {
                (l.t("Çakışma", "Conflict"), WARM)
            } else if dirty {
                (l.t("Değiştirildi", "Modified"), WARM)
            } else if self.saved {
                (l.t("Kaydedildi", "Saved"), GREEN)
            } else if self.editing {
                (l.t("Düzenleme", "Editing"), MUTED)
            } else {
                (l.t("Önizleme", "Preview"), GREEN)
            };
            let r = Rect::from_min_max(pos2(x + 4., 4.), pos2(w - 221., 30.));
            p.text(
                r.right_center(),
                Align2::RIGHT_CENTER,
                label,
                bold(11.5),
                color,
            );
            ui.interact(r, ui.id().with("edit-state"), egui::Sense::hover())
                .on_hover_text(
                    level
                        .map(|s| format!("scenes/{}.luma.scene.json", s.source.key))
                        .unwrap_or_else(|| self.doc.path().display().to_string()),
                );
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
    AddBox,
    AddSphere,
    Duplicate,
    Delete,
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
            Self::AddBox => {
                line(&[
                    (0., -7.),
                    (6., -3.5),
                    (6., 3.5),
                    (0., 7.),
                    (-6., 3.5),
                    (-6., -3.5),
                    (0., -7.),
                ]);
                line(&[(-6., -3.5), (0., 0.), (6., -3.5)]);
                line(&[(0., 0.), (0., 7.)]);
                line(&[(3., -6.5), (7., -6.5)]);
                line(&[(5., -8.5), (5., -4.5)]);
            }
            Self::AddSphere => {
                p.circle_stroke(c, 6., s);
                p.add(egui::Shape::ellipse_stroke(c, vec2(6., 2.4), s));
                line(&[(3., -6.5), (7., -6.5)]);
                line(&[(5., -8.5), (5., -4.5)]);
            }
            Self::Duplicate => {
                p.rect_stroke(
                    Rect::from_center_size(c + vec2(-2., -2.), vec2(9., 9.)),
                    1,
                    s,
                    StrokeKind::Middle,
                );
                line(&[(3., -1.), (6., -1.), (6., 6.), (-1., 6.), (-1., 3.)]);
            }
            Self::Delete => {
                line(&[(-6., -4.), (6., -4.)]);
                line(&[(-2.5, -4.), (-2.5, -6.5), (2.5, -6.5), (2.5, -4.)]);
                line(&[(-4.5, -4.), (-3.5, 6.5), (3.5, 6.5), (4.5, -4.)]);
                line(&[(-1.5, -1.5), (-1.5, 4.)]);
                line(&[(1.5, -1.5), (1.5, 4.)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_shadow_picking_is_round_and_independent_of_zoom_and_width() {
        let mut tools = Tools {
            editing: true,
            camera: Mat4::IDENTITY,
            ..Default::default()
        };
        let lamp = |id, x| LightInstance {
            id,
            spec: LightSpec::default_spot([x, 0., 0.5]),
            active: true,
            shadow_faces: 0,
            shadow_faces_updated: 0,
        };
        let lamps = [lamp(2, 0.), lamp(1, 0.)];
        for size in [vec2(1800., 420.), vec2(350., 900.)] {
            tools.light_view = size;
            for offset in [vec2(11., 0.), vec2(0., -11.)] {
                let hit = |scale: f32| {
                    tools.pick_light(
                        0.5 + offset.x * scale / size.x,
                        0.5 + offset.y * scale / size.y,
                        &lamps,
                    )
                };
                assert_eq!(hit(1.), Some(1));
                assert_eq!(hit(1.2), None);
            }
        }
        tools.locked_nodes = vec![true, false];
        assert!(tools.show_light(1));
        assert_eq!(tools.pick_light(0.5, 0.5, &lamps), Some(2));
        tools.visible_nodes = vec![true, false];
        assert_eq!(tools.pick_light(0.5, 0.5, &lamps), None);
        tools.visible_nodes.clear();
        tools.locked_nodes.clear();
        tools.hide_lights = true;
        assert_eq!(tools.pick_light(0.5, 0.5, &lamps), None);
    }
}
