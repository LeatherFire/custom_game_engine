use super::*;
use crate::editor::{content::Content, dock::Tab, theme::*, tools::Tools};
use egui::{Color32, ComboBox, DragValue, RichText as Text, ScrollArea, Ui, vec2};
use luma_engine::document::{Animation, Body, Camera, Material, Sound, Sun};

fn title(ui: &mut Ui, text: &str) {
    ui.add_space(5.);
    ui.label(Text::new(text).font(bold(13.)).color(TEXT));
}
fn illustrated(ui: &mut Ui, l: Lang, c: &mut Camera) {
    use luma_engine::game::{CameraStyle, StylePreset};
    ui.separator();
    ui.label(Text::new(l.t("Görsel stil", "Visual style")).strong());
    let old = c.style.map(|s| s.preset);
    let mut next = old;
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut next, None, l.t("Standart", "Standard"));
        ui.selectable_value(&mut next, Some(StylePreset::Line), l.t("Çizgi", "Line"));
        ui.selectable_value(&mut next, Some(StylePreset::Print), l.t("Baskı", "Print"));
    });
    if old != next {
        c.style = next.map(|preset| CameraStyle {
            preset,
            ..c.style.unwrap_or_else(CameraStyle::line)
        });
    }
    if let Some(s) = &mut c.style {
        ui.add(
            egui::Slider::new(&mut s.contour, 0..=100)
                .suffix("%")
                .text(l.t("Kontur", "Outline")),
        );
        ui.add(egui::Slider::new(&mut s.tones, 2..=12).text(l.t("Ton sayısı", "Tones")));
        let mut colors = s.colors();
        ui.horizontal_wrapped(|ui| {
            ui.label(l.t("Palet", "Palette"));
            for (i, label) in [
                l.t("Mürekkep", "Ink"),
                l.t("Gölge", "Shade"),
                l.t("Aydınlık", "Light"),
                l.t("Gökyüzü", "Sky"),
            ]
            .into_iter()
            .enumerate()
            {
                if ui
                    .color_edit_button_srgb(&mut colors[i])
                    .on_hover_text(label)
                    .changed()
                {
                    s.palette = Some(colors);
                }
            }
            if s.palette.is_some() && ui.small_button(l.t("Sıfırla", "Reset")).clicked() {
                s.palette = None;
            }
        });
    }
    ui.separator();
}
fn scene_fog(ui: &mut Ui, l: Lang, fog: &mut Option<bool>) {
    let name = |value| match value {
        None => l.t("Devral", "Inherit"),
        Some(true) => l.t("Açık", "On"),
        Some(false) => l.t("Kapalı", "Off"),
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(l.t("Sahne sisi", "Scene fog"));
        ComboBox::from_id_salt("level-fog")
            .selected_text(name(*fog))
            .show_ui(ui, |ui| {
                for value in [None, Some(true), Some(false)] {
                    ui.selectable_value(fog, value, name(value));
                }
            });
    });
}

fn label(n: &Node) -> &str {
    if n.name.is_empty() { &n.id } else { &n.name }
}
fn kind(n: &Node, l: Lang) -> (&'static str, Color32) {
    if n.vehicle.is_some() {
        return (l.t("Araç", "Vehicle"), GREEN);
    }
    if n.camera.is_some() {
        return (l.t("Kamera", "Camera"), GREEN);
    }
    if n.sun.is_some() {
        return (l.t("Güneş", "Sun"), WARM);
    }
    if let Some(light) = &n.light {
        return (
            if light.kind == LightKind::Spot {
                "Spot"
            } else {
                l.t("Nokta", "Point")
            },
            WARM,
        );
    }
    match &n.mesh {
        Some(Mesh::Model(_)) => ("glTF", BLUE),
        Some(Mesh::Ground) => (l.t("Zemin", "Ground"), MUTED),
        Some(Mesh::Sphere) => (l.t("Küre", "Sphere"), BLUE),
        Some(Mesh::Box) => (l.t("Küp", "Cube"), BLUE),
        None => (l.t("Grup", "Group"), MUTED),
    }
}
pub(super) fn axis(ui: &mut Ui, name: &str, v: &mut [f64; 3], speed: f64, scale: bool) {
    ui.label(Text::new(name).size(11.5).color(MUTED));
    let w = ((ui.available_width() - ui.spacing().item_spacing.x * 2.) / 3.).clamp(45., 110.);
    ui.horizontal(|ui| {
        for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
            let min = if scale { 0.00001 } else { -1.0e9 };
            ui.add_sized(
                [w, 22.],
                DragValue::new(&mut v[i])
                    .prefix(format!("{axis} "))
                    .speed(speed)
                    .max_decimals(5)
                    .range(min..=1.0e9),
            );
        }
    });
}
pub(super) fn number(ui: &mut Ui, name: &str, v: &mut f32, min: f32, max: f32, speed: f64) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [77., 21.],
            DragValue::new(v)
                .range(min..=max)
                .speed(speed)
                .max_decimals(4),
        );
        ui.label(Text::new(name).size(12.));
    });
}
fn color(ui: &mut Ui, name: &str, value: &mut String) {
    let mut rgb = [1, 3, 5].map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap_or(255));
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *value = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
        }
        ui.label(Text::new(value.as_str()).monospace());
        ui.label(name);
    });
}
fn remove(ui: &mut Ui, name: &str, l: Lang) -> bool {
    let mut delete = false;
    ui.add_space(4.);
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(Text::new(name).font(bold(13.)).color(BLUE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            delete = ui
                .small_button("−")
                .on_hover_text(l.t("Bileşeni kaldır", "Remove component"))
                .clicked();
        });
    });
    delete
}
mod content;
mod details;
mod multiple;
mod tree;

impl Level {
    pub fn cycle(&mut self, next: bool) {
        if let Ok(keys) = files::list(&self.source.root)
            && keys.len() > 1
            && let Some(i) = keys.iter().position(|k| k == &self.source.key)
        {
            let index = if next {
                (i + 1) % keys.len()
            } else {
                (i + keys.len() - 1) % keys.len()
            };
            self.switch = Some(keys[index].clone());
        }
    }
    pub fn panel(
        &mut self,
        tab: Tab,
        ui: &mut Ui,
        l: Lang,
        editing: bool,
        action: &mut Option<Action>,
        assets: &mut Content,
    ) {
        ui.spacing_mut().item_spacing = vec2(5., 4.);
        egui::Frame::new().inner_margin(7).show(ui, |ui| match tab {
            Tab::Tree => self.tree(ui, l, editing, action),
            Tab::Content => self.content(ui, l, editing, action, assets),
            Tab::Details => self.details(ui, l, editing),
            _ => {}
        });
    }

    pub fn review(&mut self, ctx: &egui::Context, l: Lang, tools: &mut Tools) {
        let rows = self.diff();
        egui::Modal::new(egui::Id::new("scene-changes")).show(ctx, |ui| {
            ui.set_width(400_f32.min(ctx.screen_rect().width() - 60.));
            ui.heading(l.t("Değişiklikleri incele", "Review changes"));
            ui.label(Text::new(format!("scenes/{}.luma.scene.json", self.source.key)).color(BLUE));
            ui.separator();
            ScrollArea::vertical()
                .max_height(ctx.screen_rect().height() * 0.4)
                .show(ui, |ui| {
                    for row in &rows {
                        ui.monospace(row);
                    }
                });
            ui.separator();
            if let Some(e) = &self.message {
                ui.colored_label(WARM, e);
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("Vazgeç", "Cancel")).clicked()
                    || ctx.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    tools.confirm = None;
                    self.reviewing = false;
                    self.switch = None;
                }
                if tools.confirm.is_some()
                    && ui
                        .button(l.t("Kaydetmeden devam et", "Discard changes"))
                        .clicked()
                {
                    tools.resolution = Some(false);
                }
                if ui
                    .button(Text::new(l.t("Kaydet", "Save")).strong().color(BLUE))
                    .clicked()
                {
                    tools.resolution = Some(true);
                }
            });
        });
    }

    pub fn notice(&mut self, ctx: &egui::Context, l: Lang) {
        if let Some(error) = self.message.clone() {
            egui::Window::new(l.t("Sahne işlemi", "Scene action"))
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.set_max_width(380.);
                    ui.colored_label(WARM, error);
                    if ui.button(l.t("Kapat", "Close")).clicked() {
                        self.message = None;
                    }
                });
        }
    }
}
