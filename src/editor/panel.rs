use super::icons::{self, Icon};
use egui::{
    Align2, Color32 as Color, Context, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

pub const WIDTH: f32 = 256.;
const PAD: f32 = 17.;
const BG: Color = Color::from_rgb(25, 27, 32);
const LINE: Color = Color::from_rgb(52, 55, 64);
const FIELD: Color = Color::from_rgb(39, 42, 50);
const HOVER: Color = Color::from_rgb(49, 53, 64);
const TEXT: Color = Color::from_rgb(239, 241, 247);
const MUTED: Color = Color::from_rgb(166, 174, 191);
const BLUE: Color = Color::from_rgb(131, 169, 255);
const MINT: Color = Color::from_rgb(104, 215, 181);

macro_rules! scenes {
    ($(($name:literal, $key:literal, $file:literal)),* $(,)?) => {
        pub const SCENES: [(&str,&str,&[u8]); crate::native::SCENES.len()+1] = [
            $(($name, $key, include_bytes!(concat!("previews/", $file, ".jpg")))),*
        ];
    };
}
scenes![
    ("Küp ve küre", "1", "metal"),
    ("Otomobil", "2", "car"),
    ("Avlu", "3", "architecture"),
    ("Orman", "4", "nature"),
    ("Işık odası · Kırmızı", "5", "studio"),
    ("Işık odası · Mavi", "6", "studio-blue"),
    ("Krom", "7", "chrome"),
    ("Teras · Gündüz", "8", "sky"),
    ("Teras · Gün batımı", "9", "sunset"),
    ("Işık galerisi", "0", "hall"),
    ("Cam atölyesi", "T", "atelier"),
    ("Atölye · Yakın plan", "Y", "atelier-detail"),
    ("Çam sırtı", "P", "ridge"),
    ("Orman Gölü", "J", "lake"),
    ("Orman Nehri", "N", "river"),
    ("Ege Koyu", "D", "sea"),
    ("Açık Okyanus", "A", "ocean"),
    ("Dağ Vadisi", "Z", "valley"),
    ("Fizik Atölyesi", "X", "physics"),
    ("Turna Göleti", "E", "flight"),
    ("Giriş Deneyi", "Q", "input"),
    ("Çam Geçidi", "Boşluk", "walk"),
    ("Fener", "M", "lantern"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Select(usize),
    Reset,
    Wind,
    Fog,
    Clouds,
    Hide,
}

#[derive(Clone, Copy, PartialEq)]
pub struct State {
    pub scene: usize,
    pub movement: bool,
    pub wind: bool,
    pub fog: bool,
    pub clouds: bool,
    pub size: [u32; 2],
}

// Keep recent frame times even when the GPU reuses the previous draw list.
// A short rolling average avoids strobing numbers at high refresh rates.
#[derive(Default)]
pub struct Rates {
    frames: std::collections::VecDeque<f32>,
    seconds: f32,
    pub revision: u64,
}
impl Rates {
    pub fn tick(&mut self, seconds: f32) {
        if seconds <= 0. || !seconds.is_finite() {
            return;
        }
        if self.frames.len() == 32 {
            self.frames.pop_front();
        }
        self.frames.push_back(seconds);
        self.seconds += seconds;
        if self.seconds >= 0.125 {
            self.revision += 1;
            self.seconds = 0.;
        }
    }
    fn average(&self) -> Option<f32> {
        (self.frames.len() >= 3).then(|| self.frames.len() as f32 / self.frames.iter().sum::<f32>())
    }
}

pub struct Panel {
    pub gallery: bool,
    previews: Vec<egui::TextureHandle>,
    pub rates: Rates,
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Semibold".into()))
}

fn setup(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    // Use the local macOS faces if available. The app also runs with egui's bundled fonts.
    let family = FontFamily::Proportional;
    let strong = FontFamily::Name("Semibold".into());
    fonts
        .families
        .insert(strong.clone(), fonts.families[&family].clone());
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/HelveticaNeue.ttc") {
        for (name, key, index) in [("Helvetica", family, 0), ("Helvetica Bold", strong, 1)] {
            let mut font = egui::FontData::from_owned(bytes.clone());
            font.index = index;
            fonts.font_data.insert(name.into(), font.into());
            fonts.families.get_mut(&key).unwrap().insert(0, name.into());
        }
    }
    ctx.set_fonts(fonts);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.set_visuals(egui::Visuals::dark());
    ctx.style_mut(|style| {
        style.animation_time = 0.11;
        style.spacing.item_spacing = Vec2::ZERO;
        style.spacing.scroll = egui::style::ScrollStyle::thin();
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1., BLUE);
    });
}

fn hit(ui: &mut Ui, rect: Rect, key: impl std::hash::Hash, label: &str) -> Response {
    let response = ui
        .interact(rect, ui.id().with(key), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.),
            6,
            Stroke::new(1.5, BLUE),
            StrokeKind::Outside,
        );
        if response.gained_focus() {
            response.scroll_to_me(None);
        }
    }
    response
}

fn row(ui: &mut Ui, height: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover())
        .0
}

fn separator(ui: &mut Ui) {
    let r = row(ui, 1.);
    ui.painter().rect_filled(r, 0, LINE);
}

fn label(ui: &Ui, at: Pos2, title: &str) {
    ui.painter()
        .text(at, Align2::LEFT_CENTER, title, bold(11.5), MUTED);
}

fn keycap(ui: &Ui, at: Pos2, text: &str) {
    let p = ui.painter();
    let width = if text.starts_with('⇧') { 26. } else { 19. };
    let rect = Rect::from_center_size(at, vec2(width, 17.));
    p.rect_stroke(
        rect,
        4,
        Stroke::new(1., Color::from_rgb(73, 77, 90)),
        StrokeKind::Inside,
    );
    p.text(
        at,
        Align2::CENTER_CENTER,
        text,
        FontId::monospace(10.5),
        MUTED,
    );
}

fn icon_button(ui: &mut Ui, at: Pos2, icon: Icon, tip: &str) -> bool {
    let rect = Rect::from_center_size(at, vec2(26., 26.));
    let r = hit(ui, rect, tip, tip);
    if r.hovered() {
        ui.painter().rect_filled(rect, 5, HOVER);
    }
    icons::draw(
        ui.painter(),
        at,
        icon,
        if r.hovered() { TEXT } else { MUTED },
    );
    r.on_hover_text(tip).clicked()
}

fn toggle(ui: &mut Ui, icon: Icon, title: &str, key: &str, on: bool) -> bool {
    let r = row(ui, 36.);
    let res = hit(ui, r.shrink2(vec2(7., 2.)), key, title);
    let p = ui.painter();
    if res.hovered() {
        p.rect_filled(res.rect, 6, FIELD);
    }
    let y = r.center().y;
    icons::draw(
        p,
        pos2(r.left() + PAD + 9., y),
        icon,
        if on { BLUE } else { MUTED },
    );
    p.text(
        pos2(r.left() + PAD + 29., y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(14.5),
        TEXT,
    );
    let x = r.right() - PAD - 15.;
    keycap(ui, pos2(x - 37., y), key);
    let t = ui.ctx().animate_bool(res.id.with("on"), on);
    let track = Color::from_rgb(68, 73, 84).lerp_to_gamma(Color::from_rgb(90, 135, 250), t);
    p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(30., 18.)), 9, track);
    p.circle_filled(pos2(x - 6. + t * 12., y), 6.5, Color::WHITE);
    res.clicked()
}

impl Panel {
    pub fn new(ctx: &Context) -> Result<Self, String> {
        setup(ctx);
        let mut previews = Vec::with_capacity(SCENES.len());
        for (name, _, bytes) in SCENES {
            let image = image::load_from_memory(bytes)
                .map_err(|e| e.to_string())?
                .into_rgb8();
            let pixels = egui::ColorImage::from_rgb(
                [image.width() as usize, image.height() as usize],
                &image,
            );
            previews.push(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR));
        }
        Ok(Self {
            gallery: false,
            previews,
            rates: Rates::default(),
        })
    }

    fn preview(&self, ui: &Ui, rect: Rect, index: usize, corner: egui::CornerRadius) {
        let image = &self.previews[index];
        let ratio = (rect.height() / rect.width()) * (image.size_vec2().x / image.size_vec2().y);
        let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2((1. / ratio).min(1.), ratio.min(1.)));
        egui::Image::new(image)
            .uv(uv)
            .corner_radius(corner)
            .paint_at(ui, rect);
    }

    pub fn show(&mut self, ctx: &Context, state: State) -> Option<Action> {
        let mut action = None;
        egui::SidePanel::right("Luma inspector")
            .exact_width(WIDTH)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(BG))
            .show_separator_line(false)
            .show(ctx, |ui| {
                let header = row(ui, 56.);
                let p = ui.painter();
                let origin = header.left_center();
                icons::logo(p, origin + vec2(PAD + 12., 0.));
                let title = p.text(
                    origin + vec2(51., 0.),
                    Align2::LEFT_CENTER,
                    "Luma",
                    bold(20.),
                    TEXT,
                );
                p.text(
                    title.right_center() + vec2(6., 0.),
                    Align2::LEFT_CENTER,
                    "Editor",
                    FontId::proportional(16.),
                    MUTED,
                );
                if icon_button(
                    ui,
                    header.right_center() - vec2(PAD + 8., 0.),
                    Icon::Hide,
                    "Paneli gizle  ·  U",
                ) {
                    action = Some(Action::Hide);
                }
                separator(ui);
                if self.gallery {
                    self.scene_list(ui, state, &mut action);
                } else {
                    self.controls(ui, state, &mut action);
                }
            });
        action
    }

    fn scene_list(&mut self, ui: &mut Ui, state: State, action: &mut Option<Action>) {
        let back = row(ui, 44.).shrink2(vec2(8., 4.));
        let resp = hit(ui, back, "back", "Sahneye dön");
        if resp.hovered() {
            ui.painter().rect_filled(back, 6, FIELD);
        }
        icons::draw(
            ui.painter(),
            back.left_center() + vec2(15., 0.),
            Icon::Back,
            BLUE,
        );
        ui.painter().text(
            back.left_center() + vec2(32., 0.),
            Align2::LEFT_CENTER,
            "Sahneler",
            bold(15.),
            TEXT,
        );
        if resp.clicked() {
            self.gallery = false;
        }
        egui::ScrollArea::vertical()
            .id_salt("gallery")
            .show(ui, |ui| {
                for (idx, (name, key, _)) in SCENES.iter().enumerate() {
                    let rect = row(ui, 43.).shrink2(vec2(9., 1.));
                    let response = hit(ui, rect, idx, name);
                    let active = state.scene == idx;
                    if active || response.hovered() {
                        ui.painter().rect_filled(
                            rect,
                            6,
                            if active {
                                Color::from_rgb(42, 57, 84)
                            } else {
                                HOVER
                            },
                        );
                    }
                    self.preview(
                        ui,
                        Rect::from_center_size(rect.left_center() + vec2(30., 0.), vec2(46., 28.)),
                        idx,
                        4.into(),
                    );
                    ui.painter().text(
                        rect.left_center() + vec2(63., 0.),
                        Align2::LEFT_CENTER,
                        *name,
                        FontId::proportional(13.5),
                        if active { BLUE } else { TEXT },
                    );
                    let hint = match (state.movement, *key) {
                        (true, "D") => "⇧D",
                        (true, "A") => "⇧A",
                        _ => *key,
                    };
                    keycap(ui, rect.right_center() - vec2(19., 0.), hint);
                    if response.clicked() {
                        self.gallery = false;
                        *action = Some(Action::Select(idx));
                    }
                }
            });
    }

    fn controls(&mut self, ui: &mut Ui, state: State, action: &mut Option<Action>) {
        // Keep the meter visible while the controls scroll in short windows.
        let height = (ui.available_height() - 89.).max(1.);
        egui::ScrollArea::vertical()
            .max_height(height)
            .auto_shrink([false, false])
            .id_salt("controls")
            .show(ui, |ui| {
                let heading = row(ui, 44.);
                label(ui, heading.left_center() + vec2(PAD, 0.), "SAHNE");
                let next = heading.right_center() - vec2(PAD + 7., 0.);
                if icon_button(ui, next - vec2(31., 0.), Icon::Back, "Önceki sahne") {
                    *action = Some(Action::Select(
                        (state.scene + SCENES.len() - 1) % SCENES.len(),
                    ));
                }
                if icon_button(ui, next, Icon::Next, "Sonraki sahne") {
                    *action = Some(Action::Select((state.scene + 1) % SCENES.len()));
                }
                let bounds = row(ui, (height - 268.).clamp(78., 148.)).shrink2(vec2(PAD, 0.));
                let select = hit(ui, bounds, "scene", "Sahne seç");
                let p = ui.painter();
                p.rect_filled(bounds, 8, if select.hovered() { HOVER } else { FIELD });
                let mut picture = bounds;
                picture.max.y -= 36.;
                self.preview(
                    ui,
                    picture,
                    state.scene,
                    egui::CornerRadius {
                        nw: 8,
                        ne: 8,
                        sw: 0,
                        se: 0,
                    },
                );
                let center = picture.left_bottom() + vec2(12., 18.);
                p.text(
                    center,
                    Align2::LEFT_CENTER,
                    SCENES[state.scene].0,
                    bold(14.),
                    TEXT,
                );
                icons::draw(
                    p,
                    picture.right_bottom() + vec2(-17., 18.),
                    Icon::Down,
                    MUTED,
                );
                p.rect_stroke(
                    bounds,
                    8,
                    Stroke::new(1., if select.hovered() { BLUE } else { LINE }),
                    StrokeKind::Inside,
                );
                if select.clicked() {
                    self.gallery = true;
                }
                ui.add_space(10.);
                let reset = row(ui, 34.).shrink2(vec2(PAD, 0.));
                let resp = hit(ui, reset, "reset", "Kamerayı sıfırla");
                let p = ui.painter();
                p.rect_filled(reset, 6, if resp.hovered() { HOVER } else { FIELD });
                icons::draw(p, reset.left_center() + vec2(18., 0.), Icon::Camera, MUTED);
                p.text(
                    reset.left_center() + vec2(36., 0.),
                    Align2::LEFT_CENTER,
                    "Kamerayı sıfırla",
                    FontId::proportional(14.),
                    TEXT,
                );
                keycap(ui, reset.right_center() - vec2(18., 0.), "K");
                if resp.clicked() {
                    *action = Some(Action::Reset);
                }
                ui.add_space(18.);
                separator(ui);
                ui.add_space(18.);
                let heading = row(ui, 14.);
                label(ui, heading.left_center() + vec2(PAD, 0.), "ATMOSFER");
                ui.add_space(7.);
                let wind_key = if state.movement { "⇧W" } else { "W" };
                if toggle(ui, Icon::Wind, "Rüzgâr", wind_key, state.wind) {
                    *action = Some(Action::Wind);
                }
                if toggle(ui, Icon::Fog, "Hacimsel sis", "F", state.fog) {
                    *action = Some(Action::Fog);
                }
                if toggle(ui, Icon::Cloud, "Bulutlar", "C", state.clouds) {
                    *action = Some(Action::Clouds);
                }
                ui.add_space(12.);
            });
        self.footer(ui, state);
    }

    fn footer(&self, ui: &mut Ui, state: State) {
        separator(ui);
        let r = row(ui, 54.).shrink2(vec2(PAD, 0.));
        let p = ui.painter();
        let fps = self.rates.average();
        let text = fps.map_or_else(|| "–".into(), |f| format!("{f:.0}"));
        let value = p.text(
            r.left_center() + vec2(0., -3.),
            Align2::LEFT_CENTER,
            text,
            bold(24.),
            TEXT,
        );
        p.text(
            value.right_center() + vec2(5., 3.),
            Align2::LEFT_CENTER,
            "FPS",
            bold(11.),
            MUTED,
        );
        let right = r.right() - 2.;
        let y = r.center().y - 1.;
        for dy in [-12., 0., 12.] {
            p.line_segment(
                [pos2(right - 125., y + dy), pos2(right, y + dy)],
                Stroke::new(0.75, LINE),
            );
        }
        let rates: Vec<_> = self.rates.frames.iter().map(|s| s.recip()).collect();
        let max = rates.iter().copied().fold(30.0, f32::max);
        let min = rates.iter().copied().fold(max, f32::min).min(max * 0.80);
        let points: Vec<_> = rates
            .iter()
            .rev()
            .enumerate()
            .map(|(i, f)| {
                pos2(
                    right - i as f32 * 4.,
                    y + 9. - 18. * (f - min) / (max - min),
                )
            })
            .collect();
        if let Some(&at) = points.first() {
            p.circle_filled(at, 2.4, MINT);
            p.add(egui::Shape::line(points, Stroke::new(1.4, MINT)));
        }
        let row = row(ui, 34.).shrink2(vec2(PAD, 0.));
        let p = ui.painter();
        let [w, h] = state.size;
        p.circle_filled(row.left_center() + vec2(3., 0.), 3., MINT);
        p.text(
            row.left_center() + vec2(13., 0.),
            Align2::LEFT_CENTER,
            "Metal",
            FontId::proportional(13.),
            MUTED,
        );
        if let Some(rate) = fps {
            p.text(
                row.left_center() + vec2(57., 0.),
                Align2::LEFT_CENTER,
                format!("{:.1} ms", 1000. / rate),
                FontId::monospace(11.5),
                MUTED,
            );
        }
        p.text(
            row.right_center(),
            Align2::RIGHT_CENTER,
            format!("{w} × {h}"),
            FontId::monospace(12.),
            MUTED,
        );
    }
}
