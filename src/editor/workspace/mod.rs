//! UI06. Personal controls, navigation and composition guides stay in the editor.
mod prefs;
mod settings;
#[cfg(test)]
mod tests;
mod view;
use super::{
    Action, Editor, Layout, OptionKey,
    edit::{Change, LightChange},
    gizmo::Tool,
    panel::{Panel, State},
    theme::*,
};
use egui::{Key, Modifiers, Pos2, Rect};
use glam::DVec3;
use luma_engine::{Engine, editor_scene::Viewpoint};
pub(super) use prefs::{Preferences, Snap, read_settings, save_settings};
pub(super) use view::{light_volume, plate};
use winit::keyboard::{KeyCode, PhysicalKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Page {
    #[default]
    Camera,
    Snap,
    Guides,
    Quality,
    Layout,
    Keys,
}
impl Page {
    const ALL: [Self; 6] = [
        Self::Camera,
        Self::Snap,
        Self::Guides,
        Self::Quality,
        Self::Layout,
        Self::Keys,
    ];
    fn title(self, l: Lang) -> &'static str {
        match self {
            Self::Camera => l.t("Kamera", "Camera"),
            Self::Snap => l.t("Hizalama", "Snapping"),
            Self::Guides => l.t("Görünüm", "Viewport"),
            Self::Quality => l.t("Çizim", "Rendering"),
            Self::Layout => l.t("Yerleşim", "Layout"),
            Self::Keys => l.t("Kısayollar", "Shortcuts"),
        }
    }
}
#[derive(Default)]
pub(super) struct Workspace {
    pub prefs: Preferences,
    pub page: Page,
    pub open: bool,
    pub find: String,
    focus: bool,
    camera: Option<Viewpoint>,
    next: Option<(Viewpoint, bool)>,
    pub frame: bool,
    pub join: Option<u64>,
    pub zones: Vec<Rect>,
    pub notice: Option<(String, std::time::Instant)>,
}
pub(super) fn scene_name(scene: usize) -> &'static str {
    crate::native::SCENES
        .get(scene)
        .copied()
        .unwrap_or("lantern")
}

impl Workspace {
    pub fn show(&mut self, page: Page) {
        self.find.clear();
        self.focus = false;
        self.page = page;
        self.open = true;
    }
    pub fn search(&mut self) {
        self.show(self.page);
        self.focus = true;
    }
    pub fn hit(&self, p: Pos2) -> bool {
        self.zones.iter().any(|r| r.contains(p))
    }
    pub(super) fn tell(&mut self, line: &str) {
        self.notice = Some((line.into(), std::time::Instant::now()))
    }
    fn bookmark(&mut self, scene: usize, i: usize, save: bool, l: Lang) {
        let scene = scene_name(scene);
        if save && let Some(view) = self.camera.filter(|v| v.valid()) {
            self.prefs.bookmarks.entry(scene.to_owned()).or_default()[i] = Some(view);
            self.tell(&format!(
                "{} {}",
                l.t("Bakış kaydedildi", "View saved"),
                i + 1
            ));
        } else if let Some(view) = self.prefs.bookmarks.get(scene).and_then(|slots| slots[i]) {
            self.next = Some((view, true));
            self.tell(&format!("{} {}", l.t("Bakış", "View"), i + 1));
        } else {
            self.tell(l.t("Bu bakış boş", "This view is empty"))
        }
    }
    fn orient(&mut self, axis: DVec3) {
        if let Some(mut view) = self.camera {
            let target = DVec3::from_array(view.target);
            let radius = target.distance(view.eye.into());
            view.eye = (target + axis * radius).to_array();
            self.next = Some((view, true));
        }
    }
    fn frame_sphere(
        view: Viewpoint,
        center: DVec3,
        radius: f64,
        aspect: f64,
        padding: f64,
    ) -> Viewpoint {
        let d = DVec3::from_array(view.eye) - DVec3::from_array(view.target);
        let half = 0.5 * f64::from(view.fov.to_radians());
        let angle = (half.tan() * aspect.min(1.)).atan();
        let distance = (radius * padding / angle.sin()).clamp(0.15, 400.);
        Viewpoint {
            target: center.to_array(),
            eye: (center + d.normalize_or(DVec3::Z) * distance).to_array(),
            ..view
        }
    }
    fn nudge(view: Viewpoint, delta: egui::Vec2, height: f32, speed: f32) -> Viewpoint {
        let eye = DVec3::from_array(view.eye);
        let target = DVec3::from_array(view.target);
        let forward = (target - eye).normalize_or(DVec3::NEG_Z);
        let right = forward
            .cross(if forward.y.abs() > 0.999 {
                DVec3::Z
            } else {
                DVec3::Y
            })
            .normalize();
        let up = right.cross(forward);
        let m = 2.
            * eye.distance(target)
            * (f64::from(view.fov.to_radians()) * 0.5).tan()
            * f64::from(speed / height.max(1.));
        let offset = (up * f64::from(delta.y) - right * f64::from(delta.x)) * m;
        Viewpoint {
            eye: (eye + offset).to_array(),
            target: (target + offset).to_array(),
            ..view
        }
    }
}
impl Panel {
    pub(in crate::editor) fn sync_preferences(&mut self, engine: &Engine) {
        self.space.camera = Some(engine.editor_viewpoint());
        if !self.tools.editing || self.inspector.selected_key() != self.space.join {
            self.space.join = None;
        }
        let prefs = &self.space.prefs;
        self.tools.gizmo.snap = prefs.snap;
        self.tools.hide_bounds = !prefs.bounds;
        self.tools.hide_lights = !prefs.light_markers;
        self.tools.light_radius = prefs.light_radius;
        self.inspector.precision = prefs.precision;
    }
    pub(in crate::editor) fn apply_view(&mut self, engine: &mut Engine) -> bool {
        let space = &mut self.space;
        if std::mem::take(&mut space.frame) && self.tools.editing {
            let (_, origin) = engine.editor_camera();
            let sphere = if let Some(level) = self.level.as_deref().filter(|d| d.frame_branch()) {
                level.frame_selection(engine)
            } else if let Some(key) = self.inspector.selected_key() {
                engine.editor_bounds(key).map(|points| {
                    let points = points.map(|p| DVec3::from(p.map(f64::from)));
                    let center = (points[0] + points[7]) * 0.5;
                    let radius = points
                        .iter()
                        .map(|p| p.distance(center))
                        .fold(0.05, f64::max);
                    (center + DVec3::from(origin), radius)
                })
            } else {
                self.inspector.selected_light().and_then(|id| {
                    self.inspector
                        .lights()
                        .iter()
                        .find(|light| light.id == id)
                        .map(|l| (DVec3::from(l.spec.position), 0.55))
                })
            };
            if let Some((center, radius)) = sphere {
                let [w, h] = self.last.map(|s| s.size).unwrap_or([1, 1]);
                let aspect = w.max(1) as f64 / h.max(1) as f64;
                let view = Workspace::frame_sphere(
                    engine.editor_viewpoint(),
                    center,
                    radius,
                    aspect,
                    space.prefs.framing,
                );
                space.next = Some((view, true));
            } else {
                space.tell(
                    self.layout
                        .lang
                        .t("Bir nesne veya ışık seç", "Select an object or light"),
                );
            }
        }
        if let Some((view, cut)) = space.next.take()
            && self.tools.editing
        {
            if engine.editor_set_viewpoint(view, cut).is_err() {
                space.tell(
                    self.layout
                        .lang
                        .t("Kamera değerlerini kontrol et", "Check camera values"),
                );
            }
            return true;
        }
        false
    }
    pub(in crate::editor) fn snap_to_object(&mut self, engine: &Engine, target: Option<u64>) {
        let l = self.layout.lang;
        self.space.join = None;
        if let Some((key, mut pose)) = self.tools.selected
            && let Some(other) = target
            && self.tools.doc.target(other).is_some()
            && let Some(d) = engine.editor_corner_offset(key, other)
        {
            let delta = DVec3::from(d);
            pose.position = (DVec3::from(pose.position) + delta).to_array();
            self.tools.delta = Some((
                key,
                Change {
                    pose,
                    finished: true,
                },
            ));
            self.space.tell(&format!(
                "{} · {:.4} m",
                l.t("Köşeler hizalandı", "Corners aligned"),
                delta.length()
            ));
        } else {
            self.space.tell(l.t(
                "Başka bir düzenlenebilir nesne seç",
                "Choose a different editable object",
            ));
        }
    }

    fn align(&mut self, step: Option<(usize, f64)>) {
        let size = self.space.prefs.snap.meters;
        let change = |p: &mut [f64; 3]| {
            if let Some((axis, sign)) = step {
                p[axis] += sign * size;
            } else {
                for v in p {
                    *v = (*v / size).round() * size;
                }
            }
        };
        if let Some((key, mut pose)) = self.tools.selected {
            change(&mut pose.position);
            self.tools.delta = Some((
                key,
                Change {
                    pose,
                    finished: true,
                },
            ));
        } else if let Some((id, mut spec)) = self.tools.selected_light {
            change(&mut spec.position);
            self.tools.light_delta = Some((
                id,
                LightChange {
                    spec,
                    finished: true,
                },
            ));
        } else {
            self.space.tell(self.layout.lang.t(
                "Düzenlenebilir bir nesne veya ışık seç",
                "Select an editable object or light",
            ));
        }
    }

    pub(in crate::editor) fn shortcuts(&mut self, ctx: &egui::Context, s: State) {
        if self.modal()
            || self
                .level
                .as_ref()
                .is_some_and(|level| level.area.dragging())
            || ctx.wants_keyboard_input()
            || egui::Popup::is_any_open(ctx)
            || self.tools.doc.pending()
            || self.drag.active()
        {
            return;
        }
        // Shift+1 may arrive as “!” or another character, depending on the
        // keyboard. Reserve the same four physical number keys as winit.
        let key = |mods, wanted| {
            ctx.input_mut(|i| {
                let is_digit = matches!(wanted, Key::Num1 | Key::Num2 | Key::Num3 | Key::Num4);
                let before = i.events.len();
                i.events.retain(|event| match event {
                    egui::Event::Key {
                        key,
                        physical_key,
                        modifiers,
                        pressed: true,
                        ..
                    } => {
                        !((*key == wanted || (is_digit && *physical_key == Some(wanted)))
                            && modifiers.matches_exact(mods))
                    }
                    _ => true,
                });
                i.events.len() != before
            })
        };
        if key(Modifiers::COMMAND, Key::B) {
            self.reveal_asset();
            return;
        }
        if key(Modifiers::COMMAND, Key::K) {
            self.space.search();
            return;
        }
        if key(Modifiers::COMMAND, Key::Comma) {
            self.space.show(self.space.page);
            return;
        }
        if !self.tools.editing {
            return;
        }
        let l = self.layout.lang;
        if key(Modifiers::NONE, Key::F2) {
            if let Some(doc) = self.level.as_mut().filter(|d| d.current.selected.is_some()) {
                if doc.current.multiple() {
                    self.space.tell(l.t(
                        "Adlandırmak için tek nesne seç",
                        "Select one object to rename",
                    ));
                    return;
                }
                doc.rename = true;
                self.tab(super::dock::Tab::Details);
                ctx.request_repaint();
            } else if self.tools.selected.is_some() || self.tools.selected_light.is_some() {
                self.tab(super::dock::Tab::Details);
                self.inspector.begin_rename();
                ctx.request_repaint();
            } else {
                self.space.tell(l.t(
                    "Düzenlenebilir bir nesne veya ışık seç",
                    "Select an editable object or light",
                ));
            }
            return;
        }
        let shift = Modifiers::SHIFT;
        let command = Modifiers::COMMAND;
        for (i, num) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4]
            .into_iter()
            .enumerate()
        {
            if key(command | shift, num) {
                self.space.bookmark(s.scene, i, true, l);
                return;
            }
            if key(command, num) {
                self.space.bookmark(s.scene, i, false, l);
                return;
            }
            if key(shift, num) {
                if let Some(level) = self.level.as_mut() {
                    level.area.cancel();
                }
                self.tools.tool = [Tool::Select, Tool::Move, Tool::Rotate, Tool::Scale][i];
                self.tools.gizmo.cancel();
                return;
            }
        }
        for (letter, tool) in [
            (Key::Q, Tool::Select),
            (Key::W, Tool::Move),
            (Key::E, Tool::Rotate),
            (Key::R, Tool::Scale),
        ] {
            if key(Modifiers::NONE, letter) {
                if let Some(level) = self.level.as_mut() {
                    level.area.cancel();
                }
                self.tools.tool = tool;
                self.tools.gizmo.cancel();
                return;
            }
        }
        if key(Modifiers::NONE, Key::F) || key(shift, Key::F) {
            self.space.frame = true
        }
        if key(shift, Key::G) {
            self.align(None)
        }
        if key(shift, Key::X) && self.tools.tool != Tool::Scale {
            self.tools.local = !self.tools.local
        }
        for (k, axis, sign) in [
            (Key::ArrowLeft, 0, -1.),
            (Key::ArrowRight, 0, 1.),
            (Key::ArrowUp, 2, -1.),
            (Key::ArrowDown, 2, 1.),
            (Key::PageUp, 1, 1.),
            (Key::PageDown, 1, -1.),
        ] {
            if key(Modifiers::ALT, k) {
                self.align(Some((axis, sign)))
            }
        }
    }
}

impl Editor {
    pub fn tune_camera(&self, camera: &mut [f32; 4]) {
        let p = &self.gui.panel.space.prefs;
        camera[0] *= p.orbit;
        camera[1] *= if p.invert_y { -p.orbit } else { p.orbit };
        camera[2] *= if p.invert_zoom { -p.zoom } else { p.zoom };
    }
    pub(super) fn workspace_key(&self, key: PhysicalKey) -> bool {
        use KeyCode::*;
        let PhysicalKey::Code(code) = key else {
            return false;
        };
        if self.command && matches!(code, KeyK | KeyB | Comma) {
            return true;
        }
        if !self.editing() {
            return false;
        }
        code == F2
            || (self.gui.panel.level.is_some()
                && self.mods.is_empty()
                && matches!(code, KeyB | KeyI))
            || (self.mods.is_empty() && matches!(code, KeyQ | KeyW | KeyE | KeyR | KeyF))
            || ((self.command || self.mods.shift_key())
                && matches!(code, Digit1 | Digit2 | Digit3 | Digit4))
            || (self.mods.shift_key() && matches!(code, KeyF | KeyG | KeyX))
            || (self.mods.alt_key()
                && matches!(
                    code,
                    ArrowLeft | ArrowRight | ArrowUp | ArrowDown | PageUp | PageDown
                ))
    }
}
