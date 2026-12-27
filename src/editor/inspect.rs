//! Sahne ağacı ve özellikler. Sahneye doğrudan yazmadan düzenleme isteği üretir.
use super::edit::{Change, LightChange, LightSpec, Pose, SurfaceChange};
mod material;
mod names;
use super::edit::{MAX_NAME, NameKey, Session};
mod outliner;
mod shadows;
use super::theme::{BG, BLUE, FIELD, HOVER, LINE, Lang, MUTED, TEXT, bold};
use egui::{
    Align2, Color32 as Color, FontId, Painter, Pos2, Rect, Response, ScrollArea, Sense, Shape,
    Stroke, StrokeKind, TextEdit, Ui, UiBuilder, pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};
use luma_engine::{
    Engine,
    editor_scene::{Instance, Kind, LightInstance, SHADOW_FACE_LIMIT, Snapshot, Sound},
    game::LightKind,
};

pub(super) enum DetailsEdit {
    Rename(NameKey, String),
    Reveal,
    Object(Change),
    Surface(SurfaceChange),
    Light(LightChange),
}

const ROW: f32 = 24.;
const ACTIVE: Color = Color::from_rgb(34, 86, 156);
const AXES: [Color; 3] = [
    Color::from_rgb(248, 114, 116),
    Color::from_rgb(128, 208, 131),
    Color::from_rgb(112, 173, 255),
];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
enum Target {
    #[default]
    World,
    Camera,
    Sun,
    Light(u32),
    Object(u64),
    Sound(u32),
}

#[derive(Default)]
pub(super) struct Inspector {
    scene: Snapshot,
    pub precision: usize,
    epoch: u64,
    selected: Target,
    filter: String,
    scope: outliner::Filter,
    renaming: names::NameEdit,
    folded: bool,
    reveal: bool,
    closed: u8,
}

#[derive(Clone, Copy)]
enum Entry<'a> {
    World,
    Camera,
    Sun,
    Light(&'a LightInstance),
    Object(&'a Instance),
    Sound(&'a Sound),
}

fn stem(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |(name, _)| name)
}

fn lowercase(name: &str) -> String {
    // Türkçe "İ" küçük harfe çevrildiğinde iki karaktere ayrılmasın.
    name.replace(['İ', 'ı'], "i")
        .to_lowercase()
        .replace('ç', "c")
        .replace('ş', "s")
        .replace('ğ', "g")
        .replace('ü', "u")
        .replace('ö', "o")
        .replace('â', "a")
        .replace('é', "e")
}

impl<'a> Entry<'a> {
    fn target(self) -> Target {
        match self {
            Self::World => Target::World,
            Self::Camera => Target::Camera,
            Self::Sun => Target::Sun,
            Self::Light(l) => Target::Light(l.id),
            Self::Object(o) => Target::Object(o.key()),
            Self::Sound(s) => Target::Sound(s.id),
        }
    }

    fn name(self, lang: Lang) -> &'a str {
        match self {
            Self::World => lang.t("Dünya", "World"),
            Self::Camera => lang.t("Kamera", "Camera"),
            Self::Sun => lang.t("Güneş", "Sun"),
            Self::Light(l) => match l.spec.kind {
                LightKind::Point => lang.t("Nokta ışık", "Point light"),
                LightKind::Spot => lang.t("Spot ışık", "Spot light"),
            },
            Self::Sound(s) => stem(&s.path),
            Self::Object(o) => match o.kind {
                Kind::Ground => lang.t("Zemin", "Ground"),
                Kind::Sphere => lang.t("Küre", "Sphere"),
                Kind::Box => {
                    let (_, [x, y, z]) = o.rotation_and_scale();
                    if (x - y).abs() + (x - z).abs() < x * 0.0001 {
                        lang.t("Küp", "Cube")
                    } else {
                        lang.t("Kutu", "Box")
                    }
                }
                Kind::Character => lang.t("Karakter", "Character"),
                Kind::Model => o
                    .path
                    .as_deref()
                    .map(|path| {
                        super::cards::lookup(path)
                            .map(|c| c.label(lang))
                            .unwrap_or_else(|| stem(path))
                    })
                    .unwrap_or("glTF"),
            },
        }
    }

    fn label(self, lang: Lang) -> std::borrow::Cow<'a, str> {
        let name = self.name(lang);
        if self.path().is_some() && name.contains(['-', '_']) {
            name.replace(['-', '_'], " ").into()
        } else {
            name.into()
        }
    }

    fn path(self) -> Option<&'a str> {
        match self {
            Self::Object(o) => o.path.as_deref(),
            Self::Sound(s) => Some(&s.path),
            _ => None,
        }
    }

    fn tag(self, scene: &Snapshot, lang: Lang) -> String {
        match self {
            Self::World => String::new(),
            Self::Camera => format!("{:.0}°", scene.fov),
            Self::Sun => format!("{:.2}×", scene.intensity),
            Self::Light(l) => format!("#L{:02}", l.id),
            Self::Sound(s) => format!("{} {}", lang.t("Ses", "Sound"), s.id),
            Self::Object(o) if o.kind == Kind::Character => lang.t("Dahili", "Internal").into(),
            Self::Object(o) => format!("#{:02}", o.id),
        }
    }

    fn matches(self, filter: &str, scene: &Snapshot, lang: Lang) -> bool {
        filter.is_empty()
            || lowercase(self.name(lang)).contains(filter)
            || self.path().is_some_and(|s| lowercase(s).contains(filter))
            || lowercase(&self.tag(scene, lang)).contains(filter)
    }

    fn icon(self, p: &Painter, at: Pos2) {
        let cyan = Color::from_rgb(99, 211, 221);
        let gold = Color::from_rgb(252, 197, 89);
        let blue = Color::from_rgb(120, 183, 255);
        let lilac = Color::from_rgb(198, 161, 255);
        let mint = Color::from_rgb(106, 209, 163);
        let line = |pts: &[(f32, f32)], color| {
            p.line(
                pts.iter().map(|&(x, y)| at + vec2(x, y)).collect(),
                Stroke::new(1.3, color),
            );
        };
        match self {
            Self::World => {
                p.circle_stroke(at, 7., Stroke::new(1.3, blue));
                p.add(Shape::ellipse_stroke(
                    at,
                    vec2(3.1, 7.),
                    Stroke::new(1., blue),
                ));
                line(&[(-7., 0.), (7., 0.)], blue);
            }
            Self::Camera => {
                p.rect_stroke(
                    Rect::from_center_size(at - vec2(2., 0.), vec2(10., 9.)),
                    2,
                    Stroke::new(1.4, cyan),
                    StrokeKind::Middle,
                );
                line(&[(3., -1.6), (7., -4.), (7., 4.), (3., 1.6)], cyan);
            }
            Self::Sun => {
                p.circle_filled(at, 3.8, gold);
                for i in 0..8 {
                    let dir = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                    p.line_segment([at + dir * 5.7, at + dir * 7.4], Stroke::new(1.4, gold));
                }
            }
            Self::Light(l) => {
                let [r, g, b] = l.spec.color.map(egui::ecolor::gamma_u8_from_linear_f32);
                let tint = Color::from_rgb(r.max(110), g.max(110), b.max(110));
                if l.spec.kind == LightKind::Point {
                    p.circle_filled(at, 3.2, tint);
                    p.circle_stroke(at, 6.0, Stroke::new(1.2, tint));
                } else {
                    p.circle_filled(at - vec2(0., 4.), 2.2, tint);
                    line(&[(0., -4.), (-5.5, 5.), (5.5, 5.), (0., -4.)], tint);
                }
            }
            Self::Sound(_) => {
                line(
                    &[
                        (-6., -2.),
                        (-3., -2.),
                        (0., -5.),
                        (0., 5.),
                        (-3., 2.),
                        (-6., 2.),
                        (-6., -2.),
                    ],
                    lilac,
                );
                line(&[(3., -2.), (4., 0.), (3., 2.)], lilac);
                line(&[(5., -4.), (6.5, 0.), (5., 4.)], lilac);
            }
            Self::Object(o) => match o.kind {
                Kind::Ground => {
                    line(&[(0., -4.), (7., 0.), (0., 4.), (-7., 0.), (0., -4.)], mint);
                    line(&[(-7., 3.), (0., 7.), (7., 3.)], mint);
                }
                Kind::Sphere => {
                    p.circle_stroke(at, 6.5, Stroke::new(1.4, lilac));
                    p.add(Shape::ellipse_stroke(
                        at,
                        vec2(6.5, 2.6),
                        Stroke::new(1., lilac),
                    ));
                    p.add(Shape::ellipse_stroke(
                        at,
                        vec2(2.6, 6.5),
                        Stroke::new(1., lilac),
                    ));
                }
                Kind::Character => {
                    p.circle_filled(at - vec2(0., 5.), 2.2, mint);
                    line(&[(-5., -1.), (5., -1.)], mint);
                    line(&[(0., -1.), (0., 3.)], mint);
                    line(&[(-3., 7.), (0., 3.), (3., 7.)], mint);
                }
                Kind::Model | Kind::Box => {
                    let c = if o.kind == Kind::Model { mint } else { blue };
                    line(
                        &[
                            (0., -7.),
                            (6., -3.5),
                            (6., 3.5),
                            (0., 7.),
                            (-6., 3.5),
                            (-6., -3.5),
                            (0., -7.),
                        ],
                        c,
                    );
                    line(&[(-6., -3.5), (0., 0.), (6., -3.5)], c);
                    line(&[(0., 0.), (0., 7.)], c);
                }
            },
        }
    }
}

fn row(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width().max(1.), h), Sense::hover())
        .0
}

pub(super) fn caption(ui: &Ui, rect: Rect, label: &str, font: FontId, color: Color) {
    if rect.width() <= 1. {
        return;
    }
    let mut job = LayoutJob::simple_singleline(label.into(), font, color);
    job.wrap = TextWrapping::truncate_at_width(rect.width());
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        rect.left_center() - vec2(0., galley.size().y / 2.),
        galley,
        color,
    );
}

fn arrow(p: &Painter, at: Pos2, open: bool) {
    let points = if open {
        [vec2(-3.5, -1.5), vec2(0., 2.), vec2(3.5, -1.5)]
    } else {
        [vec2(-1.5, -3.5), vec2(2., 0.), vec2(-1.5, 3.5)]
    };
    p.line(points.map(|d| at + d).to_vec(), Stroke::new(1.5, TEXT));
}

fn click(ui: &Ui, rect: Rect, key: impl std::hash::Hash, name: &str) -> Response {
    let r = ui
        .interact(rect, ui.id().with(key), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if r.gained_focus() {
        r.scroll_to_me(None);
    }
    r
}

fn search(ui: &mut Ui, query: &mut String, lang: Lang, scope: &mut outliner::Filter) {
    let mut r = row(ui, 36.).shrink2(vec2(8., 5.));
    scope.toolbar(ui, lang, r);
    r.max.x -= 60.;
    let p = ui.painter();
    p.rect_filled(r, 4, FIELD);
    let at = r.left_center() + vec2(12., -1.);
    let pen = Stroke::new(1.3, MUTED);
    p.circle_stroke(at, 4.3, pen);
    p.line_segment([at + vec2(3., 3.), at + vec2(6., 6.)], pen);
    let input = Rect::from_min_max(r.min + vec2(25., 3.), r.max - vec2(24., 1.));
    if input.width() < 10. {
        return;
    }
    let mut child = ui.new_child(UiBuilder::new().max_rect(input));
    let edit = child.add(
        TextEdit::singleline(query)
            .id_salt("object-query")
            .font(FontId::proportional(13.))
            .text_color(TEXT)
            .frame(false)
            .hint_text(lang.t("Sahnede ara", "Search scene"))
            .desired_width(input.width()),
    );
    ui.painter().rect_stroke(
        r,
        4,
        Stroke::new(1., if edit.has_focus() { BLUE } else { LINE }),
        StrokeKind::Inside,
    );
    if !query.is_empty() {
        let clear = click(
            ui,
            Rect::from_center_size(r.right_center() - vec2(12., 0.), vec2(20., 22.)),
            "clear-search",
            lang.t("Aramayı temizle", "Clear search"),
        );
        let at = clear.rect.center();
        for k in [-1., 1.] {
            let d = vec2(3.2, 3.2 * k);
            ui.painter().line_segment(
                [at - d, at + d],
                Stroke::new(1.4, if clear.hovered() { TEXT } else { MUTED }),
            );
        }
        if clear.clicked() {
            query.clear();
            edit.request_focus();
        }
    }
}

impl Inspector {
    pub(super) fn sync(&mut self, engine: &Engine) {
        if self.scene.sync(engine) {
            // Kimlikleri tekrar kullanan yeni bir sahnede önceki kaydırma ve
            // sürmekte olan tıklamalar başka bir nesneye taşınmasın.
            self.epoch = self.epoch.wrapping_add(1);
            self.cancel_rename();
            self.filter.clear();
            self.scope.clear();
            self.folded = false;
            let list = &self.scene.objects;
            self.selected = list
                .iter()
                .find(|o| o.kind != Kind::Ground)
                .or_else(|| list.first())
                .map_or(Target::World, |o| Target::Object(o.key()));
        } else if !self.entries().any(|e| e.target() == self.selected) {
            self.selected = Target::World;
        }
    }

    pub(super) fn shared_view(
        &mut self,
        engine: &Engine,
    ) -> (serde_json::Value, serde_json::Value) {
        use serde_json::json;
        self.sync(engine);
        let selection = match self.selected {
            Target::Object(key) => self
                .scene
                .objects
                .iter()
                .find(|obj| obj.key() == key)
                .map(|obj| json!({"kind":"object","id":obj.id}))
                .unwrap_or_default(),
            Target::Camera => json!({"kind":"camera"}),
            Target::Sun => json!({"kind":"sun"}),
            Target::World => json!({"kind":"world"}),
            Target::Light(id) => json!({"kind":"light","id":id}),
            Target::Sound(id) => json!({"kind":"sound","id":id}),
        };
        (engine.editor_inventory(&self.scene), selection)
    }

    pub(super) fn selected_path(&self) -> Option<&str> {
        self.entries()
            .find(|e| e.target() == self.selected)
            .and_then(Entry::path)
    }
    pub(super) fn selected_key(&self) -> Option<u64> {
        match self.selected {
            Target::Object(key) => Some(key),
            _ => None,
        }
    }

    pub(super) fn selected_light(&self) -> Option<u32> {
        match self.selected {
            Target::Light(id) => Some(id),
            _ => None,
        }
    }

    pub(super) fn lights(&self) -> &[LightInstance] {
        &self.scene.lights
    }

    pub(super) fn select(&mut self, key: Option<u64>) {
        self.selected = key.map_or(Target::World, Target::Object);
        self.filter.clear();
        self.scope.clear();
        self.folded = false;
        self.reveal = true;
    }

    pub(super) fn select_light(&mut self, id: u32) {
        self.selected = Target::Light(id);
        self.filter.clear();
        self.scope.clear();
        self.folded = false;
        self.reveal = true;
    }

    pub(super) fn count(&self) -> usize {
        self.scene.objects.len()
    }

    fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        [Entry::World, Entry::Camera, Entry::Sun]
            .into_iter()
            .chain(self.scene.lights.iter().map(Entry::Light))
            .chain(self.scene.objects.iter().map(Entry::Object))
            .chain(self.scene.sounds.iter().map(Entry::Sound))
    }

    pub(super) fn begin_rename(&mut self) {
        self.renaming.begin(self.selected);
    }
    pub(super) fn cancel_rename(&mut self) {
        self.renaming = Default::default();
    }

    fn visible(&self, doc: &Session, filter: &str, open: bool) -> Vec<Entry<'_>> {
        self.entries()
            .filter(|e| {
                matches!(e, Entry::World)
                    || (open
                        && self.scope.accepts(*e)
                        && filter.split_whitespace().all(|word| {
                            e.matches(word, &self.scene, Lang::Tr)
                                || e.matches(word, &self.scene, Lang::En)
                                || e.custom_name(doc)
                                    .is_some_and(|name| lowercase(name).contains(word))
                        }))
            })
            .collect()
    }

    #[cfg(test)]
    pub(super) fn visible_light_ids(&self, doc: &Session) -> Vec<u32> {
        self.visible(doc, &lowercase(self.filter.trim()), true)
            .into_iter()
            .filter_map(|e| {
                if let Entry::Light(light) = e {
                    Some(light.id)
                } else {
                    None
                }
            })
            .collect()
    }

    pub(super) fn tree(&mut self, ui: &mut Ui, lang: Lang, doc: &Session) -> bool {
        ui.spacing_mut().item_spacing.y = 0.;
        ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
        // In a short dock, pinned filters could hide every result. Keep
        // them in the same scroll area as the rows until both fit.
        let compact = ui.available_height() < 36. + 3. * 26. + 3. * ROW;
        if !compact {
            search(ui, &mut self.filter, lang, &mut self.scope);
        }
        let reveal = std::mem::take(&mut self.reveal);
        let mut frame = false;
        let mut selection = self.selected;
        let mut toggle = false;
        ScrollArea::vertical()
            .id_salt(("tree", self.epoch, compact))
            .min_scrolled_height(0.)
            .auto_shrink([false, false])
            .show_viewport(ui, |ui, viewport| {
                let top = ui.cursor().top();
                if compact {
                    search(ui, &mut self.filter, lang, &mut self.scope);
                }
                let header = ui.cursor().top() - top;
                let filter = lowercase(self.filter.trim());
                let filtered = !filter.is_empty() || self.scope.limited();
                let open = !self.folded || filtered;
                let mut rows = self.visible(doc, &filter, open);
                if self.scope.by_name && rows.len() > 2 {
                    rows[1..].sort_by_cached_key(|entry| lowercase(&entry.display(doc, lang)));
                }
                let count = self.scene.objects.len()
                    + self.scene.sounds.len()
                    + self.scene.lights.len()
                    + 2;
                let total = rows.len() + usize::from(rows.len() == 1 && filtered);
                // egui measures the requested minimum from the cursor. The
                // toolbar is already behind it and must not add blank rows.
                ui.set_min_height(total as f32 * ROW);
                if reveal && let Some(index) = rows.iter().position(|e| e.target() == selection) {
                    let pos = ui.cursor().min + vec2(0., index as f32 * ROW);
                    let rect = Rect::from_min_size(pos, vec2(ui.available_width(), ROW));
                    ui.scroll_to_rect_animation(
                        rect,
                        Some(egui::Align::Center),
                        egui::style::ScrollAnimation::none(),
                    );
                }
                // Only allocate visible rows, including in very large scenes.
                let first = (((viewport.top() - header) / ROW).floor() as usize).min(total);
                let end = (((viewport.bottom() - header) / ROW).ceil() as usize + 1).min(total);
                ui.add_space(first as f32 * ROW);
                for i in first..end {
                    let r = row(ui, ROW);
                    let Some(&entry) = rows.get(i) else {
                        caption(
                            ui,
                            r.shrink2(vec2(10., 0.)),
                            lang.t("Eşleşme yok", "No results"),
                            FontId::proportional(12.),
                            MUTED,
                        );
                        break;
                    };
                    let root = matches!(entry, Entry::World);
                    let key = entry.target();
                    let current = self.selected == key;
                    let label = entry.display(doc, lang);
                    let name = label.as_ref();
                    let tag = if root && filtered {
                        format!("{} / {count}", rows.len() - 1)
                    } else if root {
                        count.to_string()
                    } else {
                        entry.tag(&self.scene, lang)
                    };
                    let indent = if root { 24. } else { 39. };
                    let mut hit = r;
                    if root {
                        hit.min.x += 22.;
                    }
                    let res = click(ui, hit, (self.epoch, key), name);
                    let p = ui.painter();
                    if current || res.hovered() || root {
                        let fill = if current {
                            ACTIVE
                        } else if res.hovered() {
                            HOVER
                        } else {
                            FIELD
                        };
                        p.rect_filled(r, 0, fill);
                    }
                    if res.has_focus() {
                        p.rect_stroke(r, 0, Stroke::new(1., BLUE), StrokeKind::Inside);
                    }
                    if current {
                        p.rect_filled(Rect::from_min_size(r.min, vec2(2., ROW)), 0, BLUE);
                    }
                    let left = r.left_center();
                    if root {
                        let area = Rect::from_min_size(r.min, vec2(22., ROW));
                        if !filtered {
                            toggle = click(ui, area, "expand", lang.t("Sahne ağacı", "Scene tree"))
                                .clicked()
                                || res.double_clicked();
                        }
                        arrow(p, area.center(), open);
                    } else {
                        let x = left.x + 17.;
                        let y = left.y;
                        let end = if i + 1 == rows.len() { y } else { r.bottom() };
                        p.line_segment([pos2(x, r.top()), pos2(x, end)], Stroke::new(1., LINE));
                        p.line_segment([pos2(x, y), pos2(x + 9., y)], Stroke::new(1., LINE));
                    }
                    entry.icon(p, left + vec2(indent + 6., 0.));
                    let edge = p.text(
                        r.right_center() - vec2(12., 0.),
                        Align2::RIGHT_CENTER,
                        tag,
                        FontId::monospace(10.8),
                        if current { TEXT } else { MUTED },
                    );
                    let mut text = r;
                    text.min.x += indent + 21.;
                    text.max.x = edge.left() - 6.;
                    if let Entry::Light(light) = entry {
                        text.max.x -= outliner::light_badge(p, edge.left_center(), light);
                    }
                    caption(
                        ui,
                        text,
                        name,
                        if root || current {
                            bold(12.5)
                        } else {
                            FontId::proportional(12.5)
                        },
                        TEXT,
                    );
                    if res.clicked() {
                        selection = key;
                    }
                    if res.double_clicked() && matches!(key, Target::Object(_) | Target::Light(_)) {
                        frame = true;
                    }
                    if let Entry::Light(light) = entry {
                        let status = outliner::Status::of(light);
                        let text = if status == outliner::Status::Casting {
                            format!(
                                "{} · {} {} · {} {}",
                                lang.t("Gölge", "Shadow"),
                                light.shadow_faces,
                                lang.t("yüz", "faces allocated"),
                                light.shadow_faces_updated,
                                lang.t("yenilendi", "updated")
                            )
                        } else {
                            status.help(lang).to_string()
                        };
                        let kind = entry.label(lang);
                        let tag = entry.tag(&self.scene, lang);
                        if entry.custom_name(doc).is_some() {
                            res.on_hover_text(format!("{name} · {kind} {tag}\n{text}"));
                        } else {
                            res.on_hover_text(format!("{kind} {tag}\n{text}"));
                        }
                    } else if let Some(path) = entry.path() {
                        res.on_hover_text(format!("{name}\n{path}"));
                    } else if entry.custom_name(doc).is_some() {
                        res.on_hover_text(format!("{} · {}", name, entry.label(lang)));
                    }
                }
            });
        if toggle {
            self.folded = !self.folded;
        }
        if selection != self.selected || toggle {
            self.selected = selection;
            ui.ctx().request_repaint();
        }
        frame
    }

    pub(super) fn details(
        &mut self,
        ui: &mut Ui,
        lang: Lang,
        editable: Option<(u64, Pose)>,
        editable_light: Option<(u32, LightSpec)>,
        doc: &Session,
    ) -> Option<DetailsEdit> {
        let mut renaming = std::mem::take(&mut self.renaming);
        let editable = editable.filter(|(key, _)| Some(*key) == self.selected_key());
        let editable_light = editable_light.filter(|(id, _)| Some(*id) == self.selected_light());
        let mut closed = self.closed;
        let sel = self
            .entries()
            .find(|e| e.target() == self.selected)
            .unwrap_or(Entry::World);
        let scene = &self.scene;
        ui.spacing_mut().item_spacing.y = 0.;
        ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
        let mut edit = renaming.title(
            ui,
            sel,
            doc,
            lang,
            editable.is_some() || editable_light.is_some(),
        );
        ScrollArea::vertical()
            .id_salt(("details", self.epoch, self.selected))
            .auto_shrink([false, false])
            .show(ui, |ui| match sel {
                Entry::World => {
                    if section(ui, lang.t("Sahne", "Scene"), 0, &mut closed) {
                        value(
                            ui,
                            lang.t("Nesneler", "Objects"),
                            &scene.objects.len().to_string(),
                        );
                        value(
                            ui,
                            lang.t("Modeller", "Models"),
                            &scene
                                .objects
                                .iter()
                                .filter(|o| o.path.is_some())
                                .count()
                                .to_string(),
                        );
                        value(
                            ui,
                            lang.t("Yerel ışıklar", "Local lights"),
                            &scene.lights.len().to_string(),
                        );
                        if scene.lights.iter().any(|l| l.spec.shadow) {
                            shadows::atlas_usage(ui, lang, scene);
                        }
                        value(
                            ui,
                            lang.t("Sesler", "Sounds"),
                            &scene.sounds.len().to_string(),
                        );
                    }
                }
                Entry::Light(l) => {
                    if let Some((id, spec)) = editable_light {
                        if let Some(change) =
                            light_controls(ui, lang, (self.epoch, id), spec, &mut closed)
                        {
                            edit = Some(DetailsEdit::Light(change));
                        }
                    } else {
                        if section(ui, lang.t("Dönüşüm", "Transform"), 4, &mut closed) {
                            axes(ui, lang.t("Konum", "Position"), l.spec.position);
                            if l.spec.kind == LightKind::Spot {
                                axes(
                                    ui,
                                    lang.t("Yön", "Direction"),
                                    l.spec.direction.map(f64::from),
                                );
                            }
                        }
                        if section(ui, lang.t("Işık", "Light"), 2, &mut closed) {
                            value(
                                ui,
                                lang.t("Şiddet", "Intensity"),
                                &format!("{:.2}", l.spec.intensity),
                            );
                            value(
                                ui,
                                lang.t("Menzil", "Range"),
                                &format!("{:.2} m", l.spec.range),
                            );
                            if l.spec.kind == LightKind::Spot {
                                value(
                                    ui,
                                    lang.t("Açı °", "Angle °"),
                                    &format!("{:.1}°", l.spec.angle.to_degrees()),
                                );
                                value(
                                    ui,
                                    lang.t("Yumuşaklık", "Penumbra"),
                                    &format!("{:.2}", l.spec.penumbra),
                                );
                            }
                        }
                    }
                    if closed & (1 << 2) == 0 {
                        shadows::details(ui, lang, l, scene, editable_light.is_some());
                    }
                }
                Entry::Camera => {
                    if section(ui, lang.t("Kamera", "Camera"), 1, &mut closed) {
                        axes(ui, lang.t("Konum", "Position"), scene.eye);
                        axes(ui, lang.t("Hedef", "Target"), scene.target);
                        value(
                            ui,
                            lang.t("Görüş açısı", "Field of view"),
                            &format!("{:.1}°", scene.fov),
                        );
                    }
                }
                Entry::Sun => {
                    if section(ui, lang.t("Işık", "Light"), 2, &mut closed) {
                        axes(ui, lang.t("Yön", "Direction"), scene.sun.map(f64::from));
                        value(
                            ui,
                            lang.t("Şiddet", "Intensity"),
                            &format!("{:.2}", scene.intensity),
                        );
                    }
                }
                Entry::Sound(s) => {
                    if section(ui, lang.t("Ses", "Audio"), 3, &mut closed) {
                        value(ui, lang.t("Dosya", "File"), &s.path);
                        if ui
                            .link(lang.t("İçerikte bul  ⌘B", "Show in Content  ⌘B"))
                            .clicked()
                        {
                            edit = Some(DetailsEdit::Reveal);
                        }
                        if let Some(id) = s.follow {
                            value(ui, lang.t("Takip", "Follow"), &format!("#{id:02}"));
                        }
                        if let Some(c) = &s.clip {
                            value(ui, lang.t("Klip", "Clip"), c);
                        }
                        value(
                            ui,
                            lang.t("Döngü", "Loop"),
                            if s.looping {
                                lang.t("Açık", "On")
                            } else {
                                lang.t("Kapalı", "Off")
                            },
                        );
                    }
                }
                Entry::Object(o) => {
                    if section(ui, lang.t("Dönüşüm", "Transform"), 4, &mut closed) {
                        if let Some((key, pose)) = editable {
                            if let Some(change) = transform(
                                ui,
                                lang,
                                (self.epoch, key),
                                pose,
                                o.fixed && o.kind == Kind::Sphere,
                                self.precision.max(1),
                            ) {
                                edit = Some(DetailsEdit::Object(change));
                            }
                        } else {
                            let (rotation, scale) = o.rotation_and_scale();
                            axes(ui, lang.t("Konum", "Position"), o.position);
                            axes(ui, lang.t("Dönüş °", "Rotation °"), rotation.map(f64::from));
                            axes(ui, lang.t("Ölçek", "Scale"), scale.map(f64::from));
                        }
                        ui.add_space(4.);
                    }
                    let material = if o.path.is_some() {
                        lang.t("Malzeme çarpanları", "Material factors")
                    } else {
                        lang.t("Malzeme", "Material")
                    };
                    if section(ui, material, 5, &mut closed) {
                        if let Some((key, _)) = editable {
                            if let Some(change) = material::controls(
                                ui,
                                lang,
                                (self.epoch, key),
                                o.surface(),
                                o.path.is_some(),
                            ) {
                                edit = Some(DetailsEdit::Surface(change));
                            }
                        } else {
                            let [r, g, b] = o.color.map(egui::ecolor::gamma_u8_from_linear_f32);
                            let rect = property(ui, lang.t("Renk", "Color"));
                            let swatch = Rect::from_min_size(rect.min, vec2(28., rect.height()));
                            ui.painter()
                                .rect_filled(swatch, 3, Color::from_rgb(r, g, b));
                            let mut code = rect;
                            code.min.x += 36.;
                            caption(
                                ui,
                                code,
                                &format!("#{r:02X}{g:02X}{b:02X}"),
                                FontId::monospace(11.),
                                TEXT,
                            );
                            value(
                                ui,
                                lang.t("Metalik", "Metallic"),
                                &format!("{:.2}", o.metallic),
                            );
                            value(
                                ui,
                                lang.t("Pürüzlülük", "Roughness"),
                                &format!("{:.2}", o.roughness),
                            );
                        }
                        ui.add_space(4.);
                    }
                    if section(ui, lang.t("Nesne", "Object"), 6, &mut closed) {
                        value(ui, lang.t("Kimlik", "ID"), &sel.tag(scene, lang));
                        if let Some(path) = &o.path {
                            value(ui, lang.t("Dosya", "File"), path);
                            if ui
                                .link(lang.t("İçerikte bul  ⌘B", "Show in Content  ⌘B"))
                                .clicked()
                            {
                                edit = Some(DetailsEdit::Reveal);
                            }
                            value(
                                ui,
                                lang.t("Kaynak", "Asset"),
                                if o.loaded {
                                    lang.t("Yüklendi", "Loaded")
                                } else {
                                    lang.t("Yüklenmedi", "Not loaded")
                                },
                            );
                            if o.loaded {
                                value(ui, "LOD", &o.lod.to_string());
                            }
                        }
                        if o.batches > 0 {
                            value(ui, lang.t("Çizim grubu", "Batches"), &o.batches.to_string());
                            value(
                                ui,
                                lang.t("Üçgen · tam", "Full triangles"),
                                &o.triangles.to_string(),
                            );
                        }
                        if o.fixed {
                            value(ui, lang.t("Fizik", "Physics"), lang.t("Sabit", "Fixed"));
                        }
                        if o.dynamic {
                            value(ui, lang.t("Fizik", "Physics"), lang.t("Dinamik", "Dynamic"));
                        }
                        if o.animated {
                            value(
                                ui,
                                lang.t("Animasyon", "Animation"),
                                lang.t("Bağlı", "Bound"),
                            );
                        }
                    }
                }
            });
        self.renaming = renaming;
        self.closed = closed;
        edit
    }
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn scalar_drag(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f64,
    suffix: &str,
) -> Option<bool> {
    let rect = property(ui, label);
    if rect.width() < 20. {
        return None;
    }
    ui.painter().rect_filled(rect, 3, FIELD);
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id_salt)
            .max_rect(rect.shrink2(vec2(5., 0.))),
    );
    child.set_clip_rect(ui.clip_rect().intersect(rect));
    let style = child.style_mut();
    style.spacing.interact_size = rect.size();
    style.spacing.button_padding = vec2(2., 2.);
    style.visuals.widgets.inactive.weak_bg_fill = FIELD;
    style.explanation_tooltips = false;
    let before = *value;
    let mut current = f64::from(*value);
    let r = child.add(
        egui::DragValue::new(&mut current)
            .range(f64::from(*range.start())..=f64::from(*range.end()))
            .clamp_existing_to_range(false)
            .speed(speed)
            .update_while_editing(false)
            .custom_parser(|s| {
                s.trim()
                    .trim_end_matches(['°', 'm', '%'])
                    .trim()
                    .replace(',', ".")
                    .replace('−', "-")
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
            })
            .suffix(suffix),
    );
    if r.hovered() || r.has_focus() || r.dragged() {
        ui.painter()
            .rect_stroke(rect, 3, Stroke::new(1., BLUE), StrokeKind::Inside);
    }
    let next = current as f32;
    if next != before && range.contains(&next) {
        *value = next;
        return Some(!r.dragged());
    }
    r.drag_stopped().then_some(true)
}

fn light_controls(
    ui: &mut Ui,
    lang: Lang,
    identity: (u64, u32),
    mut spec: LightSpec,
    closed: &mut u8,
) -> Option<LightChange> {
    let mut finished: Option<bool> = None;
    let mut merge = |state: Option<bool>| {
        if let Some(done) = state {
            finished = Some(finished.unwrap_or(false) || done);
        }
    };
    if section(ui, lang.t("Dönüşüm", "Transform"), 4, closed) {
        let pos_field = property(ui, lang.t("Konum", "Position"));
        for (axis, &color) in AXES.iter().enumerate() {
            let Some(rect) = axis_field(ui, pos_field, axis) else {
                continue;
            };
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(("light-pos", identity, axis))
                    .max_rect(rect),
            );
            child.set_clip_rect(ui.clip_rect().intersect(rect));
            let style = child.style_mut();
            style.spacing.interact_size = rect.size();
            style.spacing.button_padding = vec2(1., 2.);
            style.visuals.widgets.inactive.weak_bg_fill = FIELD;
            style.explanation_tooltips = false;
            let before = spec.position[axis];
            let mut v = before;
            let r = child.add(
                egui::DragValue::new(&mut v)
                    .update_while_editing(false)
                    .speed(0.02),
            );
            if r.hovered() || r.has_focus() || r.dragged() {
                ui.painter()
                    .rect_stroke(rect, 3, Stroke::new(1., color), StrokeKind::Inside);
            }
            if v.is_finite() && v.abs() <= 1e10 && v != before {
                spec.position[axis] = v;
                merge(Some(!r.dragged()));
            } else if r.drag_stopped() {
                merge(Some(true));
            }
        }
        if spec.kind == LightKind::Spot {
            let dir_field = property(ui, lang.t("Yön", "Direction"));
            for (axis, &color) in AXES.iter().enumerate() {
                let Some(rect) = axis_field(ui, dir_field, axis) else {
                    continue;
                };
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .id_salt(("light-dir", identity, axis))
                        .max_rect(rect),
                );
                child.set_clip_rect(ui.clip_rect().intersect(rect));
                let style = child.style_mut();
                style.spacing.interact_size = rect.size();
                style.spacing.button_padding = vec2(1., 2.);
                style.visuals.widgets.inactive.weak_bg_fill = FIELD;
                style.explanation_tooltips = false;
                let before = spec.direction[axis];
                let mut v = before;
                let r = child.add(
                    egui::DragValue::new(&mut v)
                        .update_while_editing(false)
                        .speed(0.02)
                        .range(-1.0..=1.0),
                );
                if r.hovered() || r.has_focus() || r.dragged() {
                    ui.painter()
                        .rect_stroke(rect, 3, Stroke::new(1., color), StrokeKind::Inside);
                }
                if v.is_finite() && v != before {
                    let mut next = spec.direction;
                    next[axis] = v;
                    if let Some(norm) = glam::Vec3::from_array(next).try_normalize() {
                        spec.direction = norm.to_array();
                        merge(Some(!r.dragged()));
                    }
                } else if r.drag_stopped() {
                    merge(Some(true));
                }
            }
        }
        ui.add_space(4.);
    }
    if section(ui, lang.t("Işık", "Light"), 2, closed) {
        if shadows::toggle(ui, lang, identity, &mut spec) {
            merge(Some(true));
        }
        merge(material::color_fields(
            ui,
            lang,
            ("light", identity),
            &mut spec.color,
            false,
        ));
        merge(scalar_drag(
            ui,
            ("light-intensity", identity),
            lang.t("Şiddet", "Intensity"),
            &mut spec.intensity,
            0.0..=10_000.0,
            0.15,
            "",
        ));
        merge(scalar_drag(
            ui,
            ("light-range", identity),
            lang.t("Menzil", "Range"),
            &mut spec.range,
            0.01..=10_000.0,
            0.1,
            " m",
        ));
        if spec.kind == LightKind::Spot {
            let mut deg = spec.angle.to_degrees();
            if let Some(done) = scalar_drag(
                ui,
                ("light-angle", identity),
                lang.t("Açı °", "Angle °"),
                &mut deg,
                0.01_f32.to_degrees()..=(std::f32::consts::FRAC_PI_2 - 0.01).to_degrees(),
                0.35,
                "°",
            ) {
                spec.angle = deg
                    .to_radians()
                    .clamp(0.01, std::f32::consts::FRAC_PI_2 - 0.01);
                merge(Some(done));
            }
            merge(scalar_drag(
                ui,
                ("light-penumbra", identity),
                lang.t("Yumuşaklık", "Penumbra"),
                &mut spec.penumbra,
                0.0..=1.0,
                0.01,
                "",
            ));
        }
        ui.add_space(4.);
    }
    finished
        .filter(|_| spec.valid())
        .map(|finished| LightChange { spec, finished })
}

fn section(ui: &mut Ui, label: &str, index: u8, closed: &mut u8) -> bool {
    let r = row(ui, 26.);
    let res = click(ui, r, ("section", index), label);
    if res.clicked() {
        *closed ^= 1 << index;
    }
    let open = *closed & (1 << index) == 0;
    let p = ui.painter();
    p.rect_filled(r, 0, if res.hovered() { HOVER } else { BG });
    p.line_segment([r.left_top(), r.right_top()], Stroke::new(1., LINE));
    if res.has_focus() {
        p.rect_stroke(r, 0, Stroke::new(1., BLUE), StrokeKind::Inside);
    }
    arrow(p, r.left_center() + vec2(13., 0.), open);
    let mut title = r;
    title.min.x += 26.;
    caption(ui, title, label, bold(12.), TEXT);
    if open {
        ui.add_space(3.);
    }
    open
}

fn property(ui: &mut Ui, label: &str) -> Rect {
    let r = row(ui, 26.).shrink2(vec2(10., 2.));
    let x = r.left() + (r.width() * 0.32).clamp(60., 106.);
    caption(
        ui,
        Rect::from_min_max(r.min, pos2(x - 4., r.bottom())),
        label,
        FontId::proportional(12.),
        MUTED,
    );
    Rect::from_min_max(pos2(x, r.top()), r.max)
}

fn value(ui: &mut Ui, label: &str, text: &str) {
    let field = property(ui, label);
    if field.width() < 10. {
        return;
    }
    ui.painter().rect_filled(field, 3, FIELD);
    caption(
        ui,
        field.shrink2(vec2(7., 0.)),
        text,
        FontId::proportional(12.),
        TEXT,
    );
    ui.interact(field, ui.id().with(("detail", label)), Sense::hover())
        .on_hover_text(text);
}

fn axis_field(ui: &Ui, field: Rect, axis: usize) -> Option<Rect> {
    let width = (field.width() - 6.) / 3.;
    if width < 19. {
        return None;
    }
    let cell = Rect::from_min_size(
        field.min + vec2(axis as f32 * (width + 3.), 0.),
        vec2(width, field.height()),
    );
    ui.painter().rect_filled(cell, 3, FIELD);
    ui.painter().text(
        cell.left_center() + vec2(5., 0.),
        Align2::LEFT_CENTER,
        ["X", "Y", "Z"][axis],
        bold(10.5),
        AXES[axis],
    );
    Some(Rect::from_min_max(
        cell.min + vec2(16., 0.),
        cell.max - vec2(2., 0.),
    ))
}

fn axes(ui: &mut Ui, label: &str, components: [f64; 3]) {
    let field = property(ui, label);
    for (i, v) in components.into_iter().enumerate() {
        let Some(r) = axis_field(ui, field, i) else {
            return;
        };
        let normalized = if v.abs() < 0.005 { 0. } else { v };
        caption(
            ui,
            r,
            &format!("{normalized:.2}"),
            FontId::proportional(11.5),
            TEXT,
        );
        ui.interact(r, ui.id().with((label, i)), Sense::hover())
            .on_hover_text(format!("{}   {v:.6}", ["X", "Y", "Z"][i]));
    }
}

fn transform(
    ui: &mut Ui,
    lang: Lang,
    identity: (u64, u64),
    mut pose: Pose,
    uniform: bool,
    precision: usize,
) -> Option<Change> {
    let fields = [
        (lang.t("Konum", "Position"), pose.position, 0.01),
        (
            lang.t("Dönüş °", "Rotation °"),
            pose.rotation.map(f64::from),
            0.5,
        ),
        (lang.t("Ölçek", "Scale"), pose.scale.map(f64::from), 0.01),
    ];
    let mut finished = None;
    for (part, (label, values, speed)) in fields.into_iter().enumerate() {
        let field = property(ui, label);
        for (axis, mut number) in values.into_iter().enumerate() {
            let Some(rect) = axis_field(ui, field, axis) else {
                continue;
            };
            // Aynı konumda çizilen başka nesnenin veya önceki sahnenin yarım
            // kalmış düzenlemesi bu nesnenin sayı alanını devralmasın.
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt((identity, part, axis))
                    .max_rect(rect),
            );
            child.set_clip_rect(ui.clip_rect().intersect(rect));
            let style = child.style_mut();
            style.spacing.interact_size = rect.size();
            style.spacing.button_padding = vec2(1., 2.);
            style.drag_value_text_style = egui::TextStyle::Body;
            style
                .text_styles
                .insert(egui::TextStyle::Body, FontId::proportional(11.5));
            style.visuals.widgets.inactive.weak_bg_fill = FIELD;
            style.explanation_tooltips = false;
            let id = child.next_auto_id();
            let editing = child.memory(|m| m.has_focus(id));
            let response = child.add(
                egui::DragValue::new(&mut number)
                    .speed(speed)
                    .update_while_editing(false)
                    .custom_parser(|text| {
                        text.trim()
                            .replace(',', ".")
                            .replace('−', "-")
                            .parse::<f64>()
                            .ok()
                            .filter(|v| v.is_finite())
                    })
                    .custom_formatter(move |v, _| {
                        if editing {
                            v.to_string()
                        } else {
                            let v = if v.abs() < 0.5 * 10_f64.powi(-(precision as i32)) {
                                0.
                            } else {
                                v
                            };
                            format!("{v:.precision$}")
                        }
                    }),
            );
            if response.hovered() || response.has_focus() || response.dragged() {
                ui.painter()
                    .rect_stroke(rect, 3, Stroke::new(1., AXES[axis]), StrokeKind::Inside);
            }
            if response.drag_stopped() {
                finished = Some(true);
            }
            if number != values[axis] {
                let mut next = pose;
                match part {
                    0 => next.position[axis] = number,
                    1 => next.rotation[axis] = number as f32,
                    _ if uniform => next.scale = [number as f32; 3],
                    _ => next.scale[axis] = number as f32,
                }
                if next.valid() {
                    pose = next;
                    finished = Some(!response.dragged());
                }
            }
            response.on_hover_text(format!(
                "{label} {}    {:.6}\n{}",
                ["X", "Y", "Z"][axis],
                values[axis],
                lang.t(
                    "Tıkla veya sürükle · Shift ile hassas ayar",
                    "Click or drag · Shift for precision"
                )
            ));
        }
    }
    finished.map(|finished| Change { pose, finished })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    #[test]
    fn very_short_outliner_scrolls_past_filters_and_selects_a_light() {
        use egui::{MouseWheelUnit, Pos2};
        for height in [50., 84., 139.] {
            let ctx = egui::Context::default();
            super::super::theme::setup(&ctx);
            let mut inspector = Inspector::default();
            let doc = Session::default();
            for id in 1..=24 {
                let mut spec = LightSpec::default_spot([0., 1., 2.]);
                spec.shadow = id % 2 == 0;
                inspector.scene.lights.push(LightInstance {
                    id,
                    spec,
                    active: true,
                    shadow_faces: if spec.shadow { 1 } else { 0 },
                    shadow_faces_updated: 0,
                });
            }
            let frame = |inspector: &mut Inspector, h, events| {
                let _ = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(224., h))),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE)
                            .show(ctx, |ui| {
                                inspector.tree(ui, Lang::Tr, &doc);
                            });
                    },
                );
            };
            let click = |inspector: &mut Inspector, h, x, y| {
                frame(inspector, h, vec![]);
                let pos = pos2(x, y);
                for pressed in [true, false] {
                    frame(
                        inspector,
                        h,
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
            click(&mut inspector, 139., 174., 18.);
            click(&mut inspector, 139., 154., 49.);
            click(&mut inspector, 139., 71., 74.);
            assert_eq!(
                inspector.visible_light_ids(&doc),
                (1..=12).map(|i| 2 * i).collect::<Vec<_>>()
            );
            frame(
                &mut inspector,
                height,
                vec![
                    Event::PointerMoved(pos2(100., height - 8.)),
                    Event::MouseWheel {
                        unit: MouseWheelUnit::Point,
                        delta: vec2(0., -500.),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..25 {
                frame(&mut inspector, height, vec![]);
            }
            click(&mut inspector, height, 96., height - 9.);
            assert_eq!(inspector.selected_light(), Some(24), "height {height}");
            // Scroll back to the toolbar. Removing the type filter restores
            // the rows without dropping the selection.
            frame(
                &mut inspector,
                height,
                vec![Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: vec2(0., 600.),
                    modifiers: Modifiers::NONE,
                }],
            );
            for _ in 0..25 {
                frame(&mut inspector, height, vec![]);
            }
            click(&mut inspector, height, 174., 18.);
            assert_eq!(inspector.visible_light_ids(&doc).len(), 24);
            assert_eq!(inspector.selected_light(), Some(24));
        }
    }

    #[test]
    fn localized_filter_uses_actual_asset_paths() {
        let scene = Snapshot::default();
        let sound = Sound {
            id: 2,
            path: "assets/audio/wings.wav".into(),
            follow: None,
            clip: None,
            looping: true,
        };
        assert_eq!(Entry::Sound(&sound).name(Lang::Tr), "wings");
        assert!(Entry::Sound(&sound).matches("audio/wing", &scene, Lang::En));
        assert!(Entry::Sun.matches(&lowercase("GÜNEŞ"), &scene, Lang::Tr));
        assert!(Entry::Camera.matches("cam", &scene, Lang::En));
        assert!(!Entry::Camera.matches("cam", &scene, Lang::Tr));
        assert_eq!(lowercase("İskele"), "iskele");
    }

    #[test]
    fn numeric_edits_commit_once_and_stay_with_their_object() {
        let context = egui::Context::default();
        super::super::theme::setup(&context);
        let mut pose = Pose {
            position: [0.; 3],
            rotation: [0.; 3],
            scale: [1.; 3],
        };
        let mut frame = |key: u64, events| {
            let input = RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320., 180.))),
                ..Default::default()
            };
            let mut output = None;
            let _ = context.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.;
                        output = transform(ui, Lang::Tr, (1, key), pose, true, 2);
                    });
            });
            if let Some(change) = output {
                pose = change.pose;
            }
            output
        };
        let press = |pos, pressed| {
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        let enter = || Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let x = pos2(141., 13.);
        frame(1, vec![]);
        for (y, text, valid) in [
            (13., "3,125", true),
            (65., "-1", false),
            (65., "2.5", true),
            (65., "NaN", false),
        ] {
            let pos = pos2(141., y);
            frame(1, press(pos, true));
            frame(1, press(pos, false));
            frame(1, vec![]);
            assert!(frame(1, vec![Event::Text(text.into())]).is_none());
            let change = frame(1, vec![enter()]);
            assert_eq!(change.is_some(), valid, "{text}");
            if let Some(c) = change {
                assert!(c.finished);
                assert_eq!(c.pose.position[0], 3.125);
                if y > 40. {
                    assert_eq!(c.pose.scale, [2.5; 3]);
                }
            }
            assert!(frame(1, vec![]).is_none());
        }
        frame(1, press(x, true));
        let end = x + vec2(30., 0.);
        let change = frame(1, vec![Event::PointerMoved(end)]).unwrap();
        assert!(!change.finished && change.pose.position[0] > 3.125);
        assert!(frame(1, press(end, false)).unwrap().finished);
        assert!(frame(1, vec![]).is_none());
        frame(1, press(x, true));
        frame(1, press(x, false));
        frame(1, vec![]);
        frame(1, vec![Event::Text("9".into())]);
        assert!(frame(2, vec![enter()]).is_none());
    }

    #[test]
    fn tree_selects_camera_and_keeps_it_when_section_closes() {
        let context = egui::Context::default();
        super::super::theme::setup(&context);
        let mut inspector = Inspector::default();
        let frame = |inspector: &mut Inspector, events| {
            let input = RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(480., 200.))),
                ..Default::default()
            };
            let _ = context.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        let mut tree = ui.new_child(
                            UiBuilder::new()
                                .max_rect(Rect::from_min_max(Pos2::ZERO, pos2(240., 200.))),
                        );
                        inspector.tree(&mut tree, Lang::Tr, &Session::default());
                        let mut details = ui.new_child(
                            UiBuilder::new()
                                .max_rect(Rect::from_min_max(pos2(240., 0.), pos2(480., 200.))),
                        );
                        inspector.details(&mut details, Lang::En, None, None, &Session::default());
                    });
            });
        };
        frame(&mut inspector, vec![]);
        let click = |inspector: &mut Inspector, pos| {
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(inspector, vec![Event::PointerMoved(pos), button(true)]);
            frame(inspector, vec![button(false)]);
        };
        click(&mut inspector, pos2(80., 72.));
        assert!(inspector.selected == Target::Camera);
        click(&mut inspector, pos2(280., 49.));
        assert!(inspector.selected == Target::Camera);
        assert_eq!(inspector.closed, 2);
    }
}
