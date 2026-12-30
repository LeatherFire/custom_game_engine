//! Native sahne ve varlık tarayıcısı. Sahne numaraları ts/entry.ts ile aynı
//! sıradadır. Fener, TS sahnelerinin sonundaki ayrı model görüntüleyicisidir.
use super::cards;
use super::theme::{BG, BLUE, FIELD, HOVER, LINE, Lang, MUTED, PANEL, TEXT, WARM, bold};
use egui::{
    Align, Align2, Color32 as Color, Context, FontId, Painter, Rect, Response, Sense, Stroke,
    StrokeKind, TextureHandle, Ui, UiBuilder, pos2, vec2,
};
use luma_engine::{editor_scene::SpawnKind, game::LightKind};
use std::{fs, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum PlaceKind {
    Object(SpawnKind),
    Light(LightKind),
    Prefab(String),
}

/// Common click and drag target for project primitives, models and prefabs.
pub(super) fn project_tile(ui: &mut Ui, label: &str, size: egui::Vec2) -> Response {
    let (_, rect) = ui.allocate_space(size);
    let r = ui
        .interact(rect, ui.id().with(label), Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::Grab);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    let active = r.hovered() || r.has_focus();
    ui.painter().rect(
        rect,
        4,
        if active { HOVER } else { FIELD },
        Stroke::new(1., if active { BLUE } else { LINE }),
        StrokeKind::Inside,
    );
    r
}

macro_rules! scenes {
    ($(($tr:literal, $en:literal, $file:literal)),* $(,)?) => {
        pub(super) const SCENES: [(&str, &str, &[u8]); crate::native::SCENES.len()+1] = [
            $(($tr, $en, include_bytes!(concat!("previews/", $file, ".jpg")))),*
        ];
    };
}
scenes![
    ("Küp ve küre", "Cube and Sphere", "metal"),
    ("Otomobil", "Car", "car"),
    ("Avlu", "Courtyard", "architecture"),
    ("Orman", "Forest", "nature"),
    ("Işık odası · Kırmızı", "Light Room · Red", "studio"),
    ("Işık odası · Mavi", "Light Room · Blue", "studio-blue"),
    ("Krom", "Chrome", "chrome"),
    ("Teras · Gündüz", "Terrace · Day", "sky"),
    ("Teras · Gün batımı", "Terrace · Sunset", "sunset"),
    ("Işık galerisi", "Light Gallery", "hall"),
    ("Cam atölyesi", "Glass Studio", "atelier"),
    ("Atölye · Yakın plan", "Studio · Close-up", "atelier-detail"),
    ("Çam sırtı", "Pine Ridge", "ridge"),
    ("Orman Gölü", "Forest Lake", "lake"),
    ("Orman Nehri", "Forest River", "river"),
    ("Ege Koyu", "Aegean Bay", "sea"),
    ("Açık Okyanus", "Open Ocean", "ocean"),
    ("Dağ Vadisi", "Mountain Valley", "valley"),
    ("Fizik Atölyesi", "Physics Workshop", "physics"),
    ("Turna Göleti", "Crane Pond", "flight"),
    ("Giriş Deneyi", "Input Lab", "input"),
    ("Çam Geçidi", "Pine Pass", "walk"),
    ("Bahçe Salonu", "Garden Room", "loft"),
    ("Salon · Yakın plan", "Room · Close-up", "loft-detail"),
    ("Plak Odası", "Listening Room", "listening"),
    (
        "Pikap · Yakın plan",
        "Turntable · Close-up",
        "listening-detail"
    ),
    ("Gece Vardiyası 16", "Night Shift 16", "night"),
    ("16 · Konsol", "16 · Console", "night-desk"),
    ("16 · Pencere", "16 · Window", "night-window"),
    ("16 · Plan", "16 · Floor plan", "night-plan"),
    ("16 · Kamera turu", "16 · Camera tour", "night-tour"),
    ("Fener", "Lantern", "lantern"),
];

pub(super) fn name(i: usize, lang: Lang) -> &'static str {
    lang.t(SCENES[i].0, SCENES[i].1)
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Group {
    Scenes,
    Models,
    Sounds,
}
impl Group {
    fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Scenes => lang.t("Sahneler", "Scenes"),
            Self::Models => lang.t("Modeller", "Models"),
            Self::Sounds => lang.t("Sesler", "Audio"),
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Scenes => Color::from_rgb(239, 175, 84),
            Self::Models => Color::from_rgb(112, 172, 241),
            Self::Sounds => Color::from_rgb(103, 207, 170),
        }
    }
}

enum AssetKind {
    PrimitiveBox,
    PrimitiveSphere,
    PrimitivePointLight,
    PrimitiveSpotLight,
    File,
}

struct Asset {
    group: Group,
    kind: AssetKind,
    path: String,
    size: String,
    card: Option<&'static cards::Card>,
    label: Option<&'static cards::Label>,
}

impl Asset {
    fn title(&self, lang: Lang) -> &str {
        match self.kind {
            AssetKind::PrimitiveBox => lang.t("Küp", "Cube"),
            AssetKind::PrimitiveSphere => lang.t("Küre", "Sphere"),
            AssetKind::PrimitivePointLight => lang.t("Nokta Işık", "Point Light"),
            AssetKind::PrimitiveSpotLight => lang.t("Spot Işık", "Spot Light"),
            AssetKind::File => self
                .card
                .map(|c| c.label(lang))
                .or_else(|| self.label.map(|part| part.title(lang)))
                .unwrap_or_else(|| self.path.rsplit('/').next().unwrap_or(&self.path)),
        }
    }
    fn place_kind(&self) -> Option<PlaceKind> {
        match self.kind {
            AssetKind::PrimitiveBox => Some(PlaceKind::Object(SpawnKind::Box)),
            AssetKind::PrimitiveSphere => Some(PlaceKind::Object(SpawnKind::Sphere)),
            AssetKind::PrimitivePointLight => Some(PlaceKind::Light(LightKind::Point)),
            AssetKind::PrimitiveSpotLight => Some(PlaceKind::Light(LightKind::Spot)),
            AssetKind::File if self.group == Group::Models => {
                Some(PlaceKind::Object(SpawnKind::Model {
                    path: self.path.clone(),
                }))
            }
            AssetKind::File => None,
        }
    }
    fn matches_query(&self, q: &str) -> bool {
        if q.is_empty() {
            return true;
        }
        match self.kind {
            AssetKind::PrimitiveBox => {
                fold("küp").contains(q) || "cube".contains(q) || "box".contains(q)
            }
            AssetKind::PrimitiveSphere => fold("küre").contains(q) || "sphere".contains(q),
            AssetKind::PrimitivePointLight => {
                fold("nokta ışık").contains(q) || "point light".contains(q)
            }
            AssetKind::PrimitiveSpotLight => {
                fold("spot ışık").contains(q) || "spot light".contains(q)
            }
            AssetKind::File => {
                fold(&self.path).contains(q)
                    || (self.card.is_some() || self.label.is_some())
                        && [Lang::Tr, Lang::En]
                            .iter()
                            .any(|&lang| fold(self.title(lang)).contains(q))
            }
        }
    }
}

// Editör paketi açıldığında çalışma dizini Contents/Resources olur.
// Sadece dizin kayıtlarını ve boyutları oku. Harici bağlantıları izleme.
fn scan(directory: &Path, files: &mut Vec<Asset>) {
    if !directory.is_dir() || directory.is_symlink() {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() || entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if kind.is_dir() {
            scan(&path, files);
        } else if kind.is_file() {
            let group = match path.extension().and_then(|value| value.to_str()) {
                Some(ext) if ext.eq_ignore_ascii_case("glb") => Group::Models,
                Some(ext) if ext.eq_ignore_ascii_case("wav") => Group::Sounds,
                _ => continue,
            };
            let Ok(meta) = entry.metadata() else { continue };
            let bytes = meta.len();
            let size = if bytes >= 1 << 20 {
                format!("{:.1} MiB", bytes as f64 / 1_048_576.)
            } else {
                format!("{} KiB", bytes.div_ceil(1024))
            };
            files.push(Asset {
                group,
                kind: AssetKind::File,
                label: path
                    .to_str()
                    .and_then(cards::label)
                    .filter(|label| label.bytes == bytes),
                card: path
                    .to_str()
                    .and_then(cards::lookup)
                    .filter(|c| c.bytes == bytes),
                path: path.to_string_lossy().into_owned(),
                size,
            });
        }
    }
}

// İngilizce klavyede "isik", "gol" veya "cam gecidi" yazmak da yeterlidir.
pub(super) fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'Ç' | 'ç' => 'c',
            'Â' | 'â' => 'a',
            'É' | 'é' => 'e',
            'Ğ' | 'ğ' => 'g',
            'İ' | 'ı' => 'i',
            'Ö' | 'ö' => 'o',
            'Ş' | 'ş' => 's',
            'Ü' | 'ü' => 'u',
            _ => c.to_ascii_lowercase(),
        })
        .collect()
}

pub(super) struct Content {
    previews: Vec<TextureHandle>,
    sheet: cards::Sheet,
    files: Vec<Asset>,
    group: Group,
    selected: Option<usize>,
    query: String,
    focus: bool,
    list: bool,
    // Değişiklik olduğunda seçimi bir kez görünür tut. Sonrasında elle
    // başka satırlara kaydırırken görünümü seçime geri çekme.
    reveal: Option<(Group, Option<usize>, usize, usize)>,
    dragging: Option<(PlaceKind, String)>,
    pending_spawn: Option<PlaceKind>,
}

impl Content {
    pub(super) fn new(ctx: &Context) -> Result<Self, String> {
        let mut previews = Vec::with_capacity(SCENES.len());
        for (name, _, bytes) in SCENES {
            let image = image::load_from_memory(bytes)
                .map_err(|e| format!("{name} · {e}"))?
                .into_rgb8();
            let pixels = egui::ColorImage::from_rgb(
                [image.width() as usize, image.height() as usize],
                &image,
            );
            previews.push(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR));
        }
        let mut scanned = vec![];
        scan(Path::new("assets"), &mut scanned);
        scanned.sort_by(|a, b| {
            a.title(Lang::En)
                .cmp(b.title(Lang::En))
                .then(a.path.cmp(&b.path))
        });
        let mut files = vec![
            Asset {
                group: Group::Models,
                kind: AssetKind::PrimitiveBox,
                label: None,
                card: None,
                path: "primitive:box".into(),
                size: "1 × 1 × 1".into(),
            },
            Asset {
                group: Group::Models,
                kind: AssetKind::PrimitiveSphere,
                label: None,
                card: None,
                path: "primitive:sphere".into(),
                size: "Ø 1.0".into(),
            },
            Asset {
                group: Group::Models,
                kind: AssetKind::PrimitivePointLight,
                label: None,
                card: None,
                path: "primitive:point_light".into(),
                size: "12 m".into(),
            },
            Asset {
                group: Group::Models,
                kind: AssetKind::PrimitiveSpotLight,
                label: None,
                card: None,
                path: "primitive:spot_light".into(),
                size: "35°".into(),
            },
        ];
        files.extend(scanned);
        Ok(Self {
            previews,
            sheet: cards::Sheet::load(ctx)?,
            files,
            group: Group::Scenes,
            selected: None,
            query: String::new(),
            focus: false,
            list: false,
            reveal: None,
            dragging: None,
            pending_spawn: None,
        })
    }

    pub(super) fn dragging(&self) -> bool {
        self.dragging.is_some()
    }

    pub(super) fn cancel_drag(&mut self) {
        self.dragging = None;
        self.pending_spawn = None;
    }

    pub(super) fn placement(
        &mut self,
        response: Response,
        title: &str,
        item: impl FnOnce() -> PlaceKind,
    ) {
        if response.drag_started() {
            self.dragging = Some((item(), title.into()));
        } else if response.clicked() {
            self.pending_spawn = Some(item());
        }
    }

    pub(super) fn finish_drag(
        &mut self,
        ctx: &Context,
        view: Rect,
        editing: bool,
        lang: Lang,
    ) -> Option<(PlaceKind, Option<[f32; 2]>)> {
        if let Some(kind) = self.pending_spawn.take() {
            return editing.then_some((kind, None));
        }
        let (_, label) = self.dragging.as_ref()?;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.dragging = None;
            return None;
        }
        let pointer = ctx.input(|i| i.pointer.latest_pos());
        let down = ctx.input(|i| i.pointer.primary_down());
        let over_view = pointer.is_some_and(|p| view.contains(p));
        if down {
            if let Some(pos) = pointer {
                let p = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::new("content-drag-ghost"),
                ));
                if over_view && editing {
                    p.rect_stroke(
                        view.shrink(2.),
                        2,
                        Stroke::new(2., BLUE.gamma_multiply(0.85)),
                        StrokeKind::Inside,
                    );
                    p.circle_stroke(pos, 9., Stroke::new(1.5, BLUE));
                    p.line_segment(
                        [pos - vec2(13., 0.), pos + vec2(13., 0.)],
                        Stroke::new(1.1, BLUE.gamma_multiply(0.75)),
                    );
                    p.line_segment(
                        [pos - vec2(0., 13.), pos + vec2(0., 13.)],
                        Stroke::new(1.1, BLUE.gamma_multiply(0.75)),
                    );
                }
                let text = if !editing && over_view {
                    lang.t("Düzenleme modunda bırak", "Drop in Edit mode")
                        .to_owned()
                } else {
                    format!("+ {label}")
                };
                let galley = p.layout_no_wrap(
                    text,
                    bold(12.),
                    if !editing && over_view { WARM } else { TEXT },
                );
                let pill =
                    Rect::from_min_size(pos + vec2(14., 12.), galley.size() + vec2(16., 10.));
                p.rect(
                    pill,
                    5,
                    Color::from_rgba_unmultiplied(18, 22, 30, 225),
                    Stroke::new(
                        1.2,
                        if !editing && over_view {
                            WARM
                        } else if over_view {
                            BLUE
                        } else {
                            LINE
                        },
                    ),
                    StrokeKind::Inside,
                );
                p.galley(pill.min + vec2(8., 5.), galley, TEXT);
            }
            return None;
        }
        let (kind, _) = self.dragging.take()?;
        if !editing || !over_view || view.width() <= 1. || view.height() <= 1. {
            return None;
        }
        let pos = pointer?;
        let nx = ((pos.x - view.left()) / view.width()).clamp(0., 1.);
        let ny = ((pos.y - view.top()) / view.height()).clamp(0., 1.);
        Some((kind, Some([nx, ny])))
    }

    #[cfg(test)]
    pub(super) fn selected_path(&self) -> Option<&str> {
        self.selected.map(|i| self.files[i].path.as_str())
    }
    pub(super) fn reveal_path(&mut self, path: &str) -> bool {
        let Some(i) = self.files.iter().position(|file| file.path == path) else {
            return false;
        };
        self.change_group(self.files[i].group);
        self.query.clear();
        self.focus = false;
        self.selected = Some(i);
        self.reveal = None;
        true
    }
    pub(super) fn focus_scenes(&mut self) {
        self.change_group(Group::Scenes);
        self.focus_search();
    }

    fn change_group(&mut self, group: Group) {
        if self.group != group {
            self.group = group;
            self.query.clear();
            self.selected = None;
            self.reveal = None;
        }
    }

    pub(super) fn focus_search(&mut self) {
        self.focus = true;
    }

    fn matches(&self) -> Vec<usize> {
        let q = fold(self.query.trim());
        if self.group == Group::Scenes {
            SCENES
                .iter()
                .enumerate()
                .filter_map(|(i, (tr, en, _))| {
                    let id = crate::native::SCENES.get(i).copied().unwrap_or("lantern");
                    (q.is_empty()
                        || fold(tr).contains(&q)
                        || fold(en).contains(&q)
                        || id.contains(&q))
                    .then_some(i)
                })
                .collect()
        } else {
            self.files
                .iter()
                .enumerate()
                .filter_map(|(i, file)| {
                    (file.group == self.group && file.matches_query(&q)).then_some(i)
                })
                .collect()
        }
    }

    pub(super) fn show(&mut self, ui: &mut Ui, lang: Lang, scene: usize) -> Option<usize> {
        let bounds = ui.available_rect_before_wrap();
        if bounds.width() < 100. || bounds.height() < 34. {
            return None;
        }
        let mut area = child(ui, bounds, "content");
        let ui = &mut area;
        ui.painter().rect_filled(bounds, 0, BG);
        let left = if bounds.width() < 495. {
            38.
        } else {
            (bounds.width() * 0.18).clamp(135., 172.)
        };
        let mut folders = bounds;
        folders.max.x = bounds.left() + left;
        self.folders(ui, folders, lang);

        let mut header = bounds;
        header.min.x = folders.right() + 1.;
        header.max.y = header.top() + 34.;
        self.toolbar(ui, header, lang);
        let mut body = Rect::from_min_max(header.left_bottom(), bounds.max).shrink2(vec2(9., 7.));
        if body.height() < 8. || body.width() < 32. {
            return None;
        }
        let matches = self.matches();
        if matches.is_empty() {
            line(
                ui.painter(),
                body,
                lang.t("Sonuç bulunamadı", "No results"),
                MUTED,
            );
            return None;
        }
        if let Some(i) = self
            .selected
            .filter(|i| self.group != Group::Scenes && matches.contains(i))
            && body.height() >= 85.
        {
            let mut foot = body;
            foot.min.y = body.bottom() - 20.;
            body.max.y = foot.top() - 4.;
            let file = &self.files[i];
            let hint = if self.group == Group::Models {
                lang.t(
                    "Sahneye sürükle-bırak veya çift tıkla",
                    "Drag into viewport or double-click",
                )
            } else {
                lang.t("Salt okunur", "Read only")
            };
            let detail = file
                .card
                .map(|c| c.dimensions())
                .unwrap_or_else(|| file.size.clone());
            let label = format!("{}   ·   {}   ·   {}", file.title(lang), detail, hint);
            line(ui.painter(), foot, &label, MUTED);
        }

        let list = self.list || body.height() < 78. || body.width() < 94.;
        let spacing = if list { 3. } else { 8. };
        let cols = if list {
            1
        } else {
            ((body.width() + spacing) / 126.).floor().max(1.) as usize
        };
        let rows = ((body.height() + spacing) / if list { 37. } else { 123. })
            .round()
            .max(1.);
        let height = ((body.height() + spacing) / rows - spacing)
            .clamp(if list { 28. } else { 77. }, if list { 40. } else { 146. });
        let selected = if self.group == Group::Scenes {
            Some(scene)
        } else {
            self.selected
        };
        let target = (self.group, selected, cols, rows as usize);
        let mut scroll = egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .id_salt(("content-items", self.group))
            .scroll_source(
                egui::scroll_area::ScrollSource::SCROLL_BAR
                    | egui::scroll_area::ScrollSource::MOUSE_WHEEL,
            )
            .animated(false);
        if self.reveal != Some(target) {
            let row = matches
                .iter()
                .position(|i| Some(*i) == selected)
                .unwrap_or(0)
                / cols;
            let max = (matches.len().div_ceil(cols) as f32 - rows).max(0.);
            scroll = scroll.vertical_scroll_offset((row as f32).min(max) * (height + spacing));
            self.reveal = Some(target);
        }
        let mut choice = None;
        let mut grid = child(ui, body, "entries");
        grid.spacing_mut().item_spacing.y = spacing;
        scroll.show(&mut grid, |ui| {
            let width = ui.available_width();
            let tile = (width + spacing) / cols as f32 - spacing;
            for items in matches.chunks(cols) {
                let (row, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                for (col, &i) in items.iter().enumerate() {
                    let at = row.min + vec2(col as f32 * (tile + spacing), 0.);
                    let rect = Rect::from_min_size(at, vec2(tile, height));
                    let title = if self.group == Group::Scenes {
                        name(i, lang)
                    } else {
                        self.files[i].title(lang)
                    };
                    let hit = if self.group == Group::Models {
                        draggable_button(ui, rect, (self.group, i), title)
                    } else {
                        button(ui, rect, (self.group, i), title)
                    };
                    if hit.gained_focus() {
                        hit.scroll_to_me(None);
                    }
                    if ui.is_rect_visible(rect) {
                        let active = selected == Some(i);
                        let fill = if active {
                            BLUE.gamma_multiply(0.34)
                        } else if hit.hovered() {
                            HOVER
                        } else {
                            FIELD
                        };
                        let p = ui.painter_at(rect);
                        p.rect_filled(rect, 3, fill);
                        let mut thumb = rect.shrink(2.);
                        if list {
                            thumb.max.x =
                                thumb.left() + (thumb.height() * 1.55).min(rect.width() * 0.42);
                        } else {
                            thumb.max.y -= 39.;
                        }
                        let (kind, info) = if self.group == Group::Scenes {
                            preview(ui, thumb, &self.previews[i]);
                            let label = if i == crate::native::SCENES.len() {
                                "Model"
                            } else {
                                lang.t("Sahne", "Scene")
                            };
                            (label, "")
                        } else {
                            let file = &self.files[i];
                            if let Some(c) = file.card {
                                self.sheet.show(ui, thumb, c);
                            } else {
                                asset_icon(&p, thumb, self.group, &file.kind);
                            }
                            let ext = match file.kind {
                                AssetKind::PrimitiveBox | AssetKind::PrimitiveSphere => {
                                    lang.t("Temel", "Shape")
                                }
                                AssetKind::PrimitivePointLight | AssetKind::PrimitiveSpotLight => {
                                    lang.t("Işık", "Light")
                                }
                                AssetKind::File if self.group == Group::Models => "GLB",
                                AssetKind::File => "WAV",
                            };
                            (ext, file.size.as_str())
                        };
                        caption(&p, rect, thumb, list, title, kind, info);
                        if active || hit.has_focus() || hit.hovered() {
                            p.rect_stroke(
                                rect,
                                3,
                                Stroke::new(if active { 2. } else { 1. }, BLUE),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    if hit.clicked() {
                        if self.group == Group::Scenes {
                            choice = Some(i);
                        } else {
                            self.selected = Some(i);
                        }
                    }
                    if self.group == Group::Models {
                        if hit.double_clicked()
                            && let Some(place) = self.files[i].place_kind()
                        {
                            self.pending_spawn = Some(place);
                        }
                        if hit.drag_started()
                            && let Some(place) = self.files[i].place_kind()
                        {
                            self.selected = Some(i);
                            self.dragging = Some((place, title.to_owned()));
                        }
                    }
                    let tip = if self.group == Group::Scenes {
                        title.to_owned()
                    } else {
                        let file = &self.files[i];
                        match file.kind {
                            AssetKind::PrimitiveBox
                            | AssetKind::PrimitiveSphere
                            | AssetKind::PrimitivePointLight
                            | AssetKind::PrimitiveSpotLight => format!(
                                "{}  ·  {}",
                                title,
                                lang.t(
                                    "Sahneye sürükle veya çift tıkla",
                                    "Drag to viewport or double-click"
                                )
                            ),
                            AssetKind::File if self.group == Group::Models => format!(
                                "{}  ·  {}  ·  {}",
                                file.path,
                                file.size,
                                lang.t(
                                    "Sahneye sürükle veya çift tıkla",
                                    "Drag to viewport or double-click"
                                )
                            ),
                            AssetKind::File => format!("{}  ·  {}", file.path, file.size),
                        }
                    };
                    if self.group == Group::Models
                        && let Some(c) = self.files[i].card
                    {
                        hit.on_hover_ui(|ui| {
                            ui.strong(c.label(lang));
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(224., 140.), Sense::hover());
                            self.sheet.show(ui, rect, c);
                            ui.label(format!(
                                "{}  ·  {} {}",
                                c.dimensions(),
                                c.triangles,
                                lang.t("üçgen", "triangles")
                            ));
                            ui.weak(tip);
                        });
                    } else {
                        hit.on_hover_text(tip);
                    }
                }
            }
        });
        choice
    }

    fn folders(&mut self, ui: &mut Ui, bounds: Rect, lang: Lang) {
        let p = ui.painter();
        p.rect_filled(bounds, 0, PANEL);
        p.vline(bounds.right(), bounds.y_range(), Stroke::new(1., LINE));
        let compact = bounds.width() < 100.;
        let mut parts = bounds.shrink(5.);
        if !compact && bounds.height() >= 122. {
            p.text(
                bounds.min + vec2(13., 17.),
                Align2::LEFT_CENTER,
                lang.t("KLASÖRLER", "FOLDERS"),
                bold(10.5),
                MUTED,
            );
            parts.min.y = bounds.top() + 34.;
        }
        let mut sidebar = child(ui, parts, "folders");
        egui::ScrollArea::vertical()
            .id_salt("categories")
            .auto_shrink([false; 2])
            .show(&mut sidebar, |ui| {
                for group in [Group::Scenes, Group::Models, Group::Sounds] {
                    let width = ui.available_width();
                    let (r, _) = ui.allocate_exact_size(vec2(width, 25.), Sense::hover());
                    let label = group.label(lang);
                    let res = button(ui, r, group, label);
                    let p = ui.painter();
                    let active = group == self.group;
                    if active || res.hovered() || res.has_focus() {
                        p.rect_filled(
                            r,
                            3,
                            if active {
                                BLUE.gamma_multiply(0.25)
                            } else {
                                HOVER
                            },
                        );
                    }
                    let center = pos2(r.left() + 14., r.center().y);
                    let color = group.color();
                    p.rect_filled(
                        Rect::from_center_size(center + vec2(-3., -4.), vec2(8., 5.)),
                        1,
                        color,
                    );
                    p.rect_filled(
                        Rect::from_center_size(center + vec2(0., 1.), vec2(14., 10.)),
                        1,
                        color,
                    );
                    p.hline(
                        center.x - 6. ..=center.x + 6.,
                        center.y - 2.,
                        Stroke::new(1., Color::BLACK.gamma_multiply(0.25)),
                    );
                    if !compact {
                        let count = if group == Group::Scenes {
                            SCENES.len()
                        } else {
                            self.files
                                .iter()
                                .filter(|entry| entry.group == group)
                                .count()
                        };
                        p.text(
                            r.left_center() + vec2(29., 0.),
                            Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(12.),
                            TEXT,
                        );
                        p.text(
                            r.right_center() - vec2(9., 0.),
                            Align2::RIGHT_CENTER,
                            count,
                            FontId::proportional(11.),
                            MUTED,
                        );
                    }
                    if res.clicked() {
                        self.change_group(group);
                    }
                    if compact {
                        res.on_hover_text(label);
                    }
                }
            });
    }

    fn toolbar(&mut self, ui: &mut Ui, bounds: Rect, lang: Lang) {
        let p = ui.painter().clone();
        p.rect_filled(bounds, 0, PANEL);
        p.hline(bounds.x_range(), bounds.bottom(), Stroke::new(1., LINE));
        let y = bounds.center().y;
        let mut bar = bounds.shrink2(vec2(9., 5.));
        if bounds.width() >= 185. {
            for list in [true, false] {
                let icon = Rect::from_center_size(pos2(bar.right() - 12., y), vec2(24., 23.));
                let label = if list {
                    lang.t("Liste", "List")
                } else {
                    lang.t("Izgara", "Grid")
                };
                let r = button(ui, icon, ("view", list), label);
                if r.clicked() {
                    self.list = list;
                    self.reveal = None;
                }
                let active = list == self.list;
                if active || r.hovered() || r.has_focus() {
                    p.rect_filled(
                        icon,
                        3,
                        if active {
                            BLUE.gamma_multiply(0.2)
                        } else {
                            HOVER
                        },
                    );
                }
                let color = if active { BLUE } else { MUTED };
                for i in 0..if list { 3 } else { 4 } {
                    let at = if list {
                        vec2(0., (i as f32 - 1.) * 4.)
                    } else {
                        vec2((i % 2) as f32 * 7. - 3.5, (i / 2) as f32 * 7. - 3.5)
                    };
                    let size = if list { vec2(13., 2.) } else { vec2(5., 5.) };
                    p.rect_filled(Rect::from_center_size(icon.center() + at, size), 1, color);
                }
                r.on_hover_text(label);
                bar.max.x -= 26.;
            }
            bar.max.x -= 7.;
        }
        if bar.width() >= 340. {
            let root = p.text(
                bar.left_center(),
                Align2::LEFT_CENTER,
                lang.t("İçerik", "Content"),
                FontId::proportional(12.),
                MUTED,
            );
            let arrow = root.right_center() + vec2(11., 0.);
            p.add(egui::Shape::line(
                vec![
                    arrow + vec2(-2., -3.),
                    arrow + vec2(1., 0.),
                    arrow + vec2(-2., 3.),
                ],
                Stroke::new(1.2, MUTED),
            ));
            p.text(
                arrow + vec2(11., 0.),
                Align2::LEFT_CENTER,
                self.group.label(lang),
                bold(12.),
                TEXT,
            );
            bar.min.x = (bar.left() + 146.).max(bar.right() - 290.);
        }
        if bar.width() < 52. {
            return;
        }
        let id = ui.make_persistent_id("content-search");
        if std::mem::take(&mut self.focus) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let focused = ui.memory(|m| m.has_focus(id));
        p.rect_filled(bar, 4, BG);
        p.rect_stroke(
            bar,
            4,
            Stroke::new(1., if focused { BLUE } else { LINE }),
            StrokeKind::Inside,
        );
        let at = bar.left_center() + vec2(11., -1.);
        p.circle_stroke(at, 4., Stroke::new(1.3, MUTED));
        p.line_segment(
            [at + vec2(3., 3.), at + vec2(6., 6.)],
            Stroke::new(1.4, MUTED),
        );
        let mut text = bar.shrink2(vec2(0., 2.));
        text.min.x += 23.;
        text.max.x -= 21.;
        if !self.query.is_empty() {
            let close = Rect::from_center_size(bar.right_center() - vec2(11., 0.), vec2(19., 19.));
            let clear = button(
                ui,
                close,
                "clear",
                lang.t("Aramayı temizle", "Clear search"),
            );
            for dx in [-3., 3.] {
                let d = vec2(dx, 3.);
                p.line_segment(
                    [close.center() - d, close.center() + d],
                    Stroke::new(1.4, if clear.hovered() { TEXT } else { MUTED }),
                );
            }
            if clear.clicked() {
                self.query.clear();
                self.reveal = None;
            }
        }
        let search = ui.place(
            text,
            egui::TextEdit::singleline(&mut self.query)
                .id(id)
                .font(FontId::proportional(12.))
                .text_color(TEXT)
                .margin(0)
                .desired_width(text.width())
                .frame(false)
                .vertical_align(Align::Center)
                .hint_text(lang.t("İçerikte ara", "Search content")),
        );
        if search.changed() {
            self.reveal = None;
        }
    }
}

fn child(parent: &mut Ui, r: Rect, salt: &str) -> Ui {
    let mut child = parent.new_child(
        UiBuilder::new()
            .id_salt(salt)
            .max_rect(r)
            .layout(egui::Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(parent.clip_rect().intersect(r));
    child
}

fn button(ui: &Ui, rect: Rect, id: impl std::hash::Hash, label: &str) -> Response {
    let response = ui
        .interact(rect, ui.id().with(id), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

fn draggable_button(ui: &Ui, rect: Rect, id: impl std::hash::Hash, label: &str) -> Response {
    let response = ui
        .interact(rect, ui.id().with(id), Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::Grab);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

fn line(p: &Painter, rect: Rect, text: &str, color: Color) {
    if rect.width() < 1. {
        return;
    }
    let mut job =
        egui::text::LayoutJob::simple_singleline(text.into(), FontId::proportional(12.), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width());
    let galley = p.layout_job(job);
    p.galley(
        rect.left_center() - vec2(0., galley.size().y * 0.5),
        galley,
        color,
    );
}

fn caption(p: &Painter, rect: Rect, thumb: Rect, list: bool, title: &str, kind: &str, info: &str) {
    let mut label = rect.shrink2(vec2(8., 0.));
    let font = FontId::proportional(11.);
    if list {
        label.min.x = thumb.right() + 9.;
        if rect.width() >= 235. {
            p.text(
                label.right_center(),
                Align2::RIGHT_CENTER,
                info,
                font.clone(),
                MUTED,
            );
            p.text(
                label.right_center() - vec2(72., 0.),
                Align2::RIGHT_CENTER,
                kind,
                font,
                MUTED,
            );
            label.max.x -= 124.;
        }
    } else {
        label.min.y = thumb.bottom() + 2.;
        let baseline = label.bottom() - 12.;
        p.text(
            pos2(label.left(), baseline),
            Align2::LEFT_CENTER,
            kind,
            font.clone(),
            MUTED,
        );
        p.text(
            pos2(label.right(), baseline),
            Align2::RIGHT_CENTER,
            info,
            font,
            MUTED,
        );
        label.max.y = baseline - 6.;
    }
    line(p, label, title, TEXT);
}

fn preview(ui: &Ui, rect: Rect, image: &TextureHandle) {
    let ratio = (rect.height() / rect.width()) * (image.size_vec2().x / image.size_vec2().y);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2((1. / ratio).min(1.), ratio.min(1.)));
    egui::Image::new(image)
        .uv(uv)
        .corner_radius(2)
        .paint_at(ui, rect);
}

/// The project browser shares the built-in icons, but never uses a thumbnail
/// from an engine example for a project file with the same path.
pub(super) fn placement_icon(p: &Painter, rect: Rect, item: Option<&PlaceKind>) {
    let kind = match item {
        Some(PlaceKind::Object(SpawnKind::Box)) => AssetKind::PrimitiveBox,
        Some(PlaceKind::Object(SpawnKind::Sphere)) => AssetKind::PrimitiveSphere,
        Some(PlaceKind::Light(LightKind::Point)) => AssetKind::PrimitivePointLight,
        Some(PlaceKind::Light(LightKind::Spot)) => AssetKind::PrimitiveSpotLight,
        _ => AssetKind::File,
    };
    asset_icon(p, rect, Group::Models, &kind);
}

fn asset_icon(p: &Painter, rect: Rect, group: Group, kind: &AssetKind) {
    let p = p.with_clip_rect(rect);
    p.rect_filled(rect, 2, BG);
    let size = (rect.height() * 0.32).min(18.);
    let c = rect.center();
    let color = match kind {
        AssetKind::PrimitiveSphere => Color::from_rgb(198, 161, 255),
        AssetKind::PrimitivePointLight => Color::from_rgb(252, 206, 102),
        AssetKind::PrimitiveSpotLight => Color::from_rgb(255, 178, 92),
        _ => group.color(),
    };
    let pen = Stroke::new(1.6, color);
    if matches!(kind, AssetKind::PrimitivePointLight) {
        p.circle_filled(c, size * 0.38, color);
        for i in 0..8 {
            let dir = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
            p.line_segment([c + dir * (size * 0.58), c + dir * (size * 0.92)], pen);
        }
    } else if matches!(kind, AssetKind::PrimitiveSpotLight) {
        let apex = c + vec2(0., -size * 0.65);
        let bl = c + vec2(-size * 0.72, size * 0.68);
        let br = c + vec2(size * 0.72, size * 0.68);
        p.circle_filled(apex, size * 0.25, color);
        p.line_segment([apex, bl], pen);
        p.line_segment([apex, br], pen);
        p.add(egui::Shape::ellipse_stroke(
            c + vec2(0., size * 0.68),
            vec2(size * 0.72, size * 0.24),
            Stroke::new(1.2, color),
        ));
    } else if matches!(kind, AssetKind::PrimitiveSphere) {
        p.circle_stroke(c, size * 0.9, pen);
        p.add(egui::Shape::ellipse_stroke(
            c,
            vec2(size * 0.9, size * 0.36),
            Stroke::new(1.1, color),
        ));
        p.add(egui::Shape::ellipse_stroke(
            c,
            vec2(size * 0.36, size * 0.9),
            Stroke::new(1.1, color),
        ));
    } else if group == Group::Models {
        let point = |x, y| c + vec2(x, y) * size;
        let left = point(-0.85, -0.5);
        let right = point(0.85, -0.5);
        let foot = point(0., 1.);
        p.add(egui::Shape::line(
            vec![
                left,
                point(0., -1.),
                right,
                point(0.85, 0.5),
                foot,
                point(-0.85, 0.5),
                left,
                c,
                right,
            ],
            pen,
        ));
        p.line_segment([c, foot], pen);
    } else {
        for (i, amp) in [0.19, 0.54, 0.36, 0.88, 0.48, 0.73, 0.31, 0.52, 0.16]
            .into_iter()
            .enumerate()
        {
            let at = c + vec2((i as f32 - 4.) * 0.25 * size, 0.);
            p.vline(at.x, at.y - amp * size..=at.y + amp * size, pen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    #[test]
    fn catalogue_keeps_native_slots() {
        let ctx = Context::default();
        let mut content = Content::new(&ctx).unwrap();
        assert_eq!(content.previews.len(), crate::native::SCENES.len() + 1);
        assert_eq!(name(crate::native::SCENES.len(), Lang::En), "Lantern");
        for (query, slot) in [
            ("çam geçİDİ", 21),
            ("FOREST LAKE", 13),
            ("agir", usize::MAX),
            ("dag vadisi", 17),
            ("plak odasi", 24),
            ("pikap", 25),
            ("gece vardiyasi", 26),
            ("night shift", 26),
            ("16 · konsol", 27),
            ("16 · pencere", 28),
            ("16 · plan", 29),
            ("kamera turu", 30),
            ("lantern", crate::native::SCENES.len()),
        ] {
            content.query = query.into();
            if slot == usize::MAX {
                assert!(content.matches().is_empty());
            } else {
                assert_eq!(content.matches(), [slot]);
            }
        }
        content.group = Group::Models;
        for q in ["kanepe", "sofa"] {
            content.query = q.into();
            let mut paths: Vec<_> = content
                .matches()
                .into_iter()
                .map(|i| content.files[i].path.as_str())
                .collect();
            paths.sort_unstable();
            assert_eq!(
                paths,
                ["assets/interiors/boucle-sofa.glb", "assets/night/sofa.glb"]
            );
        }
        for q in [
            "bukle kanepe",
            "vardiya kanepesi",
            "islak cam",
            "clock wheel",
            "ekranlar · aktif",
            "samuray zirhi",
            "night shift sofa",
            "boucle sofa",
            "kagit sarkit",
            "turntable",
            "pikap",
        ] {
            content.query = q.into();
            assert_eq!(content.matches().len(), 1, "{q}");
        }
        content.query = "sample.glb".into();
        assert_eq!(content.matches().len(), 1);
        assert!(content.reveal_path("assets/interiors/stone-table.glb"));
        let chosen = content.selected.unwrap();
        assert_eq!(content.files[chosen].title(Lang::Tr), "Traverten sehpa");
        assert!(content.query.is_empty() && content.matches().contains(&chosen));
        assert!(!content.reveal_path("assets/unknown.glb"));
        assert_eq!(content.selected, Some(chosen));
        content.query = "sample.glb".into();
        content.group = Group::Sounds;
        assert!(content.matches().is_empty());
        for q in ["oda ugultusu", "extractor hum", "vent.wav"] {
            content.query = q.into();
            assert_eq!(content.matches().len(), 1, "{q}");
        }
        content.query = "wings.wav".into();
        assert_eq!(content.matches().len(), 1);
    }

    #[test]
    fn keyboard_search_and_click_select_the_filtered_slot() {
        for (width, height, scale, x) in [(960., 176., 2., 230.), (285., 260., 1., 93.)] {
            let ctx = Context::default();
            super::super::theme::setup(&ctx);
            let mut browser = Content::new(&ctx).unwrap();
            browser.change_group(Group::Sounds);
            browser.query = "wings.wav".into();
            browser.focus_scenes();
            let mut frame = |events| {
                let mut input = RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height))),
                    ..Default::default()
                };
                input
                    .viewports
                    .get_mut(&input.viewport_id)
                    .unwrap()
                    .native_pixels_per_point = Some(scale);
                let mut result = None;
                let _ = ctx.run(input, |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            result = browser.show(ui, Lang::Tr, crate::native::SCENES.len());
                        });
                });
                result
            };
            assert_eq!(frame(vec![]), None);
            assert!(ctx.wants_keyboard_input());
            assert_eq!(frame(vec![Event::Text("dag vadisi".into())]), None);
            frame(vec![]);
            let pos = pos2(x, 72.);
            let click = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(vec![Event::PointerMoved(pos), click(true)]);
            assert_eq!(frame(vec![click(false)]), Some(17));
        }
    }
}
