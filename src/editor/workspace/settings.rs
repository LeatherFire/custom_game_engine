use super::*;
use egui::{
    Align, Align2, Color32, FontId, Frame, Layout as Flow, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, Ui, UiBuilder, pos2, vec2,
};

fn folded(s: &str) -> String {
    s.replace(['İ', 'ı'], "i")
        .to_lowercase()
        .replace('ş', "s")
        .replace('ğ', "g")
        .replace('ü', "u")
        .replace('ö', "o")
        .replace('ç', "c")
}

fn matches(query: &str, text: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let text = folded(text);
    query.split_whitespace().all(|word| text.contains(word))
}

fn row(ui: &mut Ui, label: &str, tip: &str, control: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(width, 36.), Sense::hover());
    let p = ui.painter();
    p.hline(r.x_range(), r.bottom(), (1., Color32::from_white_alpha(13)));
    let split = r.left() + width * 0.54;
    let left = Rect::from_min_max(r.left_top(), pos2(split - 6., r.bottom()));
    p.with_clip_rect(left.intersect(ui.clip_rect())).text(
        left.left_center(),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.75),
        TEXT,
    );
    let tip = if tip.is_empty() {
        label.to_owned()
    } else {
        format!("{label}\n{tip}")
    };
    ui.interact(left, ui.id().with(("info", label)), Sense::hover())
        .on_hover_text(tip);
    let mut right = ui.new_child(
        UiBuilder::new()
            .id_salt(label)
            .max_rect(Rect::from_min_max(pos2(split, r.top()), r.right_bottom()))
            .layout(Flow::right_to_left(Align::Center)),
    );
    right.style_mut().spacing.interact_size.y = 24.;
    control(&mut right);
}
fn toggle(ui: &mut Ui, active: &mut bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(33., 19.), Sense::click());
    if response.clicked() {
        *active = !*active;
    }
    let color = if *active {
        Color32::from_rgb(50, 123, 204)
    } else {
        HOVER
    };
    ui.painter().rect(
        rect,
        10,
        color,
        Stroke::new(
            1.,
            if response.hovered() || response.has_focus() {
                BLUE
            } else {
                LINE
            },
        ),
        StrokeKind::Inside,
    );
    let pos = pos2(
        if *active {
            rect.right() - 9.5
        } else {
            rect.left() + 9.5
        },
        rect.center().y,
    );
    ui.painter()
        .circle_filled(pos, 6.5, if *active { Color32::WHITE } else { MUTED });
    response.clicked()
}

fn number<T: egui::emath::Numeric>(
    ui: &mut Ui,
    n: &mut T,
    range: std::ops::RangeInclusive<T>,
    speed: f64,
    suffix: &str,
) -> bool {
    ui.add_sized(
        vec2(100., 24.),
        egui::DragValue::new(n)
            .range(range)
            .clamp_existing_to_range(false)
            .speed(speed)
            .max_decimals(if T::INTEGRAL { 0 } else { 4 })
            .suffix(suffix)
            .update_while_editing(false)
            .custom_parser(|t| {
                let clean = t
                    .trim()
                    .trim_end_matches(['m', '°', '%', '×'])
                    .trim()
                    .replace(',', ".")
                    .replace('−', "-");
                clean.parse::<f64>().ok().filter(|v| v.is_finite())
            }),
    )
    .changed()
}
fn heading(ui: &mut Ui, label: &str) {
    ui.add_space(12.);
    ui.label(RichText::new(label).font(bold(14.5)).color(BLUE));
    ui.add_space(3.);
}
fn nav_icon(p: &egui::Painter, c: Pos2, page: Page, col: Color32) {
    let s = Stroke::new(1.35, col);
    let rect = |x: f32, y: f32, w: f32, h: f32| {
        p.rect_stroke(
            Rect::from_center_size(c + vec2(x, y), vec2(w, h)),
            1.5,
            s,
            StrokeKind::Middle,
        );
    };
    let line = |x: f32, y: f32, u: f32, v: f32| {
        p.line_segment([c + vec2(x, y), c + vec2(u, v)], s);
    };
    match page {
        Page::Camera => {
            rect(0., 0., 16., 11.);
            p.circle_stroke(c, 3., s);
            line(-3., -8., 3., -8.);
        }
        Page::Snap => {
            for d in [-6., 0., 6.] {
                line(-7., d, 7., d);
                line(d, -7., d, 7.)
            }
        }
        Page::Guides => {
            rect(0., 0., 16., 12.);
            line(-3., 0., 3., 0.);
            line(0., -3., 0., 3.);
        }
        Page::Quality => {
            p.circle_stroke(c, 3.5, s);
            for i in 0..8 {
                let a = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([c + a * 5.5, c + a * 8.], s);
            }
        }
        Page::Layout => {
            rect(0., 0., 16., 13.);
            line(2., -6., 2., 6.);
            line(-8., 2., 2., 2.);
        }
        Page::Keys => {
            rect(0., 0., 17., 11.);
            for i in -2..=2 {
                p.circle_filled(c + vec2(i as f32 * 3., -2.), 0.8, col);
            }
            line(-4., 2., 4., 2.);
        }
    }
}
fn small_note(ui: &mut Ui, text: &str) {
    ui.add_space(5.);
    ui.label(RichText::new(text).size(11.8).color(MUTED));
}

impl Panel {
    pub(in crate::editor) fn settings_dialog(
        &mut self,
        ctx: &egui::Context,
        s: State,
    ) -> Option<Action> {
        let mut action = None;
        let mut close = false;
        let l = self.layout.lang;
        let width = (ctx.screen_rect().width() - 48.).clamp(430., 814.);
        let height = (ctx.screen_rect().height() - 50.).clamp(270., 574.);
        let narrow = width < 680.;
        let id = "workspace-settings".into();
        let response = egui::Modal::new(id)
            .area(egui::Modal::default_area(id).fade_in(false))
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .corner_radius(10)
                    .stroke((1., LINE))
                    .shadow(ctx.style().visuals.window_shadow),
            )
            .backdrop_color(Color32::from_black_alpha(112))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(5., 0.);
                let (r, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let p = ui.painter().clone();
                let nav = if narrow { 132. } else { 181. };
                let top = r.top() + 56.;
                let foot = r.bottom() - 49.;
                let left = r.left() + nav;
                p.rect_filled(
                    Rect::from_min_max(pos2(r.left(), top), pos2(left, foot)),
                    0,
                    FIELD,
                );
                p.hline(r.x_range(), top, (1., LINE));
                p.hline(r.x_range(), foot, (1., LINE));
                p.vline(left, top..=foot, (1., LINE));
                super::super::icons::logo(&p, r.min + vec2(25., 28.));
                p.text(
                    r.min + vec2(46., 28.),
                    Align2::LEFT_CENTER,
                    l.t("Editör ayarları", "Editor settings"),
                    bold(17.),
                    TEXT,
                );
                let mut lookup =
                    ui.new_child(UiBuilder::new().id_salt("search-workspace").max_rect(
                        Rect::from_min_size(
                            pos2(r.right() - width * 0.47 - 19., r.top() + 14.),
                            vec2(width * 0.47, 28.),
                        ),
                    ));
                let edit = lookup.add_sized(
                    [width * 0.47, 28.],
                    TextEdit::singleline(&mut self.space.find)
                        .margin(egui::Margin::symmetric(10, 6))
                        .hint_text(l.t("Ayar veya kısayol ara", "Find a setting or shortcut")),
                );
                if std::mem::take(&mut self.space.focus) {
                    edit.request_focus()
                }
                let mut sidebar = ui.new_child(UiBuilder::new().id_salt("settings-nav").max_rect(
                    Rect::from_min_max(pos2(r.left() + 8., top + 8.), pos2(left - 8., foot - 6.)),
                ));
                ScrollArea::vertical()
                    .id_salt("categories")
                    .show(&mut sidebar, |ui| {
                        for page in Page::ALL {
                            let (b, res) = ui.allocate_exact_size(
                                vec2(nav - 16., if height < 400. { 27. } else { 36. }),
                                Sense::click(),
                            );
                            let active =
                                page == self.space.page && self.space.find.trim().is_empty();
                            if active || res.hovered() || res.has_focus() {
                                ui.painter().rect_filled(
                                    b,
                                    5,
                                    if active {
                                        Color32::from_rgb(33, 59, 88)
                                    } else {
                                        HOVER
                                    },
                                );
                            }
                            let col = if active {
                                BLUE
                            } else if res.hovered() {
                                TEXT
                            } else {
                                MUTED
                            };
                            nav_icon(ui.painter(), b.left_center() + vec2(16., 0.), page, col);
                            ui.painter().text(
                                b.left_center() + vec2(34., 0.),
                                Align2::LEFT_CENTER,
                                page.title(l),
                                bold(12.5),
                                if active { TEXT } else { col },
                            );
                            if res.clicked() {
                                self.space.show(page)
                            }
                            ui.add_space(2.);
                        }
                    });
                let query = folded(self.space.find.trim());
                let body = Rect::from_min_max(
                    pos2(left + 19., top + 2.),
                    pos2(r.right() - 13., foot - 6.),
                );
                let mut main =
                    ui.new_child(UiBuilder::new().id_salt("settings-body").max_rect(body));
                main.set_clip_rect(body);
                let mut available = 0;
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .id_salt(("results", self.space.page as usize, &query))
                    .show(&mut main, |ui| {
                        ui.set_width((body.width() - 10.).min(ui.available_width()));
                        ui.spacing_mut().item_spacing = vec2(5., 0.);
                        for page in Page::ALL {
                            if query.is_empty() && page != self.space.page {
                                continue;
                            }
                            ui.push_id(page as usize, |ui| {
                                available += self.page(ui, s, page, &query, &mut action);
                            });
                        }
                        if available == 0 {
                            ui.add_space(30.);
                            ui.label(
                                RichText::new(l.t("Eşleşen ayar yok", "No matching settings"))
                                    .font(bold(15.)),
                            );
                            small_note(
                                ui,
                                l.t(
                                    "Kamera, sis veya ızgara gibi bir terim dene.",
                                    "Try camera, fog or grid.",
                                ),
                            );
                        }
                        ui.add_space(10.);
                    });
                let mut bar = ui.new_child(
                    UiBuilder::new()
                        .id_salt("settings-actions")
                        .max_rect(Rect::from_min_max(
                            pos2(r.left() + 16., foot),
                            r.max - vec2(16., 0.),
                        ))
                        .layout(Flow::left_to_right(Align::Center)),
                );
                if bar
                    .button(l.t("Tercihleri sıfırla", "Reset preferences"))
                    .on_hover_text(l.t(
                        "Kayıtlı bakışları ve düzenleri korur",
                        "Keeps saved views and layouts",
                    ))
                    .clicked()
                {
                    self.space.prefs.reset_controls();
                }
                bar.add_space(8.);
                if !narrow {
                    bar.label(
                        RichText::new(l.t(
                            "Tercihler bu Mac’e kaydedilir",
                            "Preferences are saved on this Mac",
                        ))
                        .color(MUTED)
                        .size(11.5),
                    );
                }
                bar.with_layout(Flow::right_to_left(Align::Center), |ui| {
                    close = ui
                        .add_sized(
                            vec2(84., 28.),
                            egui::Button::new(
                                RichText::new(l.t("Bitti", "Done"))
                                    .color(Color32::WHITE)
                                    .font(bold(12.)),
                            )
                            .fill(Color32::from_rgb(32, 101, 180)),
                        )
                        .clicked();
                });
            });
        if response.should_close() || close {
            self.space.open = false;
            ctx.memory_mut(|m| m.stop_text_input());
        }
        action
    }

    fn page(
        &mut self,
        ui: &mut Ui,
        s: State,
        page: Page,
        q: &str,
        out: &mut Option<Action>,
    ) -> usize {
        let l = self.layout.lang;
        let mut count = 0;
        // Filter bilingual labels and their underlying concepts together.
        let mut show = |ui: &mut Ui, text: &str| {
            let yes = matches(
                q,
                &format!("{} {} {}", page.title(Lang::Tr), page.title(Lang::En), text),
            );
            if yes {
                if count == 0 {
                    heading(ui, page.title(l));
                }
                count += 1;
            }
            yes
        };
        macro_rules! setting {
            ($tr:literal,$en:literal,$tip:expr,$control:expr) => {
                if show(ui, concat!($tr, " ", $en)) {
                    row(ui, l.t($tr, $en), $tip, $control);
                }
            };
        }
        macro_rules! flag {
            ($tr:literal,$en:literal,$field:expr) => {
                setting!($tr, $en, "", |ui| {
                    toggle(ui, &mut $field);
                })
            };
        }
        let prefs = &mut self.space.prefs;
        match page {
            Page::Camera => {
                let mut recall = None;
                if self.tools.editing {
                    if let Some(mut camera) = self.space.camera {
                        let mut changed = false;
                        setting!(
                            "Dikey görüş açısı",
                            "Vertical field of view",
                            l.t("Objektif · derece", "Lens · degrees"),
                            |ui| {
                                changed |= number(ui, &mut camera.fov, 5.0..=120., 0.25, "°");
                            }
                        );
                        setting!(
                            "Hedef uzaklığı",
                            "Focus distance",
                            l.t("Bakış yönünü korur", "Keeps the view direction"),
                            |ui| {
                                let target = DVec3::from(camera.target);
                                let vector = DVec3::from(camera.eye) - target;
                                let mut d = vector.length();
                                if number(ui, &mut d, 0.15..=400., 0.025, " m") {
                                    camera.eye =
                                        (target + d * vector.normalize_or(DVec3::Z)).to_array();
                                    changed = true;
                                }
                            }
                        );
                        for (tr, en, v) in [
                            ("Kamera konumu", "Camera position", &mut camera.eye),
                            ("Bakış hedefi", "Look at target", &mut camera.target),
                        ] {
                            for (i, axis) in ["X", "Y", "Z"].iter().enumerate() {
                                if show(ui, &format!("{tr} {en} {axis}")) {
                                    row(
                                        ui,
                                        &format!("{} · {axis}", l.t(tr, en)),
                                        l.t("Dünya koordinatı", "World coordinate"),
                                        |ui| {
                                            changed |=
                                                number(ui, &mut v[i], -1e10..=1e10, 0.01, " m");
                                        },
                                    );
                                }
                            }
                        }
                        if changed {
                            self.space.next = Some((camera, true));
                        }
                        if show(ui, "Bakış yer imi konum kaydet view bookmarks save camera") {
                            let scene = scene_name(s.scene);
                            let records = prefs.bookmarks.get(scene).copied().unwrap_or_default();
                            for (i, entry) in records.into_iter().enumerate() {
                                let name = format!(
                                    "{} {}   {}",
                                    l.t("Bakış", "View"),
                                    i + 1,
                                    entry.map_or_else(
                                        || l.t("Boş", "Empty").to_string(),
                                        |v| format!("{:.0}°", v.fov)
                                    )
                                );
                                row(ui, &name, l.t("Bu sahneye özel", "Per scene"), |ui| {
                                    if ui.button(l.t("Kaydet", "Save")).clicked() {
                                        recall = Some((i, true))
                                    }
                                    if ui
                                        .add_enabled(
                                            entry.is_some(),
                                            egui::Button::new(l.t("Git", "Go")),
                                        )
                                        .clicked()
                                    {
                                        recall = Some((i, false))
                                    }
                                    if entry.is_some()
                                        && ui
                                            .small_button("×")
                                            .on_hover_text(l.t("Bakışı kaldır", "Remove view"))
                                            .clicked()
                                        && let Some(slots) = prefs.bookmarks.get_mut(scene)
                                    {
                                        slots[i] = None;
                                    }
                                });
                            }
                        }
                    }
                } else if q.is_empty() {
                    small_note(
                        ui,
                        l.t(
                            "Bakış ve objektif ayarları için oynatmayı durdur.",
                            "Stop playback to edit the lens and saved views.",
                        ),
                    );
                }
                setting!("Seçim çerçevesi payı", "Framing margin", "", |ui| {
                    number(ui, &mut prefs.framing, 1.0..=4., 0.01, " ×");
                });
                setting!("Dönüş hızı", "Orbit sensitivity", "", |ui| {
                    number(ui, &mut prefs.orbit, 0.05..=5., 0.02, " ×");
                });
                setting!(
                    "Kaydırma hızı",
                    "Pan sensitivity",
                    l.t("Sağ tuşla sürükle", "Drag with the right mouse button"),
                    |ui| {
                        number(ui, &mut prefs.pan, 0.05..=5., 0.02, " ×");
                    }
                );
                setting!("Yaklaşma hızı", "Zoom sensitivity", "", |ui| {
                    number(ui, &mut prefs.zoom, 0.05..=5., 0.02, " ×");
                });
                flag!(
                    "Dikey dönüşü ters çevir",
                    "Invert vertical orbit",
                    prefs.invert_y
                );
                flag!("Yaklaşmayı ters çevir", "Invert zoom", prefs.invert_zoom);
                if let Some((i, save)) = recall {
                    self.space.bookmark(s.scene, i, save, l);
                    if !save {
                        self.space.open = false;
                    }
                }
            }
            Page::Snap => {
                let snap = &mut prefs.snap;
                setting!(
                    "Taşıma adımı",
                    "Translation step",
                    l.t(
                        "Yerel veya dünya ekseninde metre",
                        "Metres along a local or world axis"
                    ),
                    |ui| {
                        toggle(ui, &mut snap.linear);
                        number(ui, &mut snap.meters, 0.001..=100., 0.005, " m");
                    }
                );
                setting!("Dönüş adımı", "Rotation step", "", |ui| {
                    toggle(ui, &mut snap.angular);
                    number(ui, &mut snap.degrees, 0.1..=180., 0.25, "°");
                });
                setting!(
                    "Ölçek adımı",
                    "Scale step",
                    l.t("İlk boyuta göre yüzde", "Percentage of the starting size"),
                    |ui| {
                        toggle(ui, &mut snap.scaling);
                        number(ui, &mut snap.percent, 0.1..=100., 0.5, "%");
                    }
                );
                setting!(
                    "Konumu ızgaraya hizala",
                    "Snap position to grid",
                    l.t(
                        "Üç dünya eksenini taşıma adımına yuvarla",
                        "Round all world coordinates to the move step"
                    ),
                    |ui| {
                        if ui
                            .add_enabled(
                                self.tools.selected.is_some()
                                    || self.tools.selected_light.is_some(),
                                egui::Button::new(l.t("Hizala  ⇧G", "Align  ⇧G")),
                            )
                            .clicked()
                        {
                            self.align(None);
                            self.space.open = false;
                        }
                    }
                );
                setting!("En yakın köşeleri birleştir","Join nearest corners",l.t(
                    "Seçimi, hedef nesnenin en yakın sınır kutusu köşesine taşı. Shift ile hedefe tıklamak da aynı işlemi yapar.",
                    "Translate the selection to the nearest bounding corner on another object. Or Shift-click that object."
                ),|ui|{
                    if ui.add_enabled(self.tools.selected.is_some(),egui::Button::new(l.t("Hedef seç", "Pick target"))).clicked(){
                        self.space.join=self.tools.selected.map(|(key,_)|key);
                        self.space.open=false;
                    }
                });
                if q.is_empty() {
                    small_note(ui,l.t("Adımlar tutamaçlara uygulanır. Sayı alanına girdiğin değer korunur. Seçimi tek adım kaydırmak için ⌥ ve yön tuşlarını kullan.",
                    "Steps apply to handles. Entered values stay exact. Use ⌥ and the arrow keys to nudge the selection."));
                }
            }
            Page::Guides => {
                flag!("Görünüm araçları", "Viewport toolbar", prefs.toolbar);
                flag!("Yön eksenleri", "Orientation axes", prefs.axes);
                flag!("Seçim sınırları", "Selection bounds", prefs.bounds);
                flag!("Işık işaretleri", "Light markers", prefs.light_markers);
                flag!(
                    "Seçili ışığın menzili",
                    "Selected light range",
                    prefs.light_radius
                );
                flag!("Kılavuz ızgarası", "Reference grid", prefs.grid);
                setting!("Izgara aralığı", "Grid spacing", "", |ui| {
                    number(ui, &mut prefs.grid_size, 0.01..=100., 0.01, " m");
                });
                setting!("Izgara yüksekliği", "Grid height", "", |ui| {
                    number(ui, &mut prefs.grid_y, -1e10..=1e10, 0.01, " m");
                });
                setting!(
                    "Kadraj oranı",
                    "Composition aspect ratio",
                    l.t("Kırpma önizlemesi", "Crop preview only"),
                    |ui| {
                        let names = [l.t("Serbest", "Free"), "16:9", "2.39:1", "4:3", "1:1"];
                        egui::ComboBox::from_id_salt("aspect")
                            .selected_text(names[prefs.ratio])
                            .show_ui(ui, |ui| {
                                for (i, label) in names.iter().enumerate() {
                                    ui.selectable_value(&mut prefs.ratio, i, *label);
                                }
                            });
                    }
                );
                flag!("Üçler çizgisi", "Rule of thirds", prefs.thirds);
                flag!("Güvenli alan", "Safe area", prefs.safety);
                flag!("Merkez işareti", "Center marker", prefs.reticle);
                setting!(
                    "Ondalık basamak",
                    "Decimal places",
                    l.t("Dönüşüm alanları", "Transform fields"),
                    |ui| {
                        number(ui, &mut prefs.precision, 1..=5, 0.05, "");
                    }
                );
                if q.is_empty() {
                    small_note(ui,l.t("Kılavuzlar sahnenin üzerine çizilir. Nesneler onları örtmez. Oyun paketine ve paylaşılan görüntüye girmezler.",
                    "Guides draw over geometry without depth testing. Game builds and shared captures exclude them."));
                }
            }
            Page::Quality => {
                setting!(
                    "Sürekli çizim",
                    "Continuous rendering",
                    l.t(
                        "Düzenlemede beklemeyi kapat",
                        "Disable standby while editing"
                    ),
                    |ui| {
                        toggle(ui, &mut prefs.continuous);
                    }
                );
                for key in OptionKey::ALL {
                    let (caption, k) = key.label(l);
                    if show(
                        ui,
                        &format!("{} {} {k}", key.label(Lang::En).0, key.label(Lang::Tr).0),
                    ) {
                        let enabled = key != OptionKey::FrameGen || s.frame_gen_supported;
                        let mut value = s.flags[key as usize];
                        row(
                            ui,
                            caption,
                            if enabled {
                                k
                            } else {
                                l.t("Bu aygıt desteklemiyor", "Unsupported on this device")
                            },
                            |ui| {
                                ui.add_enabled_ui(enabled, |ui| {
                                    ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                                        if toggle(ui, &mut value) {
                                            *out = Some(Action::Toggle(key))
                                        }
                                    });
                                });
                            },
                        );
                    }
                }
                if q.is_empty() {
                    small_note(ui,l.t("Sürekli çizim tercihi saklanır. Diğer anahtarlar bu oturuma aittir. Yeniden açıldığında Quality kullanılır.",
                    "Continuous rendering is saved. Other switches apply to this session. Reopening restores Quality."));
                }
            }
            Page::Layout => {
                if show(
                    ui,
                    "Şablon düzeni varsayılan yerleşim odak sahne preset workspace layout default inspect focus",
                ) {
                    for (i, name) in [
                        l.t("Standart", "Default"),
                        l.t("İki kenar", "Dual sidebars"),
                        l.t("Geniş görünüm", "Wide viewport"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        row(ui, name, "", |ui| {
                            if ui.button(l.t("Uygula", "Apply")).clicked() {
                                self.layout.preset(i);
                            }
                        });
                    }
                }
                if show(
                    ui,
                    "Kaydet geri yükle özel yerleşim save restore custom layout",
                ) {
                    for (i, slot) in prefs.layouts.iter_mut().enumerate() {
                        let name = format!(
                            "{} {}    {}",
                            l.t("Düzen", "Layout"),
                            i + 1,
                            if slot.is_some() {
                                l.t("Kayıtlı", "Saved")
                            } else {
                                l.t("Boş", "Empty")
                            }
                        );
                        row(ui, &name, "", |ui| {
                            if ui.button(l.t("Kaydet", "Save")).clicked() {
                                *slot = Some(self.layout.clone());
                            }
                            if ui
                                .add_enabled(
                                    slot.is_some(),
                                    egui::Button::new(l.t("Yükle", "Load")),
                                )
                                .clicked()
                                && let Some(layout) = slot
                            {
                                self.layout = layout.clone();
                                self.layout.lang = l;
                            }
                        });
                    }
                }
                flag!("Araç adları", "Toolbar labels", prefs.labels);
                if q.is_empty() {
                    small_note(ui,l.t("Sekmeyi sürükleyip sol, sağ veya alt kenara bırak. Düzeni geri yüklemek sahne kaydına dokunmaz.",
                    "Drag a tab to the left, right or bottom edge. Restoring layouts keeps scene edits intact."));
                }
            }
            Page::Keys => {
                for (tr, en, k) in [
                    ("Ayar ara", "Find setting", "⌘ K"),
                    ("Editör ayarları", "Editor settings", "⌘ ,"),
                    (
                        "Seç, taşı, döndür, ölçekle",
                        "Select, move, rotate, scale",
                        "Q W E R  /  ⇧ 1 – 4",
                    ),
                    ("Çerçeveyle seç", "Box select", "B"),
                    (
                        "Seçimi yalıt veya tümünü göster",
                        "Isolate or show all",
                        "I",
                    ),
                    (
                        "Çerçeveden veya yalıtımdan çık",
                        "Exit box or isolation",
                        "Esc",
                    ),
                    ("Seçime odaklan", "Frame selection", "F  /  ⇧ F"),
                    ("Dünya ve yerel", "World and local", "⇧ X"),
                    ("Izgaraya hizala", "Align to grid", "⇧ G"),
                    (
                        "Köşeleri birleştir",
                        "Join corners",
                        l.t("⇧ Tıkla", "⇧ Click"),
                    ),
                    ("X ve Z yönünde taşı", "Nudge X and Z", "⌥ ← → ↑ ↓"),
                    ("Y yönünde taşı", "Nudge Y", "⌥ Page Up / Down"),
                    ("Bakışı kaydet", "Store view", "⇧ ⌘ 1 – 4"),
                    ("Bakışa dön", "Recall view", "⌘ 1 – 4"),
                    ("Kamerayı sıfırla", "Reset camera", "K"),
                    ("Odak görünümü", "Focus viewport", "U"),
                    ("İçerik ara", "Find content", "⌘ F"),
                    ("Seçimi içerikte bul", "Show selection in Content", "⌘ B"),
                    ("Yeniden adlandır", "Rename selection", "F2"),
                    ("Çoğalt", "Duplicate", "⌘ D"),
                    ("Sil", "Delete", "⌘ ⌫"),
                    ("Geri al", "Undo", "⌘ Z"),
                    ("Yinele", "Redo", "⇧ ⌘ Z"),
                    ("Sahneyi kaydet", "Save scene", "⌘ S"),
                    ("Oynat veya durdur", "Play or stop", "⌘ Return"),
                    ("Proje merkezi", "Project center", "⇧ ⌘ P"),
                ] {
                    if show(ui, &format!("{tr} {en} {k}")) {
                        row(ui, l.t(tr, en), "", |ui| {
                            ui.label(RichText::new(k).color(BLUE).font(bold(12.)));
                        });
                    }
                }
            }
        }
        count
    }
}
