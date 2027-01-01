use super::super::{content, icons, theme::*};
use super::*;
use egui::{
    Align, Align2, Button, Color32 as Color, Context, FontId, Frame, Label, Layout, Margin, Pos2,
    Rect, Response, RichText as Text, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
    pos2, vec2,
};

// Keep scene IDs stable for saved edits and the player. Only
// the project center puts the featured room at the front of both lists.
const FEATURED: usize = 26;
const SURFACE: Color = Color::from_rgb(27, 30, 36);
const RAIL: Color = Color::from_rgb(18, 21, 26);
const ACCENT: Color = Color::from_rgb(122, 181, 251);
const SELECTED: Color = Color::from_rgb(39, 62, 90);
const ERROR: Color = Color::from_rgb(255, 154, 132);

fn title(ui: &mut Ui, msg: &str, size: f32) {
    ui.label(Text::new(msg).font(bold(size)).color(TEXT));
}
fn note(ui: &mut Ui, msg: impl Into<String>) {
    ui.label(Text::new(msg).size(13.).color(MUTED));
}
fn button(ui: &mut Ui, txt: &str, primary: bool) -> Response {
    let (bg, fg) = if primary {
        (ACCENT, RAIL)
    } else {
        (HOVER, TEXT)
    };
    ui.add(
        Button::new(Text::new(txt).font(bold(13.)).color(fg))
            .min_size(vec2(0., 34.))
            .fill(bg)
            .stroke(Stroke::NONE)
            .corner_radius(6),
    )
}
fn wide(ui: &mut Ui, txt: &str, primary: bool) -> Response {
    let (bg, fg) = if primary {
        (ACCENT, RAIL)
    } else {
        (HOVER, TEXT)
    };
    ui.add(
        Button::new(Text::new(txt).font(bold(13.)).color(fg))
            .min_size(vec2(ui.available_width(), 36.))
            .fill(bg)
            .stroke(Stroke::NONE)
            .corner_radius(6),
    )
}
fn choice(ui: &mut Ui, txt: &str, selected: bool) -> bool {
    ui.add(
        Button::new(
            Text::new(txt)
                .font(bold(13.))
                .color(if selected { ACCENT } else { MUTED }),
        )
        .min_size(vec2(0., 29.))
        .fill(if selected { SELECTED } else { FIELD })
        .stroke(Stroke::NONE)
        .corner_radius(5),
    )
    .clicked()
}
fn divider(ui: &mut Ui) {
    ui.add_space(7.);
    ui.separator();
    ui.add_space(7.);
}
fn path_label(ui: &mut Ui, path: &Path) {
    let full = path.to_string_lossy();
    let short = path
        .strip_prefix(catalog::home())
        .map(|p| format!("~/{}", p.display()))
        .unwrap_or_else(|_| full.to_string());
    ui.add(Label::new(Text::new(short).color(MUTED).size(12.)).truncate())
        .on_hover_text(full.as_ref());
}
fn button_side(ui: &mut Ui, page: Page, label: &str, selected: bool, small: bool) -> Response {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.), Sense::click());
    let p = ui.painter();
    let c = if selected {
        ACCENT
    } else if response.hovered() {
        TEXT
    } else {
        MUTED
    };
    if selected || response.hovered() {
        p.rect_filled(r, 7, if selected { SELECTED } else { PANEL });
    }
    let at = pos2(
        if small { r.center().x } else { r.left() + 22. },
        r.center().y,
    );
    let stroke = Stroke::new(1.6, c);
    let line = |a, b| {
        p.line_segment([at + a, at + b], stroke);
    };
    let rect = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_min_size(at + vec2(x, y), vec2(w, h)),
            2,
            stroke,
            StrokeKind::Middle,
        );
    };
    match page {
        Page::Projects => {
            rect(-8., -5., 16., 11.);
            line(vec2(-7., -5.), vec2(-7., -8.));
            line(vec2(-7., -8.), vec2(-1., -8.));
            line(vec2(-1., -8.), vec2(2., -5.));
        }
        Page::Create => {
            line(vec2(-7., 0.), vec2(7., 0.));
            line(vec2(0., -7.), vec2(0., 7.));
        }
        Page::Scenes => {
            for x in [-7., 2.] {
                for y in [-7., 2.] {
                    rect(x, y, 5., 5.);
                }
            }
        }
        Page::Settings => {
            for (x, y) in [(-3., -5.), (4., 0.), (-2., 5.)] {
                line(vec2(-7., y), vec2(7., y));
                p.circle(at + vec2(x, y), 2., RAIL, stroke);
            }
        }
    }
    if !small {
        p.text(at + vec2(21., 0.), Align2::LEFT_CENTER, label, bold(14.), c);
    }
    response.on_hover_text(label)
}

fn crop(size: [usize; 2], area: Rect) -> Rect {
    let scale = area.aspect_ratio() * size[1] as f32 / size[0] as f32;
    Rect::from_center_size(pos2(0.5, 0.5), vec2(scale.min(1.), scale.recip().min(1.)))
}

impl Hub {
    pub(super) fn ui(&mut self, ctx: &Context, lang: &mut Lang, supported: bool) -> Option<Action> {
        let mut action = None;
        let l = *lang;
        let small = ctx.screen_rect().width() < 950.;
        let slim = ctx.screen_rect().height() < 500.;
        let busy = self.busy();
        if !busy && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.page != Page::Projects || !self.search.is_empty() {
                self.page = Page::Projects;
                self.search.clear();
            } else if self.returning {
                action = Some(Action::Workspace)
            }
        }
        egui::SidePanel::left("launch-rail")
            .exact_width(if small { 66. } else { 206. })
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(RAIL)
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(
                    vec2(ui.available_width(), if slim { 32. } else { 54. }),
                    Sense::hover(),
                );
                let at = pos2(r.left() + 21., r.center().y);
                icons::logo_scaled(ui.painter(), at, 1.15, 1.);
                if !small {
                    ui.painter().text(
                        at + vec2(24., -1.),
                        Align2::LEFT_CENTER,
                        "Luma",
                        bold(23.),
                        TEXT,
                    );
                    ui.painter().text(
                        at + vec2(93., 0.),
                        Align2::LEFT_CENTER,
                        "Editor",
                        FontId::proportional(16.),
                        MUTED,
                    );
                }
                ui.add_space(if slim { 6. } else { 23. });
                ui.add_enabled_ui(!busy, |ui| {
                    for (page, name) in [
                        (Page::Projects, l.t("Projeler", "Projects")),
                        (Page::Create, l.t("Yeni proje", "New project")),
                        (Page::Scenes, l.t("Hazır sahneler", "Sample scenes")),
                    ] {
                        if button_side(ui, page, name, self.page == page, small).clicked() {
                            if page == Page::Create {
                                self.new_project()
                            } else {
                                self.page = page;
                                self.search.clear();
                                self.output = Output::default();
                            }
                        }
                    }
                });
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    if !small {
                        ui.add_space(5.);
                        ui.horizontal(|ui| {
                            ui.add_space(9.);
                            note(ui, format!("v{}", env!("CARGO_PKG_VERSION")));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if choice(ui, "EN", l == Lang::En) {
                                    *lang = Lang::En
                                }
                                if choice(ui, "TR", l == Lang::Tr) {
                                    *lang = Lang::Tr
                                }
                            });
                        });
                    } else if button(ui, if l == Lang::Tr { "EN" } else { "TR" }, false).clicked() {
                        *lang = if l == Lang::Tr { Lang::En } else { Lang::Tr };
                    }
                    ui.add_space(5.);
                    if button_side(
                        ui,
                        Page::Settings,
                        l.t("Ayarlar", "Settings"),
                        self.page == Page::Settings,
                        small,
                    )
                    .clicked()
                        && !busy
                    {
                        self.page = Page::Settings;
                        self.output = Output::default();
                    }
                    if self.returning
                        && !busy
                        && !slim
                        && wide(
                            ui,
                            if small {
                                "Esc"
                            } else {
                                l.t("Sahneye dön", "Back to scene")
                            },
                            false,
                        )
                        .clicked()
                    {
                        action = Some(Action::Workspace);
                    }
                });
            });
        let margin = if small { 18 } else { 32 };
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .inner_margin(Margin::symmetric(margin, if slim { 12 } else { 27 })),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(9., 7.);
                ui.spacing_mut().button_padding = vec2(13., 6.);
                ui.horizontal(|ui| {
                    title(
                        ui,
                        match self.page {
                            Page::Projects => l.t("Projeler", "Projects"),
                            Page::Scenes => l.t("Hazır sahneler", "Sample scenes"),
                            Page::Create => l.t("Yeni proje", "New project"),
                            Page::Settings => l.t("Ayarlar", "Settings"),
                        },
                        if small { 22. } else { 28. },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            if self.page != Page::Create
                                && button(ui, l.t("+  Yeni proje", "+  New project"), true)
                                    .clicked()
                            {
                                self.new_project()
                            }
                            if button(ui, l.t("Proje aç…", "Open project…"), false).clicked() {
                                self.choose(l)
                            }
                        });
                    });
                });
                ui.add_space(if slim { 3. } else { 11. });
                ui.separator();
                ui.add_space(6.);
                if self.catalog.conflict {
                    ui.colored_label(
                        WARM,
                        l.t(
                            "Son projeler listesi değişti. Diskteki kayıt korunuyor.",
                            "Recents changed elsewhere. The saved list is unchanged.",
                        ),
                    );
                }
                if let Some(job) = &mut self.job {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!(
                            "{}  ·  {:.0} s",
                            match job.task {
                                Task::Create => l.t("Proje oluşturuluyor", "Creating project"),
                                Task::Run => l.t("Oyun oturumu", "Game session"),
                                Task::Diagnose => l.t("Tanı çalışıyor", "Running diagnostics"),
                                Task::Package => l.t("Paket hazırlanıyor", "Building package"),
                                Task::Doctor => l.t("Araçlar denetleniyor", "Checking tools"),
                                Task::Install =>
                                    l.t("Bağımlılıklar kuruluyor", "Installing dependencies"),
                            },
                            job.started.elapsed().as_secs_f32()
                        ));
                        if job.cancelled.is_none()
                            && button(ui, l.t("Durdur", "Stop"), false).clicked()
                        {
                            job.cancel();
                        }
                        if let Some(url) = &self.output.url
                            && ui.link(url).clicked()
                        {
                            open(url, false)
                        }
                    });
                }
                if let Some((ok, s)) = &self.output.result {
                    ui.colored_label(if *ok { GREEN } else { ERROR }, s);
                }
                ScrollArea::vertical()
                    .id_salt(("launch", self.page as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.page {
                            Page::Projects if self.catalog.items.is_empty() => {
                                self.welcome(ui, l, &mut action)
                            }
                            Page::Projects => self.projects(ui, l, supported),
                            Page::Scenes => {
                                ui.add_enabled_ui(!busy, |ui| self.scenes(ui, l, &mut action));
                            }
                            Page::Create => self.create(ui, l),
                            Page::Settings => self.settings(ui, l),
                        }
                        if !self.output.lines.is_empty() {
                            divider(ui);
                            title(ui, l.t("İşlem günlüğü", "Activity log"), 14.);
                            Frame::new()
                                .fill(RAIL)
                                .inner_margin(12)
                                .corner_radius(6)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ScrollArea::vertical()
                                        .id_salt("console")
                                        .stick_to_bottom(true)
                                        .max_height(145.)
                                        .show(ui, |ui| {
                                            for line in &self.output.lines {
                                                ui.label(
                                                    Text::new(line)
                                                        .monospace()
                                                        .size(12.)
                                                        .color(MUTED),
                                                );
                                            }
                                        });
                                });
                        }
                    });
            });
        action
    }

    fn tile(
        &mut self,
        ui: &mut Ui,
        key: &'static str,
        bytes: &'static [u8],
        w: f32,
        caption: (&str, Option<&str>, bool),
        selected: bool,
    ) -> Response {
        let (label, subtitle, compact) = caption;
        let h = if compact { 48. } else { w * 0.5625 };
        let (r, resp) = ui.allocate_exact_size(
            vec2(
                w,
                h + if compact {
                    0.
                } else if subtitle.is_some() {
                    68.
                } else {
                    42.
                },
            ),
            Sense::click(),
        );
        if !ui.is_rect_visible(r) {
            return resp;
        }
        let p = ui.painter();
        let tex = self.textures.entry(key).or_insert_with(|| {
            let image = image::load_from_memory(bytes)
                .expect("Built-in project preview")
                .into_rgba8();
            ui.ctx().load_texture(
                key,
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    &image,
                ),
                egui::TextureOptions::LINEAR,
            )
        });
        p.rect_filled(
            r,
            8,
            if selected {
                SELECTED
            } else if resp.hovered() {
                HOVER
            } else {
                PANEL
            },
        );
        let thumb = (w * 0.34).clamp(35., 52.);
        let area = Rect::from_min_size(r.min, vec2(if compact { thumb } else { w }, h));
        let uv = if !compact
            && matches!(
                key,
                "lamp" | "shore" | "island" | "rooms" | "studio" | "circuit"
            ) {
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))
        } else {
            crop(tex.size(), area)
        };
        egui::Image::new((tex.id(), area.size()))
            .uv(uv)
            .corner_radius(egui::CornerRadius {
                nw: 7,
                ne: if compact { 0 } else { 7 },
                sw: if compact { 7 } else { 0 },
                se: 0,
            })
            .paint_at(ui, area);
        if selected || resp.hovered() || resp.has_focus() {
            p.rect_stroke(
                r,
                7,
                Stroke::new(if selected { 2. } else { 1. }, ACCENT),
                StrokeKind::Outside,
            );
        }
        let p = p.with_clip_rect(r.shrink(4.).intersect(p.clip_rect()));
        let label = if compact && w < 150. {
            label.replacen(' ', "\n", 1)
        } else {
            label.to_owned()
        };
        let text = if compact {
            area.right_center() + vec2(7., 0.)
        } else {
            area.left_bottom() + vec2(if w < 115. { 7. } else { 11. }, 21.)
        };
        p.text(
            text,
            Align2::LEFT_CENTER,
            label,
            bold(if compact || w < 115. {
                12.
            } else if w > 225. {
                16.
            } else {
                13.
            }),
            TEXT,
        );
        if let Some(sub) = subtitle {
            p.text(
                text + vec2(0., 22.),
                Align2::LEFT_CENTER,
                sub,
                FontId::proportional(if w > 225. { 13. } else { 11. }),
                MUTED,
            );
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn templates(&mut self, ui: &mut Ui, l: Lang, choose: bool) {
        // At 640 pt all nine choices fit in two short rows without hiding
        // the language or folder controls below the fold.
        let available = ui.available_width();
        let compact = available < 984.;
        let columns = if !compact {
            Template::ALL.len()
        } else if available >= 510. {
            5
        } else if available >= 358. {
            3
        } else {
            2
        };
        let gap = if compact { 8. } else { 12. };
        for group in Template::ALL.chunks(columns) {
            let n = if columns == 5 { group.len() } else { columns };
            let width = ((available - gap * (n - 1) as f32) / n as f32).floor();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &t in group {
                    if self
                        .tile(
                            ui,
                            t.key(),
                            t.image(),
                            width,
                            (
                                t.name(l),
                                (!compact && width >= 236.).then_some(t.about(l)),
                                compact,
                            ),
                            choose && self.template == t,
                        )
                        .on_hover_text(t.about(l))
                        .clicked()
                    {
                        self.create_form(t);
                    }
                }
            });
        }
    }

    fn sample(&mut self, ui: &mut Ui, l: Lang, i: usize, w: f32, action: &mut Option<Action>) {
        let (tr, en, bytes) = content::SCENES[i];
        if self
            .tile(ui, en, bytes, w, (l.t(tr, en), None, false), false)
            .clicked()
        {
            *action = Some(Action::Select(i))
        }
    }

    fn open_sample(&mut self, response: Response, t: Template, l: Lang) {
        if response
            .on_hover_ui(|ui| {
                ui.label(t.about(l));
                ui.label(l.t(
                    "İlk açılışta bir kopya oluşturulur. Sonraki açılışta kendi sahnen yüklenir.",
                    "Creates a local copy once, then opens your saved scene.",
                ));
                ui.weak(self.samples.join(t.name(Lang::En)).display().to_string());
            })
            .clicked()
            && let Err(e) = self.sample_project(t, l)
        {
            self.fail(e);
        }
    }

    // Opening a saved sample and creating a project from its template are
    // separate actions. Keep the same entry points on first and later visits.
    fn quick_scenes(&mut self, ui: &mut Ui, l: Lang) {
        ui.add_space(12.);
        ui.horizontal(|ui| {
            title(ui, l.t("Hazır sahneler", "Sample scenes"), 18.);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.link(l.t("Tümünü gör", "View all")).clicked() {
                    self.search.clear();
                    self.page = Page::Scenes;
                }
            });
        });
        ui.add_space(4.);
        let n = if ui.available_width() >= 840. {
            5
        } else if ui.available_width() >= 510. {
            3
        } else {
            2
        };
        let gap = if n == 5 { 14. } else { 8. };
        let w = ((ui.available_width() - gap * (n - 1) as f32) / n as f32).floor();
        for row in Template::EDITABLE.chunks(n) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &t in row {
                    let (r, resp) = ui.allocate_exact_size(vec2(w, 34.), Sense::click());
                    resp.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t.name(l))
                    });
                    let p = ui.painter_at(r);
                    let hot = resp.hovered() || resp.has_focus();
                    p.rect_filled(r, 6, if hot { SELECTED } else { PANEL });
                    icons::tab(
                        &p,
                        r.left_center() + vec2(19., 0.),
                        crate::editor::dock::Tab::Content,
                        ACCENT,
                    );
                    p.text(
                        r.left_center() + vec2(36., 0.),
                        Align2::LEFT_CENTER,
                        t.name(l),
                        bold(13.),
                        TEXT,
                    );
                    icons::draw(
                        &p,
                        r.right_center() - vec2(16., 0.),
                        icons::Icon::Next,
                        if hot { ACCENT } else { MUTED },
                    );
                    self.open_sample(resp.on_hover_cursor(egui::CursorIcon::PointingHand), t, l);
                }
            });
        }
        ui.add_space(4.);
    }

    fn welcome(&mut self, ui: &mut Ui, l: Lang, action: &mut Option<Action>) {
        title(ui, l.t("Bir şablonla başla", "Start with a template"), 18.);
        note(
            ui,
            l.t(
                "Veya Game.json içeren bir klasörü bu pencereye bırak.",
                "Or drop a folder containing Game.json into this window.",
            ),
        );
        ui.add_space(5.);
        self.templates(ui, l, false);
        ui.add_enabled_ui(!self.busy(), |ui| self.quick_scenes(ui, l));
        let count = if ui.available_width() > 840. {
            4
        } else if ui.available_width() > 620. {
            3
        } else {
            2
        };
        let w = ((ui.available_width() - 14. * (count - 1) as f32) / count as f32).floor();
        let rows = if ui.available_height() > 2. * (w * 0.5625 + 42.) + 13. {
            2
        } else {
            1
        };
        for row in [[FEATURED, 22, 24, 15], [1, 10, 17, 19]].iter().take(rows) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.;
                for &i in row.iter().take(count) {
                    self.sample(ui, l, i, w, action)
                }
            });
        }
    }

    fn scenes(&mut self, ui: &mut Ui, l: Lang, action: &mut Option<Action>) {
        ui.add_sized(
            [ui.available_width().min(360.), 32.],
            TextEdit::singleline(&mut self.search)
                .hint_text(l.t("Sahne ara", "Search scenes"))
                .margin(Margin::same(9)),
        );
        ui.add_space(7.);
        let cols = (ui.available_width() / 230.).floor().clamp(2., 5.) as usize;
        let w = ((ui.available_width() - 14. * (cols - 1) as f32) / cols as f32).floor();
        let list: Vec<_> = std::iter::once(FEATURED)
            .chain((0..content::SCENES.len()).filter(|&i| i != FEATURED))
            .filter(|i| {
                let (tr, en, _) = content::SCENES[*i];
                matches_text(tr, &self.search) || matches_text(en, &self.search)
            })
            .collect();
        let projects = Template::EDITABLE
            .into_iter()
            .filter(|t| {
                matches_text(t.name(Lang::En), &self.search)
                    || matches_text(t.name(Lang::Tr), &self.search)
                    || matches_text(t.key(), &self.search)
                    || matches_text(t.about(l), &self.search)
                    || (*t == Template::Playground
                        && matches_text(
                            "Regent LX Kora 4×4 Vela GT kaza tavan cam çizik crash roof glass scrape",
                            &self.search,
                        ))
                    || (*t == Template::Circuit && matches_text("Kora 4×4 Vela GT", &self.search))
                    || (*t == Template::Pier
                        && matches_text("Vela GT Rıhtım Çizgi Baskı Line Print", &self.search))
            })
            .collect::<Vec<_>>();
        if !projects.is_empty() {
            title(ui, l.t("Düzenlenebilir projeler", "Editable projects"), 16.);
            note(ui,l.t("İlk açılışta yerel bir kopya oluşturulur. Sonraki açılışta kendi düzenlemelerin yüklenir.",
                "The first visit creates a local copy. Reopening it loads your edits."));
            // Show all five editable samples together on desktop. Keep the
            // engine scene grid below at its original thumbnail size.
            let cols = if ui.available_width() >= 940. {
                5
            } else {
                cols
            };
            let w = ((ui.available_width() - 14. * (cols - 1) as f32) / cols as f32).floor();
            for group in projects.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.;
                    for &t in group {
                        let resp =
                            self.tile(ui, t.key(), t.image(), w, (t.name(l), None, false), false);
                        self.open_sample(resp, t, l);
                    }
                });
            }
            ui.add_space(8.);
            if !list.is_empty() {
                title(ui, l.t("Motor sahneleri", "Engine scenes"), 16.);
            }
        }
        if list.is_empty() && projects.is_empty() {
            note(ui, l.t("Sahne bulunamadı.", "No matching scenes."));
        }
        for group in list.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.;
                for &i in group {
                    self.sample(ui, l, i, w, action)
                }
            });
            ui.add_space(5.);
        }
    }

    fn create(&mut self, ui: &mut Ui, l: Lang) {
        ui.add_enabled_ui(!self.busy(), |ui| {
            let compact = ui.ctx().screen_rect().height() < 500. && ui.available_width() >= 510.;
            self.templates(ui, l, true);
            ui.add_space(if compact { 2. } else { 12. });
            let label = if self.template == Template::Shore {
                l.t(
                    "Bu şablon TypeScript kullanır.",
                    "This template uses TypeScript.",
                )
            } else {
                l.t("Oyun dili", "Game language")
            };
            let inline_label = |ui: &mut Ui, text| {
                ui.scope(|ui| {
                    ui.set_min_width(105.);
                    title(ui, text, 14.);
                });
            };
            ui.horizontal_wrapped(|ui| {
                if compact && self.template != Template::Shore {
                    inline_label(ui, label);
                } else {
                    note(ui, label);
                }
                if choice(ui, "TypeScript", !self.rust) {
                    self.rust = false;
                }
                if self.template != Template::Shore && choice(ui, "Rust", self.rust) {
                    self.rust = true;
                }
            });
            let name_label = l.t("Proje adı", "Project name");
            let parent_label = l.t("Üst klasör", "Parent folder");
            let mut name = |ui: &mut Ui| {
                ui.add_sized(
                    [ui.available_width().min(530.), 36.],
                    TextEdit::singleline(&mut self.title)
                        .margin(egui::Margin::same(9))
                        .hint_text(l.t("Yeni oyunum", "My new game")),
                )
            };
            let mut parent = |ui: &mut Ui| {
                if button(ui, l.t("Klasör seç…", "Choose folder…"), false).clicked()
                    && let Some(dir) = folder(l.t("Burada oluştur", "Create here"), true)
                {
                    self.parent = dir;
                }
                path_label(ui, &self.parent);
            };
            let response = if compact {
                let field = ui
                    .horizontal(|ui| {
                        inline_label(ui, name_label);
                        name(ui)
                    })
                    .inner;
                ui.horizontal(|ui| {
                    inline_label(ui, parent_label);
                    parent(ui);
                });
                field
            } else {
                ui.add_space(8.);
                title(ui, name_label, 14.);
                let field = name(ui);
                title(ui, parent_label, 14.);
                ui.horizontal(parent);
                field
            };
            let ok = catalog::valid_name(&self.title);
            let destination = |ui: &mut Ui| {
                if ok {
                    path_label(ui, &self.parent.join(&self.title));
                } else {
                    note(
                        ui,
                        l.t(
                            "Harf, sayı, boşluk, alt çizgi veya tire kullanın.",
                            "Use letters, numbers, spaces, underscores or hyphens.",
                        ),
                    );
                }
            };
            let submit = |ui: &mut Ui| {
                ui.add_enabled_ui(ok, |ui| {
                    button(ui, l.t("Oluştur ve aç", "Create and open"), true)
                })
                .inner
                .clicked()
            };
            let clicked = if compact {
                ui.horizontal(|ui| {
                    let clicked = submit(ui);
                    destination(ui);
                    clicked
                })
                .inner
            } else {
                destination(ui);
                ui.add_space(8.);
                submit(ui)
            };
            if clicked
                || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && ok)
            {
                self.start(Task::Create, l);
            }
        });
    }

    fn projects(&mut self, ui: &mut Ui, l: Lang, supported: bool) {
        let width = ui.available_width();
        if width < 735. {
            // On small windows keep actions on screen even with many recents.
            let mut pick = None;
            ui.add_enabled_ui(!self.busy(), |ui| {
                egui::ComboBox::from_id_salt("compact-recents")
                    .width(ui.available_width())
                    .selected_text(l.t("Son projeler", "Recent projects"))
                    .show_ui(ui, |ui| {
                        for row in &self.catalog.items {
                            let p = &row.project;
                            let label = format!("{}  ·  {}", p.title, p.label());
                            if ui
                                .selectable_label(self.selected.as_ref() == Some(p), label)
                                .on_hover_text(p.path.display().to_string())
                                .clicked()
                            {
                                pick = Some(p.clone());
                            }
                        }
                    });
            });
            if let Some(p) = pick {
                self.select(p, false);
            }
            self.details(ui, l, supported);
            if self.output.lines.is_empty() {
                divider(ui);
                self.rows(ui, l, 220.);
            }
        } else {
            // horizontal_top starts with one line of height. Size the recent list
            // against the parent viewport and lay out the inspector vertically.
            let available = ui.available_height();
            ui.horizontal_top(|ui| {
                let log = if self.output.lines.is_empty() {
                    0.
                } else {
                    188.
                };
                let height = (available - log - 275.).clamp(310., 495.);
                let left = (width * 0.56).floor();
                ui.allocate_ui_with_layout(
                    vec2(left, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(left);
                        self.rows(ui, l, height - 65.);
                    },
                );
                ui.add_space(7.);
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(18)
                    .corner_radius(9)
                    .show(ui, |ui| {
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.set_width(ui.available_width());
                            self.details(ui, l, supported);
                        });
                    });
            });
        }
        if !self.output.previews.is_empty() {
            divider(ui);
            title(ui, l.t("Son tanı görüntüleri", "Diagnostic frames"), 15.);
            let w = ((ui.available_width() - 12.) / 2.).min(380.);
            ui.horizontal_top(|ui| {
                for frame in &mut self.output.previews {
                    frame.show(ui, l, w);
                }
            });
        }
        if !self.busy() && self.output.lines.is_empty() {
            self.quick_scenes(ui, l);
            ui.add_space(10.);
            title(ui, l.t("Bir şablonla başla", "Start with a template"), 17.);
            self.templates(ui, l, false);
        }
    }

    fn rows(&mut self, ui: &mut Ui, l: Lang, height: f32) {
        ui.horizontal(|ui| {
            title(ui, l.t("Son projeler", "Recent projects"), 17.);
            note(ui, self.catalog.items.len().to_string());
        });
        ui.add_sized(
            [ui.available_width(), 34.],
            TextEdit::singleline(&mut self.search)
                .hint_text(l.t("Ad veya klasör ara", "Search by name or folder"))
                .margin(Margin::same(9)),
        );
        ui.add_space(3.);
        let busy = self.busy();
        let mut pick = None;
        ScrollArea::vertical()
            .id_salt("recent-rows")
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let mut found = false;
                for row in &self.catalog.items {
                    let project = &row.project;
                    if !matches_text(&project.title, &self.search)
                        && !matches_text(&project.path.to_string_lossy(), &self.search)
                    {
                        continue;
                    }
                    found = true;
                    let selected = self.selected.as_ref() == Some(project);
                    let (r, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 70.), Sense::click());
                    let p = ui.painter();
                    if selected || (resp.hovered() && !busy) {
                        p.rect_filled(r, 6, if selected { SELECTED } else { PANEL });
                    }
                    let at = r.left_center() + vec2(31., 0.);
                    let rust = project.language == "rust";
                    let color = if rust { WARM } else { BLUE };
                    p.rect_filled(
                        Rect::from_center_size(at, Vec2::splat(38.)),
                        7,
                        color.gamma_multiply(0.16),
                    );
                    p.text(
                        at,
                        Align2::CENTER_CENTER,
                        if rust { "RS" } else { "TS" },
                        bold(15.),
                        color,
                    );
                    let text = at + vec2(32., -10.);
                    let p = p.with_clip_rect(
                        Rect::from_min_max(r.min, r.max - vec2(29., 0.)).intersect(p.clip_rect()),
                    );
                    p.text(text, Align2::LEFT_CENTER, &project.title, bold(15.), TEXT);
                    let path = project
                        .path
                        .strip_prefix(catalog::home())
                        .map(|p| format!("~/{}", p.display()))
                        .unwrap_or_else(|_| project.path.display().to_string());
                    p.text(
                        text + vec2(0., 23.),
                        Align2::LEFT_CENTER,
                        path,
                        FontId::proportional(12.5),
                        if selected {
                            Color::from_rgb(188, 208, 232)
                        } else {
                            MUTED
                        },
                    );
                    if row.pinned {
                        ui.painter().text(
                            r.right_center() - vec2(15., 0.),
                            Align2::CENTER_CENTER,
                            "•",
                            FontId::proportional(16.),
                            WARM,
                        );
                    }
                    let resp = resp.on_hover_text(project.path.display().to_string());
                    if !busy && !selected && resp.clicked() {
                        pick = Some(project.clone());
                    }
                }
                if !found {
                    note(ui, l.t("Eşleşen proje yok.", "No matching project."));
                }
            });
        if let Some(p) = pick {
            let search = std::mem::take(&mut self.search);
            self.select(p, false);
            self.search = search;
        }
        ui.add_space(7.);
        note(
            ui,
            l.t(
                "Açmak için oyun klasörünü buraya bırak.",
                "Drop a game folder here to open it.",
            ),
        );
    }

    fn details(&mut self, ui: &mut Ui, l: Lang, supported: bool) {
        let Some(p) = self.selected.clone() else {
            return;
        };
        let busy = self.busy();
        let availability = p.current(l);
        title(ui, &p.title, 21.);
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(if p.language == "rust" { WARM } else { BLUE }, p.label());
            note(ui, p.entry());
        });
        path_label(ui, &p.path);
        divider(ui);
        ui.add_enabled_ui(!busy, |ui| {
            if let Err(e) = availability {
                self.trusted = None;
                ui.colored_label(ERROR, e);
                if button(ui, l.t("Klasörü bul…", "Locate folder…"), false).clicked()
                    && let Some(path) = folder(l.t("Projeyi bul", "Locate project"), false)
                {
                    self.locate(&p, &path, l);
                }
            } else {
                if self.trusted() {
                    self.project_actions(ui, l, supported, &p);
                } else {
                    title(ui, l.t("Bu projeye güveniyor musun?", "Trust this project?"), 15.);
                    note(ui, l.t(
                        "Oyun, tanı ve Cargo betikleri Mac’inde kod çalıştırabilir. Yalnızca kaynağını bildiğin klasörlere güven.",
                        "Games, diagnostics and Cargo scripts may run code on your Mac. Only trust folders from known sources.",
                    ));
                    if wide(ui, l.t("Bu oturum için güven", "Trust for this session"), true).clicked() {
                        self.trusted = Some(p.clone());
                    }
                }
                ui.add_space(4.);
                ui.horizontal_wrapped(|ui| {
                    if button(ui,l.t("</>  Kod","</>  Code"),false).clicked(){ self.open_source(l,false); }
                    if button(ui,l.t("Girdiler","Input"),false).clicked(){self.open_mapping(l,false);}
                    if ui.link(l.t("Finder’da göster", "Show in Finder")).clicked() {
                        open(&p.path.to_string_lossy(), true);
                    }
                    if ui.link(l.t("Kaynak dosyası", "Source file")).clicked() {
                        open(&p.path.join(p.entry()).to_string_lossy(), true);
                    }
                });
            }
            divider(ui);
            ui.horizontal_wrapped(|ui| self.recent_actions(ui, l, &p));
        });
    }

    fn project_actions(&mut self, ui: &mut Ui, l: Lang, supported: bool, p: &Project) {
        use super::super::level::files;
        ui.add_enabled_ui(!self.busy(),|ui|{
            match files::list(&p.path){
                Ok(keys)=>{
                    ui.horizontal_wrapped(|ui|{
                        for key in &keys {
                            if button(ui,&format!("{}   /   {key}",l.t("Sahneyi düzenle","Edit scene")),true).clicked(){
                                self.open_scene=Some((p.path.clone(),key.clone()));
                            }
                        }
                        if button(ui,l.t("+ Yeni sahne","+ New scene"),false).clicked(){
                            self.create_scene=!self.create_scene;
                            if keys.iter().any(|k|k==&self.scene_name){self.scene_name.clear();}
                        }
                    });
                    if self.create_scene{
                        note(ui,l.t("scenes/ içine dosya ekler ve Game.json listesini günceller. Kodun aynı adla sahneyi yüklemesi gerekir.",
                            "Adds a file to scenes/ and updates Game.json. Load the same name in your code."));
                        ui.horizontal_wrapped(|ui|{
                            ui.add(TextEdit::singleline(&mut self.scene_name).desired_width(124.).hint_text("main"));
                            if button(ui,l.t("Oluştur ve aç","Create and open"),true).clicked(){
                                match files::create(&p.path,&self.scene_name){
                                    Ok(())=>{self.open_scene=Some((p.path.clone(),self.scene_name.clone()));self.create_scene=false;}
                                    Err(e)=>self.fail(e),
                                }
                            }
                        });
                    }
                }
                Err(message)=>{ui.colored_label(ERROR,message);}
            }
        });
        divider(ui);
        ui.horizontal_wrapped(|ui| {
            for (platform, name) in [
                (Platform::Metal, "Mac"),
                (Platform::Web, "WebGPU"),
                (Platform::Both, l.t("İkisi", "Both")),
            ] {
                if choice(ui, name, self.platform == platform) && self.platform != platform {
                    self.platform = platform;
                    self.frame_gen = false;
                }
            }
        });
        if self.platform == Platform::Metal {
            ui.add_enabled(
                supported,
                egui::Checkbox::new(
                    &mut self.frame_gen,
                    l.t("MetalFX ara kareleri", "MetalFX frame generation"),
                ),
            )
            .on_hover_text(l.t(
                "Yalnız bu Mac oyun oturumu. Pakete kaydedilmez.",
                "Mac play sessions only. Not saved in the package.",
            ));
            if !supported {
                note(
                    ui,
                    l.t(
                        "Bu Mac’te MetalFX kare üretimi yok.",
                        "Frame generation unavailable on this Mac.",
                    ),
                );
            }
        }
        if self.platform == Platform::Both {
            note(
                ui,
                l.t(
                    "Oynat Mac’te açılır. Tanı ve paket iki hedefte çalışır.",
                    "Play opens on Mac. Diagnostics and packaging use both targets.",
                ),
            );
        }
        let play = if self.platform == Platform::Web {
            l.t("WebGPU’da oynat", "Play in WebGPU")
        } else {
            l.t("Mac’te oynat", "Play on Mac")
        };
        if wide(ui, play, true).clicked() {
            self.start(Task::Run, l)
        }
        ui.horizontal_wrapped(|ui| {
            if button(ui, l.t("Tanı al", "Diagnose"), false).clicked() {
                self.start(Task::Diagnose, l)
            }
            if button(ui, l.t("Paketle", "Package"), false).clicked() {
                self.start(Task::Package, l)
            }
        });
        if p.language == "rust" {
            note(
                ui,
                l.t(
                    "Rust tanısı derlemeyi denetler.",
                    "Rust diagnostics check compilation.",
                ),
            );
        }
        for (desc, path) in &self.output.reports {
            if ui.link(format!("{desc}  ·  JSON")).clicked() {
                open(&path.to_string_lossy(), true);
            }
        }
        if p.path.join("dist").is_dir()
            && ui
                .link(l.t("Paket klasörünü göster", "Show packages"))
                .clicked()
        {
            open(&p.path.join("dist").to_string_lossy(), false);
        }
    }

    fn recent_actions(&mut self, ui: &mut Ui, l: Lang, p: &Project) {
        if let Some(row) = self.catalog.items.iter_mut().find(|r| &r.project == p) {
            let pin = if row.pinned {
                l.t("Sabitlemeyi kaldır", "Unpin")
            } else {
                l.t("Sabitle", "Pin")
            };
            if ui.button(pin).clicked() {
                row.pinned = !row.pinned;
                self.catalog.items.sort_by_key(|r| !r.pinned);
                self.catalog.save();
            }
        }
        if ui
            .button(l.t("Listeden çıkar", "Remove from list"))
            .on_hover_text(l.t("Dosyalar korunur", "Files stay on disk"))
            .clicked()
        {
            self.forget(p);
        }
    }

    fn settings(&mut self, ui: &mut Ui, l: Lang) {
        ui.add_enabled_ui(!self.busy(), |ui| {
            self.engine_settings(ui, l);
            divider(ui);
            self.tool_settings(ui, l);
            divider(ui);
            title(ui, l.t("Kılavuzlar", "Guides"), 18.);
            for (path, text) in [
                ("README.md", "README"),
                ("GUIDE.tr.md", "Türkçe"),
                ("roadmap/PROJECTS.md", "Game.json"),
            ] {
                if self.engine.join(path).is_file() && ui.link(text).clicked() {
                    open(&self.engine.join(path).to_string_lossy(), true);
                }
            }
        });
    }

    fn engine_settings(&mut self, ui: &mut Ui, l: Lang) {
        title(ui, l.t("Motor klasörü", "Engine directory"), 18.);
        if !self.engine.as_os_str().is_empty() {
            path_label(ui, &self.engine);
        }
        if let Err(e) = catalog::validate_engine(&self.engine, l) {
            ui.colored_label(WARM, e);
        }
        if button(ui, l.t("Başka motor seç…", "Choose another engine…"), false).clicked() {
            self.candidate = folder(l.t("Motor klasörünü seç", "Select engine folder"), false);
        }
        if let Some(path) = self.candidate.clone() {
            path_label(ui, &path);
            note(ui,l.t("Seçtiğin klasördeki Luma araçları kod çalıştırır. Bu seçim yalnız bu oturum içindir.",
                    "Tools from this folder can execute code. This choice lasts for this session."));
            ui.horizontal_wrapped(|ui| {
                if button(
                    ui,
                    l.t("Motora güven ve kullan", "Trust and use engine"),
                    true,
                )
                .clicked()
                {
                    match catalog::validate_engine(&path, l) {
                        Ok(()) => {
                            self.engine = path;
                            self.candidate = None;
                            self.trusted = None;
                            self.frame_gen = false;
                            self.output = Output::default();
                        }
                        Err(e) => self.fail(e),
                    }
                }
                if button(ui, l.t("Vazgeç", "Cancel"), false).clicked() {
                    self.candidate = None
                }
            });
        }
    }

    fn tool_settings(&mut self, ui: &mut Ui, l: Lang) {
        title(ui, l.t("Geliştirme araçları", "Developer tools"), 18.);
        note(ui,l.t("Oyun oluşturmak ve çalıştırmak için Node.js, npm ve Rust gerekir. WebGPU hedefi ayrıca wasm-bindgen kullanır.",
                "Creating and running games requires Node.js, npm and Rust. WebGPU also requires wasm-bindgen."));
        if button(ui, l.t("Kurulumu denetle", "Check setup"), false).clicked() {
            self.start(Task::Doctor, l)
        }
        if !self.engine.join("node_modules").exists()
            && self.engine.join("package-lock.json").is_file()
        {
            note(
                ui,
                l.t(
                    "Motorun kilitli npm bağımlılıklarını bu klasöre indir.",
                    "Download the engine’s locked npm dependencies to this folder.",
                ),
            );
            if button(
                ui,
                l.t("npm bağımlılıklarını kur", "Install npm dependencies"),
                false,
            )
            .clicked()
            {
                self.start(Task::Install, l)
            }
        }
    }
}

fn matches_text(text: &str, pattern: &str) -> bool {
    let normalize = |s: &str| s.replace(['İ', 'ı'], "i").to_lowercase();
    normalize(text).contains(&normalize(pattern.trim()))
}
