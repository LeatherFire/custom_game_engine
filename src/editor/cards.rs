//! Editor-only previews for trusted, packaged examples. No asset is loaded
//! on hover. Unknown or replaced files keep their regular file icon.
use super::theme::Lang;
use egui::{ColorImage, Context, Rect, TextureHandle, TextureOptions, Ui, pos2, vec2};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub(super) struct Card {
    pub path: String,
    pub en: String,
    pub tr: String,
    pub size: [f32; 3],
    pub triangles: u64,
    pub bytes: u64,
    #[serde(skip)]
    tile: usize,
}

#[derive(Deserialize)]
pub(super) struct Label {
    tr: String,
    en: String,
    pub bytes: u64,
}
impl Label {
    pub fn title(&self, lang: Lang) -> &str {
        lang.t(&self.tr, &self.en)
    }
}
#[derive(Deserialize)]
struct Catalogue {
    items: Vec<Card>,
    labels: std::collections::HashMap<String, Label>,
}
static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    let mut data: Catalogue = serde_json::from_slice(include_bytes!("previews/models.json"))
        .expect("bundled model metadata");
    for (i, c) in data.items.iter_mut().enumerate() {
        c.tile = i;
    }
    data
});

pub(super) fn label(path: &str) -> Option<&'static Label> {
    CATALOGUE.labels.get(path)
}

pub(super) fn title(path: &str, lang: Lang) -> Option<&'static str> {
    lookup(path)
        .map(|card| card.label(lang))
        .or_else(|| label(path).map(|part| part.title(lang)))
}

pub(super) fn lookup(path: &str) -> Option<&'static Card> {
    CATALOGUE.items.iter().find(|c| c.path == path)
}
impl Card {
    pub fn label(&self, l: Lang) -> &str {
        l.t(&self.tr, &self.en)
    }
    pub fn dimensions(&self) -> String {
        let [x, y, z] = self.size;
        format!("{x:.2} × {y:.2} × {z:.2} m")
    }
}
pub(super) struct Sheet(TextureHandle);
impl Sheet {
    pub fn load(ctx: &Context) -> Result<Self, String> {
        let image = image::load_from_memory(include_bytes!("previews/models.jpg"))
            .map_err(|e| format!("Model cards · {e}"))?
            .into_rgb8();
        let size = [image.width() as usize, image.height() as usize];
        if size != [256 * 6, 160 * CATALOGUE.items.len().div_ceil(6)] {
            return Err("Invalid model preview sheet".into());
        }
        Ok(Self(ctx.load_texture(
            "Model cards",
            ColorImage::from_rgb(size, &image),
            TextureOptions::LINEAR,
        )))
    }

    pub fn show(&self, ui: &Ui, rect: Rect, c: &Card) {
        let cell = vec2(256., 160.);
        let x = (c.tile % 6) as f32;
        let y = (c.tile / 6) as f32;
        let full = self.0.size_vec2();
        let uv = Rect::from_min_max(
            pos2((cell.x * x + 1.) / full.x, (cell.y * y + 1.) / full.y),
            pos2(
                (cell.x * (x + 1.) - 1.) / full.x,
                (cell.y * (y + 1.) - 1.) / full.y,
            ),
        );
        // Fit without cropping thin, high objects in short rows.
        let size = cell * (rect.width() / cell.x).min(rect.height() / cell.y);
        egui::Image::new(&self.0)
            .uv(uv)
            .corner_radius(2)
            .paint_at(ui, Rect::from_center_size(rect.center(), size));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_cards_have_unique_paths_and_measured_dimensions() {
        let mut seen = std::collections::HashSet::new();
        Sheet::load(&Context::default()).unwrap();
        for c in &CATALOGUE.items {
            assert!(seen.insert(&c.path));
            assert!(!c.tr.is_empty() && !c.en.is_empty());
            assert!(c.triangles > 0 && c.bytes > 0);
            assert!(c.size.iter().all(|v| v.is_finite() && *v > 0.));
        }
        for (path, part) in &CATALOGUE.labels {
            assert!(seen.insert(path) && part.bytes > 0);
            assert!(!part.en.is_empty() && !part.tr.is_empty());
        }
        assert_eq!(
            title("assets/night/online.glb", Lang::Tr),
            Some("Ekranlar · Aktif")
        );
        assert_eq!(title("assets/night/room.wav", Lang::En), Some("Room tone"));
        assert_eq!(title("assets/custom/online.glb", Lang::Tr), None);
        for (path, tr, en) in [
            ("garden-room", "Bahçe salonu", "Garden room"),
            ("listening-room", "Plak odası", "Listening room"),
        ] {
            let room = lookup(&format!("assets/interiors/{path}.glb")).unwrap();
            assert_eq!(room.label(Lang::Tr), tr);
            assert_eq!(room.label(Lang::En), en);
        }
        let sofa = lookup("assets/interiors/boucle-sofa.glb").unwrap();
        assert_eq!(sofa.label(Lang::Tr), "Bukle kanepe");
        assert!(sofa.size[0] > 3.3 && sofa.size[0] < 3.5);
        assert!(lookup("assets/custom/boucle-sofa.glb").is_none());
    }
}
