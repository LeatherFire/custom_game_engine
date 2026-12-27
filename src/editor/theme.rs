use egui::{Color32, Context, FontFamily, FontId, Stroke, vec2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Lang {
    #[default]
    Tr,
    En,
}
impl Lang {
    pub fn t<'a>(self, tr: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Tr => tr,
            Self::En => en,
        }
    }
}
pub(super) const BG: Color32 = Color32::from_rgb(22, 24, 28);
pub(super) const PANEL: Color32 = Color32::from_rgb(34, 37, 43);
pub(super) const FIELD: Color32 = Color32::from_rgb(25, 28, 33);
pub(super) const HOVER: Color32 = Color32::from_rgb(51, 57, 67);
pub(super) const LINE: Color32 = Color32::from_rgb(59, 64, 74);
pub(super) const TEXT: Color32 = Color32::from_rgb(233, 236, 242);
pub(super) const MUTED: Color32 = Color32::from_rgb(161, 170, 185);
pub(super) const BLUE: Color32 = Color32::from_rgb(107, 177, 255);
pub(super) const GREEN: Color32 = Color32::from_rgb(96, 216, 157);
pub(super) const WARM: Color32 = Color32::from_rgb(251, 191, 109);
pub(super) fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Semibold".into()))
}

pub(super) fn setup(ctx: &Context) {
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
    // Helvetica Neue lacks the macOS modifier and arrow glyphs. Read the
    // system fallback locally, without redistributing fonts in the app.
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/Apple Symbols.ttf") {
        let name = "Apple Symbols";
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_owned(bytes).into());
        for order in fonts.families.values_mut() {
            order.push(name.into());
        }
    }
    ctx.set_fonts(fonts);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.set_visuals(egui::Visuals::dark());
    ctx.style_mut(|style| {
        style.animation_time = 0.1;
        style.visuals.panel_fill = PANEL;
        style.visuals.window_fill = PANEL;
        style.visuals.extreme_bg_color = FIELD;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.selection.bg_fill = Color32::from_rgb(36, 82, 131);
        style.visuals.widgets.inactive.weak_bg_fill = HOVER;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1., LINE);
        style.visuals.widgets.active.bg_stroke = Stroke::new(1., BLUE);
        style.visuals.widgets.hovered.weak_bg_fill = LINE;
        style.spacing.interact_size = vec2(32., 22.);
        style.spacing.button_padding = vec2(7., 3.);
        for key in [egui::TextStyle::Body, egui::TextStyle::Button] {
            style.text_styles.insert(key, FontId::proportional(12.5));
        }
        style.spacing.item_spacing = vec2(4., 3.);
        style.spacing.scroll = egui::style::ScrollStyle::thin();
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1., BLUE);
    });
}
