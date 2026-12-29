//! Project action names stay language-independent. Labels follow the editor.
use super::*;
use crate::editor::content::fold;
use egui::{
    Align, Button, ComboBox, Context, Frame, Layout, RichText, ScrollArea, TextEdit, Ui, vec2,
};

#[derive(Default)]
pub(super) enum Request {
    #[default]
    Stay,
    Cancel,
    Save,
}
fn device(input: &str, l: Lang) -> &'static str {
    if input.starts_with("Pad") {
        l.t("Kumanda", "Gamepad")
    } else if input.starts_with("Mouse") {
        l.t("Fare", "Mouse")
    } else {
        l.t("Klavye", "Keyboard")
    }
}

fn source_name(input: &str, l: Lang) -> &str {
    match input {
        "ArrowLeft" => l.t("←   Sol ok", "←   Left"),
        "ArrowRight" => l.t("→   Sağ ok", "→   Right"),
        "ArrowUp" => l.t("↑   Yukarı ok", "↑   Up"),
        "ArrowDown" => l.t("↓   Aşağı ok", "↓   Down"),
        "Space" => l.t("Boşluk", "Space"),
        "PadLeftTrigger" => l.t("LT   Sol tetik", "LT   Left trigger"),
        "PadRightTrigger" => l.t("RT   Sağ tetik", "RT   Right trigger"),
        "PadLeftX" => l.t("Sol çubuk   X", "Left stick   X"),
        "PadLeftY" => l.t("Sol çubuk   Y", "Left stick   Y"),
        "PadRightX" => l.t("Sağ çubuk   X", "Right stick   X"),
        "PadRightY" => l.t("Sağ çubuk   Y", "Right stick   Y"),
        "PadLeftShoulder" => l.t("LB   Sol omuz", "LB   Left shoulder"),
        "PadRightShoulder" => l.t("RB   Sağ omuz", "RB   Right shoulder"),
        "MouseLeft" => l.t("Sol düğme", "Left button"),
        "MouseRight" => l.t("Sağ düğme", "Right button"),
        "MouseMiddle" => l.t("Orta düğme", "Middle button"),
        "PadA" | "PadB" | "PadX" | "PadY" => &input[3..],
        other => other
            .strip_prefix("Key")
            .or_else(|| other.strip_prefix("Digit"))
            .unwrap_or(other),
    }
}
fn action_button(ui: &mut Ui, text: &str, primary: bool) -> bool {
    let color = if primary { BLUE } else { HOVER };
    ui.add(
        Button::new(
            RichText::new(text)
                .font(bold(13.))
                .color(if primary { BG } else { TEXT }),
        )
        .fill(color)
        .min_size(vec2(92., 31.)),
    )
    .clicked()
}

impl Editor {
    pub(super) fn show(&mut self, ctx: &Context, l: Lang) -> Request {
        let mut request = Request::Stay;
        egui::CentralPanel::default().frame(Frame::NONE.fill(BG).inner_margin(18)).show(ctx,|ui|{
            ui.spacing_mut().item_spacing=vec2(8.,6.);
            let wide=ui.available_width()>780.;
            ui.horizontal(|ui|{
                ui.label(RichText::new(l.t("Girdi eşlemeleri","Input actions")).font(bold(if wide{22.}else{18.})));
                if wide{
                    ui.separator();
                    ui.colored_label(BLUE,&self.project.title);
                    ui.label(RichText::new("Game.json").monospace().color(MUTED));
                }
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if action_button(ui,l.t("Kaydet","Save"),true){request=Request::Save;}
                    if action_button(ui,l.t("Vazgeç","Cancel"),false){request=Request::Cancel;}
                });
            });
            ui.add_space(2.);
            ui.horizontal_wrapped(|ui|{
                ui.add(TextEdit::singleline(&mut self.filter).desired_width(if wide{249.}else{170.}).margin(7)
                    .hint_text(l.t("Eylem veya tuş ara","Find action or key")));
                if ui.add_enabled(self.entries.len()<actions::MAX_ACTIONS,Button::new(l.t("+ Eylem","+ Action")).min_size(vec2(93.,29.))).clicked(){
                    self.filter.clear();
                    self.entries.insert(0,(String::new(),vec![Binding{source:"Space".into(),scale:1.,dead_zone:0.}]));
                    self.focus_new=true;
                    self.error=None;
                }
                let missing=missing_driving(&self.entries).count();
                let fits=self.entries.len()+missing<=actions::MAX_ACTIONS;
                let help=if missing==0 {
                    l.t("Tüm sürüş eylemleri var.","All driving actions are present.")
                }else if !fits{
                    l.t("Sürüş eylemlerini eklemek için yeterli yer yok.","No room for all missing driving actions.")
                }else{
                    l.t("Yalnız eksik sürüş eylemlerini ekle. Var olan tuşları koru.",
                        "Add missing driving actions and keep existing bindings.")
                };
                if ui.add_enabled(missing>0 && fits,Button::new(l.t("+ Sürüş","+ Driving")).min_size(vec2(84.,29.)))
                    .on_hover_text(help).on_disabled_hover_text(help).clicked(){
                    self.add_driving();
                }
                ui.label(RichText::new(format!("{} {}  ·  {} {}",self.entries.len(),l.t("eylem","actions"),
                    self.entries.iter().map(|(_,r)|r.len()).sum::<usize>(),l.t("bağlantı","bindings"))).color(MUTED));
            });
            if self.listening.is_some(){
                ui.colored_label(WARM,l.t("Klavyede bir tuşa bas. Esc ile vazgeç.","Press a key on your keyboard. Esc to cancel."));
            }else if let Some(error)=&self.error{ui.colored_label(WARM,error);}
            else{
                ui.colored_label(MUTED,l.t("Adı oyun kodunda kullan. Yeni eşlemeler sonraki oynatmada geçerli olur.",
                    "Use the name in your code. Changes apply the next time you play."));
            }
            ui.separator();
            let mut list=ScrollArea::vertical().id_salt(("input-map",&self.project.id)).auto_shrink([false,true]);
            if self.focus_new{list=list.vertical_scroll_offset(0.);}
            list.show(ui,|ui|self.fields(ui,l));
        });
        request
    }
    fn fields(&mut self, ui: &mut Ui, l: Lang) {
        let wide = ui.available_width() > 780.;
        let query = fold(&self.filter);
        let mut delete = None;
        let mut any = false;
        for (i, (name, list)) in self.entries.iter_mut().enumerate() {
            if !query.is_empty()
                && !fold(name).contains(&query)
                && !list.iter().any(|b| {
                    fold(&b.source).contains(&query)
                        || fold(source_name(&b.source, l)).contains(&query)
                        || fold(device(&b.source, l)).contains(&query)
                })
            {
                continue;
            }
            any = true;
            ui.push_id(i, |ui| {
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(12)
                    .corner_radius(6)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            let r = ui.add(
                                TextEdit::singleline(name)
                                    .desired_width(if wide { 193. } else { 142. })
                                    .margin(6)
                                    .hint_text(l.t("Eylem adı", "Action name"))
                                    .font(egui::TextStyle::Monospace),
                            );
                            if std::mem::take(&mut self.focus_new) {
                                r.request_focus();
                            }
                            if wide && luma_engine::document::valid_id(name) {
                                let code = if self.project.language == "ts" {
                                    format!("input.value('{name}')")
                                } else {
                                    format!("input.value(\"{name}\")")
                                };
                                ui.add(
                                    egui::Label::new(RichText::new(&code).monospace().color(BLUE))
                                        .truncate(),
                                );
                                if ui.small_button(l.t("Kopyala", "Copy")).clicked() {
                                    ui.ctx().copy_text(code);
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button(l.t("Eylemi sil", "Remove action")).clicked() {
                                    delete = Some(i);
                                }
                                if ui
                                    .add_enabled(
                                        list.len() < actions::MAX_BINDINGS,
                                        Button::new(l.t("+ Bağlantı", "+ Binding")),
                                    )
                                    .clicked()
                                {
                                    let code = KEYS
                                        .iter()
                                        .chain(PAD.iter())
                                        .find(|&&s| !list.iter().any(|b| b.source == s))
                                        .unwrap();
                                    list.push(Binding {
                                        source: code.to_string(),
                                        scale: 1.,
                                        dead_zone: 0.,
                                    });
                                }
                            });
                        });
                        ui.separator();
                        let mut remove = None;
                        let many = list.len() > 1;
                        for (j, b) in list.iter_mut().enumerate() {
                            ui.push_id(j, |ui| {
                                let listening = self.listening == Some((i, j));
                                let (record, discard) = row(ui, l, b, wide, many, listening);
                                if record {
                                    self.listening = Some((i, j));
                                    self.error = None;
                                }
                                if discard {
                                    remove = Some(j);
                                }
                            });
                        }
                        if let Some(index) = remove {
                            list.remove(index);
                        }
                    });
            });
            ui.add_space(3.);
        }
        if let Some(index) = delete {
            self.entries.remove(index);
        }
        if !any {
            ui.add_space(18.);
            ui.vertical_centered(|ui| {
                if self.entries.is_empty() {
                    ui.strong(l.t("İlk eylemini ekle", "Add your first action"));
                    ui.colored_label(
                        MUTED,
                        l.t(
                            "Örneğin reset adlı bir eyleme hem R hem kumanda Y düğmesini bağla.",
                            "For example, bind both R and gamepad Y to an action called reset.",
                        ),
                    );
                } else {
                    ui.colored_label(MUTED, l.t("Eşleşen eylem yok.", "No matching actions."));
                    if ui.button(l.t("Aramayı temizle", "Clear search")).clicked() {
                        self.filter.clear();
                    }
                }
            });
        }
    }
}

fn row(
    ui: &mut Ui,
    l: Lang,
    b: &mut Binding,
    wide: bool,
    many: bool,
    listening: bool,
) -> (bool, bool) {
    let mut record = false;
    let mut remove = false;
    ui.horizontal_wrapped(|ui| {
        let pad = PAD.contains(&b.source.as_str());
        let name = RichText::new(device(&b.source, l))
            .color(if pad { GREEN } else { MUTED })
            .font(bold(13.));
        ui.add_sized(
            [if wide { 93. } else { 74. }, 24.],
            egui::Label::new(name).halign(Align::Min),
        );
        ComboBox::from_id_salt("input")
            .width(if wide { 204. } else { 140. })
            .selected_text(source_name(&b.source, l))
            .show_ui(ui, |ui| {
                for (label, options) in [
                    (l.t("Klavye ve fare", "Keyboard and mouse"), KEYS),
                    (l.t("Kumanda", "Gamepad"), PAD.as_slice()),
                ] {
                    ui.strong(label);
                    for source in options {
                        ui.selectable_value(
                            &mut b.source,
                            source.to_string(),
                            source_name(source, l),
                        )
                        .on_hover_text(*source);
                    }
                }
            })
            .response
            .on_hover_text(&b.source);
        record = ui
            .add_sized(
                [if wide { 101. } else { 62. }, 24.],
                Button::new(if listening {
                    l.t("Tuşa bas", "Press key")
                } else {
                    l.t("Tuş ata", "Bind key")
                })
                .selected(listening),
            )
            .on_hover_text(l.t("Yeni klavye tuşuna bas", "Press a new keyboard key"))
            .clicked();
        ui.label(l.t("Çarpan", "Scale"));
        ui.add(
            egui::DragValue::new(&mut b.scale)
                .speed(0.01)
                .range(-1.0..=1.)
                .fixed_decimals(2),
        );
        if ui
            .small_button("±")
            .on_hover_text(l.t("Yönü çevir", "Invert"))
            .clicked()
        {
            b.scale = -b.scale;
        }
        ui.label(l.t("Ölü bölge", "Dead zone"));
        ui.add(
            egui::DragValue::new(&mut b.dead_zone)
                .speed(0.01)
                .range(0.0..=0.95)
                .fixed_decimals(2),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            remove = ui
                .add_enabled(many, Button::new("×").min_size(vec2(30., 22.)))
                .on_hover_text(l.t("Bağlantıyı kaldır", "Remove binding"))
                .clicked();
        });
    });
    (record, remove)
}
