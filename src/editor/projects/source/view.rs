use super::*;
use crate::editor::{icons, theme::*};
use egui::{
    Align, Align2, Button, Color32 as Color, Context, FontId, Frame, Id, Key, Layout, Margin,
    Modifiers, Rect, RichText as Text, ScrollArea, TextEdit, Ui,
    text::{CCursor, CCursorRange},
    vec2,
};

const DESK: Color = Color::from_rgb(22, 25, 31);
const RAIL: Color = Color::from_rgb(28, 31, 38);
const ERROR: Color = Color::from_rgb(255, 156, 136);

fn button(ui: &mut Ui, label: &str, enabled: bool, primary: bool) -> bool {
    ui.add_enabled(
        enabled,
        Button::new(
            Text::new(label)
                .font(bold(12.5))
                .color(if primary { BG } else { TEXT }),
        )
        .min_size(vec2(0., 28.))
        .fill(if primary { GREEN } else { HOVER })
        .corner_radius(5),
    )
    .clicked()
}
fn name(s: &str) -> &str {
    s.rsplit('/').next().unwrap_or(s)
}
fn pressed(ctx: &Context, mods: Modifiers, key: Key) -> bool {
    ctx.input_mut(|i| i.consume_key(mods, key))
}

impl Workspace {
    pub(super) fn ui(&mut self, ctx: &Context, hub: &mut Hub, lang: &mut Lang) {
        let l = *lang;
        let busy = hub.busy();
        let compact = ctx.screen_rect().width() < 900.;
        if self.confirm.is_none() {
            if pressed(ctx, Modifiers::COMMAND, Key::S) {
                self.save = true;
            }
            if pressed(ctx, Modifiers::COMMAND, Key::F) {
                self.search = true;
                self.focus_find = true;
            }
            if pressed(ctx, Modifiers::COMMAND, Key::B) {
                self.show_files = !self.show_files;
            }
            if pressed(ctx, Modifiers::COMMAND, Key::W) && !busy {
                self.leave(Exit::Close(self.current), false);
            }
            if self.items.is_empty() && pressed(ctx, Modifiers::NONE, Key::Escape) {
                if self.search {
                    self.search = false;
                } else if self.creating {
                    self.creating = false;
                } else if !busy {
                    self.leave(
                        if self.return_to_scene {
                            Exit::Scene
                        } else {
                            Exit::Projects
                        },
                        false,
                    );
                }
            }
        }
        egui::TopBottomPanel::top("source-header")
          .frame(Frame::NONE.fill(BG).inner_margin(Margin::symmetric(12,7))).show(ctx,|ui|{
            ui.horizontal(|ui|{
                if !compact{
                    let (r,_)=ui.allocate_exact_size(vec2(26.,28.),egui::Sense::hover());
                    icons::logo(ui.painter(),r.center());
                }
                if self.return_to_scene && button(ui,l.t("‹ Sahne","‹ Scene"),!busy,false){self.leave(Exit::Scene,false);}
                if button(ui,l.t("Projeler","Projects"),!busy,false){self.leave(Exit::Projects,false);}
                ui.separator();
                ui.label(Text::new(l.t("</>  Kod","</>  Code")).font(bold(14.)).color(BLUE));
                if !compact{
                    ui.add_sized([ui.available_width().min(210.),26.],egui::Label::new(Text::new(&self.p.title).font(bold(14.))).truncate())
                        .on_hover_text(self.p.path.display().to_string());
                }
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if !self.sample {
                        if busy {
                            if button(ui,l.t("Durdur","Stop"),true,false){hub.cancel();}
                            ui.spinner();
                        }else {
                            if button(ui,l.t("▶  Çalıştır","▶  Run"),self.trusted,true){self.run=Some(Task::Run);}
                            egui::ComboBox::from_id_salt("source-platform").width(72.).selected_text(if hub.platform==Platform::Web{"WebGPU"}else{"Mac"})
                                .show_ui(ui,|ui|{
                                    ui.selectable_value(&mut hub.platform,Platform::Metal,"Mac");
                                    ui.selectable_value(&mut hub.platform,Platform::Web,"WebGPU");
                                });
                            if !compact && button(ui,l.t("Tanı al","Diagnose"),self.trusted,false){self.run=Some(Task::Diagnose);}
                        }
                        if button(ui,l.t("Kaydet","Save"),self.trusted&&self.dirty(),false){self.save=true;}
                    }
                    if !compact{
                        ui.separator();
                        if ui.selectable_label(l==Lang::En,"EN").clicked(){*lang=Lang::En;}
                        if ui.selectable_label(l==Lang::Tr,"TR").clicked(){*lang=Lang::Tr;}
                    }
                });
            });
            if !self.trusted && !self.sample{
                ui.horizontal_wrapped(|ui|{
                    ui.colored_label(WARM,l.t("Salt okunur","Read only"));
                    ui.small(l.t("Kod yazma, dil servisi ve çalıştırma yalnızca güvendiğin projelerde açılır.","Editing, language services and execution require a trusted project."));
                    if button(ui,l.t("Oturum için güven","Trust this session"),!busy,false){
                        match self.p.current(l){
                            Ok(()) if hub.selected.as_ref()==Some(&self.p)=>{hub.trusted=Some(self.p.clone());self.connect(l);}
                            Err(e)=>self.error=Some(e),_=>()
                        }
                    }
                });
            }
            if let Some(e)=self.error.clone(){
                ui.horizontal_wrapped(|ui|{
                    if ui.small_button("×").clicked(){self.error=None;}
                    ui.colored_label(ERROR,e);
                });
            }
        });
        let active = self.active();
        let position = Position::at(&active.text, active.cursor);
        let problem_count: usize = self.tabs.iter().map(|t| t.issues.len()).sum();
        egui::TopBottomPanel::bottom("source-status")
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(10, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.toggle_value(&mut self.show_files, l.t("Dosyalar", "Files"));
                    if !self.sample && !busy && ui.button(l.t("Girdiler", "Input")).clicked() {
                        hub.open_mapping(l, false);
                    }
                    if ui
                        .selectable_label(
                            self.show_problems && !self.console,
                            format!("{}  {}", l.t("Sorunlar", "Problems"), problem_count),
                        )
                        .clicked()
                    {
                        self.show_problems = !self.show_problems || self.console;
                        self.console = false;
                    }
                    if !self.sample
                        && ui
                            .selectable_label(self.console, l.t("Çıktı", "Output"))
                            .clicked()
                    {
                        self.console = !self.console;
                    }
                    if !compact && let Some(msg) = &self.message {
                        ui.colored_label(MUTED, msg);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(format!(
                            "{} {}   {} {}",
                            l.t("Satır", "Ln"),
                            position.line + 1,
                            l.t("Sütun", "Col"),
                            position.character + 1
                        ));
                        ui.separator();
                        if self.active().sdk() {
                            ui.colored_label(WARM, l.t("Salt okunur", "Read only"));
                        } else if let Some(service) = &self.service {
                            if self.request.is_some() || !service.ready {
                                ui.spinner();
                            }
                            ui.colored_label(
                                if service.ready { GREEN } else { WARM },
                                if self.p.language == "ts" {
                                    "TypeScript"
                                } else {
                                    "rust-analyzer"
                                },
                            );
                        } else if self.trusted
                            && ui.link(l.t("Yeniden bağlan", "Reconnect")).clicked()
                        {
                            self.connect(l);
                        }
                        if !compact {
                            ui.label("UTF-8");
                        }
                    });
                });
            });
        if self.show_files {
            egui::SidePanel::left("source-files")
                .default_width(if compact { 152. } else { 226. })
                .width_range(130. ..=370.)
                .frame(Frame::NONE.fill(RAIL).inner_margin(10))
                .show(ctx, |ui| self.tree(ui, l));
        }
        if self.console || (self.show_problems && problem_count > 0) {
            egui::TopBottomPanel::bottom("source-output")
                .resizable(true)
                .default_height(124.)
                .height_range(68. ..=ctx.screen_rect().height().max(300.) * 0.43)
                .frame(
                    Frame::NONE
                        .fill(RAIL)
                        .inner_margin(Margin::symmetric(12, 6)),
                )
                .show(ctx, |ui| {
                    if self.console {
                        ui.horizontal(|ui| {
                            ui.label(Text::new(l.t("Çıktı", "Output")).font(bold(13.)));
                            if let Some((ok, msg)) = &hub.output.result {
                                ui.colored_label(if *ok { GREEN } else { ERROR }, msg);
                            }
                            if let Some(url) = &hub.output.url
                                && ui.link(url).clicked()
                            {
                                super::super::open(url, false);
                            }
                        });
                        ScrollArea::both()
                            .stick_to_bottom(true)
                            .id_salt("code-logs")
                            .show(ui, |ui| {
                                for line in &hub.output.lines {
                                    ui.monospace(line);
                                }
                            });
                    } else {
                        let mut target = None;
                        ScrollArea::vertical().show(ui, |ui| {
                            for b in &self.tabs {
                                for issue in &b.issues {
                                    let at = issue.position;
                                    if ui
                                        .selectable_label(
                                            false,
                                            Text::new(format!(
                                                "{}  {}:{}   {}",
                                                b.file,
                                                at.line + 1,
                                                at.character + 1,
                                                issue.message
                                            ))
                                            .color(if issue.severity == 1 { ERROR } else { WARM }),
                                        )
                                        .clicked()
                                    {
                                        target = Some(Destination {
                                            file: b.file.clone(),
                                            position: at,
                                        });
                                    }
                                }
                            }
                        });
                        if let Some(target) = target {
                            self.go(target, true);
                        }
                    }
                });
        }
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(DESK))
            .show(ctx, |ui| {
                self.tabs_ui(ui, l, compact, busy);
                ui.separator();
                self.editor(ui, l);
            });
        if let Some(exit) = self.confirm {
            egui::Modal::new(Id::new("unsaved-code")).show(ctx, |ui| {
                ui.set_width(392.);
                ui.heading(l.t("Kod değişikliklerini kaydet?", "Save code changes?"));
                for b in &self.tabs {
                    if b.dirty() {
                        ui.monospace(&b.file);
                    }
                }
                if let Some(e) = &self.error {
                    ui.colored_label(ERROR, e);
                }
                ui.horizontal_wrapped(|ui| {
                    if button(ui, l.t("Vazgeç", "Cancel"), true, false) {
                        self.confirm = None;
                    }
                    if button(ui, l.t("Değişiklikleri at", "Discard changes"), true, false) {
                        self.leave(exit, true);
                    }
                    if button(ui, l.t("Kaydet", "Save"), true, true) && self.save_all(l) {
                        self.leave(exit, true);
                    }
                });
            });
        }
    }
    fn tree(&mut self, ui: &mut Ui, l: Lang) {
        ui.horizontal(|ui| {
            ui.label(Text::new(l.t("Dosyalar", "Files")).font(bold(14.)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.trusted {
                    if ui
                        .small_button("+")
                        .on_hover_text(l.t("Kaynak dosyası ekle", "Add source file"))
                        .clicked()
                    {
                        self.creating = !self.creating;
                    }
                    if ui
                        .small_button("↻")
                        .on_hover_text(l.t("Dosyaları tara", "Scan files"))
                        .clicked()
                    {
                        self.paths = sources(&self.p);
                    }
                }
            });
        });
        ui.add_space(6.);
        ui.add(
            TextEdit::singleline(&mut self.filter)
                .desired_width(f32::INFINITY)
                .hint_text(l.t("Dosya ara", "Filter files"))
                .margin(6),
        );
        if self.creating {
            let edit = ui.add(
                TextEdit::singleline(&mut self.file_name).hint_text(l.t("Yeni dosya", "New file")),
            );
            if (ui.small_button(l.t("Oluştur", "Create")).clicked()
                || edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                && let Err(e) = self.create(l)
            {
                self.error = Some(e);
            }
        }
        ui.add_space(10.);
        let find = self.filter.to_lowercase();
        let mut next = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt("source-tree")
            .show(ui, |ui| {
                let mut previous = String::new();
                for file in &self.paths {
                    if !file.to_lowercase().contains(&find) {
                        continue;
                    }
                    let folder = file.rsplit_once('/').unwrap().0;
                    if previous != folder {
                        ui.label(
                            Text::new(format!("⌄  {folder}"))
                                .color(MUTED)
                                .font(bold(12.)),
                        );
                        previous = folder.into();
                    }
                    let dirty = self.tabs.iter().any(|b| b.file == *file && b.dirty());
                    let selected = *file == self.active().file;
                    let (tag, color) = if file.ends_with(".ts") {
                        ("TS", BLUE)
                    } else {
                        ("RS", WARM)
                    };
                    let (r, a) = ui
                        .allocate_exact_size(vec2(ui.available_width(), 26.), egui::Sense::click());
                    let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(r));
                    if selected || a.hovered() {
                        p.rect_filled(
                            r,
                            4,
                            if selected {
                                Color::from_rgb(43, 63, 88)
                            } else {
                                HOVER
                            },
                        );
                    }
                    p.text(
                        r.left_center() + vec2(14., 0.),
                        Align2::LEFT_CENTER,
                        tag,
                        bold(10.),
                        color,
                    );
                    p.text(
                        r.left_center() + vec2(38., 0.),
                        Align2::LEFT_CENTER,
                        name(file),
                        FontId::proportional(13.),
                        TEXT,
                    );
                    if dirty {
                        p.circle_filled(r.right_center() - vec2(8., 0.), 3., WARM);
                    }
                    if a.on_hover_text(file).clicked() {
                        next = Some(file.clone());
                    }
                }
            });
        if let Some(file) = next
            && let Err(e) = self.file(&file)
        {
            self.error = Some(e);
        }
    }

    fn tabs_ui(&mut self, ui: &mut Ui, l: Lang, compact: bool, busy: bool) {
        let mut next = None;
        let mut close = None;
        Frame::NONE
            .fill(PANEL)
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ScrollArea::horizontal()
                    .id_salt("code-tabs")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, b) in self.tabs.iter().enumerate() {
                                let t = format!(
                                    "{}{}",
                                    name(&b.file),
                                    if b.dirty() { "  ●" } else { "" }
                                );
                                let r = ui.selectable_label(
                                    self.current == i,
                                    Text::new(t).font(bold(13.)).color(if b.dirty() {
                                        WARM
                                    } else {
                                        TEXT
                                    }),
                                );
                                if self.current == i {
                                    let mut underline = r.rect;
                                    underline.min.y = underline.max.y;
                                    underline.max.y += 2.;
                                    ui.painter().rect_filled(underline, 0, BLUE);
                                }
                                if r.on_hover_text(&b.file).clicked() {
                                    next = Some(i);
                                }
                                if ui
                                    .add_enabled(!busy, Button::new("×").frame(false))
                                    .clicked()
                                {
                                    close = Some(i);
                                }
                                ui.separator();
                            }
                        });
                    });
            });
        if let Some(i) = next {
            self.select(i);
        }
        if let Some(i) = close {
            self.leave(Exit::Close(i), false);
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_space(6.);
            if ui
                .add_enabled(!self.back.is_empty(), Button::new("←"))
                .clicked()
                && let Some(old) = self.back.pop()
            {
                self.go(old, false);
            }
            if ui
                .toggle_value(&mut self.search, l.t("Bul", "Find"))
                .on_hover_text("⌘F")
                .clicked()
                && self.search
            {
                self.focus_find = true;
            }
            if ui.small_button(l.t("Yenile", "Reload")).clicked() {
                self.leave(Exit::Reload, false);
            }
            if self.service.is_some() && !self.active().sdk() {
                if ui
                    .small_button(l.t("Tamamla", "Complete"))
                    .on_hover_text("⌘J")
                    .clicked()
                {
                    self.query("completion", l);
                }
                if ui
                    .small_button(l.t("Tanıma git", "Definition"))
                    .on_hover_text("F12")
                    .clicked()
                {
                    self.query("definition", l);
                }
            }
            if !compact {
                ui.separator();
                if ui.small_button("−").clicked() {
                    self.size = (self.size - 1.).max(10.);
                }
                ui.small(format!("{} pt", self.size));
                if ui.small_button("+").clicked() {
                    self.size = (self.size + 1.).min(24.);
                }
                ui.separator();
                ui.label(Text::new(&self.active().file).color(MUTED).size(12.));
            }
        });
        if self.search {
            ui.horizontal(|ui| {
                ui.add_space(6.);
                let search = ui.add(
                    TextEdit::singleline(&mut self.find)
                        .desired_width(160.)
                        .hint_text(l.t("Metin ara", "Search text")),
                );
                if std::mem::take(&mut self.focus_find) {
                    search.request_focus();
                }
                let prev = ui.small_button("↑").clicked();
                let next = ui.small_button("↓").clicked()
                    || search.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if ui.small_button("×").clicked() {
                    self.search = false;
                }
                if !self.find.is_empty() {
                    let b = self.active();
                    let cursor = byte(&b.text, b.cursor);
                    let found: Vec<_> = b.text.match_indices(&self.find).map(|(i, _)| i).collect();
                    ui.small(found.len().to_string());
                    if !found.is_empty() && (prev || next || search.changed()) {
                        let index = if prev {
                            found
                                .iter()
                                .rev()
                                .find(|&&p| p + self.find.len() < cursor)
                                .copied()
                                .unwrap_or(*found.last().unwrap())
                        } else if search.changed() {
                            found[0]
                        } else {
                            found
                                .iter()
                                .find(|&&p| p >= cursor)
                                .copied()
                                .unwrap_or(found[0])
                        };
                        let from = b.text[..index].chars().count();
                        self.reveal = Some((from, from + self.find.chars().count()));
                        if search.changed() {
                            self.focus_find = true;
                        }
                    }
                }
            });
        }
    }
    fn editor(&mut self, ui: &mut Ui, l: Lang) {
        let ctx = ui.ctx().clone();
        let modal = self.confirm.is_some();
        let b = self.active();
        let id = Id::new(("luma-code", &self.p.path, &b.file, b.epoch));
        let focused = ctx.memory(|m| m.has_focus(id));
        if !modal && !self.items.is_empty() {
            if pressed(&ctx, Modifiers::NONE, Key::ArrowDown) {
                self.selected = (self.selected + 1) % self.items.len();
            }
            if pressed(&ctx, Modifiers::NONE, Key::ArrowUp) {
                self.selected = (self.selected + self.items.len() - 1) % self.items.len();
            }
            if pressed(&ctx, Modifiers::NONE, Key::Escape) {
                self.items.clear();
            } else if pressed(&ctx, Modifiers::NONE, Key::Enter)
                || pressed(&ctx, Modifiers::NONE, Key::Tab)
            {
                self.accept(&self.items[self.selected].text.clone());
            }
        }
        if !modal && focused {
            if pressed(&ctx, Modifiers::COMMAND, Key::J)
                || pressed(&ctx, Modifiers::CTRL, Key::Space)
            {
                self.query("completion", l);
            }
            if pressed(&ctx, Modifiers::NONE, Key::F12) {
                self.query("definition", l);
            }
        }
        let b = &mut self.tabs[self.current];
        let read_only = !self.trusted || b.sdk();
        let rust = b.file.ends_with(".rs");
        let size = self.size;
        let jump = self.reveal.take();
        if let Some((first, last)) = jump {
            let mut state = TextEdit::load_state(&ctx, id).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::two(
                CCursor::new(first),
                CCursor::new(last),
            )));
            state.store(&ctx, id);
            if !self.focus_find && !modal {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        }
        let mut menu_at = ui.cursor().min;
        let mut changed = false;
        let mut clicked = false;
        let mut moved = false;
        let mut complete = false;
        let mut follow = false;
        let mut layout = |ui: &Ui, buffer: &dyn egui::TextBuffer, _width: f32| {
            let job = syntax::highlight(buffer.as_str(), size, rust);
            ui.fonts(|f| f.layout_job(job))
        };
        let width = ui.available_width();
        let gutter = (size * 4.).max(44.);
        ScrollArea::both()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(5.);
                ui.horizontal_top(|ui| {
                    ui.add_space(gutter);
                    let mut text = b.text.as_str();
                    let buffer: &mut dyn egui::TextBuffer =
                        if read_only { &mut text } else { &mut b.text };
                    let output = TextEdit::multiline(buffer)
                        .id(id)
                        .code_editor()
                        .frame(false)
                        .margin(0)
                        .desired_width((width - gutter - 32.).max(165.))
                        .desired_rows(10)
                        .font(FontId::monospace(size))
                        .layouter(&mut layout)
                        .show(ui);
                    let at = output.galley_pos;
                    let active = output
                        .cursor_range
                        .map_or(b.cursor, |range| range.primary.index);
                    moved = active != b.cursor;
                    b.cursor = active;
                    clicked = output.response.clicked();
                    follow = clicked && ui.input(|i| i.modifiers.command);
                    changed = output.response.changed();
                    if changed {
                        let prefix = &b.text[..byte(&b.text, b.cursor)];
                        complete = prefix.ends_with('.')
                            || (rust && prefix.ends_with("::"))
                            || !self.items.is_empty()
                                && prefix.ends_with(|c: char| c.is_alphanumeric() || c == '_');
                    }
                    let caret = output
                        .galley
                        .pos_from_cursor(CCursor::new(b.cursor))
                        .translate(at.to_vec2());
                    menu_at = caret.left_bottom() + vec2(1., 2.);
                    if jump.is_some() {
                        ui.scroll_to_rect_animation(
                            caret.expand(12.),
                            Some(Align::Center),
                            egui::style::ScrollAnimation::none(),
                        );
                    }
                    for (n, row) in output.galley.rows.iter().enumerate() {
                        let y = at.y + row.pos.y;
                        if y + size + 6. < ui.clip_rect().top() {
                            continue;
                        }
                        if y > ui.clip_rect().bottom() {
                            break;
                        }
                        let current = (caret.top() - y).abs() < 1.;
                        let problem = b.issues.iter().find(|e| e.position.line == n);
                        let x = at.x - 15.;
                        let color = if let Some(issue) = problem {
                            let tint = if issue.severity == 1 { ERROR } else { WARM };
                            ui.painter().circle_filled(
                                egui::pos2(x - gutter + 17., y + size * 0.55),
                                3.,
                                tint,
                            );
                            tint
                        } else if current {
                            BLUE
                        } else {
                            MUTED
                        };
                        if current && !read_only {
                            let r = Rect::from_min_size(
                                egui::pos2(at.x - 4., y),
                                vec2(width.max(output.galley.size().x), row.size.y),
                            );
                            ui.painter().rect_filled(
                                r,
                                0,
                                Color::from_rgba_unmultiplied(112, 156, 211, 16),
                            );
                        }
                        ui.painter().text(
                            egui::pos2(x, y + 1.),
                            Align2::RIGHT_TOP,
                            (n + 1).to_string(),
                            FontId::monospace(size - 1.),
                            color,
                        );
                    }
                });
            });
        if changed {
            self.changed();
            if complete {
                self.auto = Some(Instant::now() + Duration::from_millis(85));
            }
        } else if clicked || moved && jump.is_none() {
            self.items.clear();
            self.request = None;
            self.auto = None;
        }
        if follow {
            self.query("definition", l);
        }
        if !modal && !self.items.is_empty() {
            let mut choice = None;
            let bounds = ctx.screen_rect();
            menu_at.x = menu_at.x.min(bounds.right() - 365.).max(4.);
            if menu_at.y + 205. > bounds.bottom() {
                menu_at.y = (menu_at.y - 225. - size).max(4.);
            }
            let popup = egui::Area::new(Id::new("code-completions"))
                .order(egui::Order::Foreground)
                .fixed_pos(menu_at)
                .show(&ctx, |ui| {
                    Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(342.);
                        ScrollArea::vertical().max_height(186.).show(ui, |ui| {
                            for (i, item) in self.items.iter().enumerate() {
                                let r = ui.add_sized(
                                    [330., 23.],
                                    Button::new(
                                        Text::new(format!("{}    {}", item.text, item.detail))
                                            .monospace()
                                            .size(12.),
                                    )
                                    .truncate()
                                    .selected(self.selected == i),
                                );
                                if i == self.selected {
                                    r.scroll_to_me(None);
                                }
                                if r.clicked() {
                                    choice = Some(item.text.clone());
                                }
                            }
                        });
                    });
                });
            if let Some(text) = choice {
                self.accept(&text);
            } else if popup.response.clicked_elsewhere() {
                self.items.clear();
            }
        }
    }
}
