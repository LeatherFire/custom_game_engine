//! Show only this attempt's verified image. A failed run may retain a
//! last-good frame on disk, which belongs to an earlier revision of the game.
use super::{Lang, Project, catalog, open};
use egui::{ColorImage, TextureHandle, TextureOptions, Ui, vec2};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub(super) struct Preview {
    title: String,
    file: PathBuf,
    pixels: Option<ColorImage>,
    texture: Option<TextureHandle>,
}

fn digest(data: &[u8]) -> Option<String> {
    // The system CommonCrypto implementation is part of libSystem on macOS.
    unsafe extern "C" {
        fn CC_SHA256(data: *const u8, len: u32, out: *mut u8) -> *mut u8;
    }
    let mut hash = [0u8; 32];
    // SAFETY: both slices stay alive for the synchronous call. The input is
    // bounded by read_small and CommonDigest.h specifies 32 output bytes.
    let written = unsafe {
        CC_SHA256(
            data.as_ptr(),
            data.len().try_into().ok()?,
            hash.as_mut_ptr(),
        )
    };
    if written.is_null() {
        return None;
    }
    Some(hash.iter().map(|b| format!("{b:02x}")).collect())
}

impl Preview {
    pub fn load(p: &Project, report: &Path, event: &Value, title: String) -> Option<Self> {
        if p.language != "ts"
            || event["stale"] != false
            || !matches!(event["status"].as_str(), Some("ok" | "warning"))
        {
            return None;
        }
        let data: Value = serde_json::from_slice(&catalog::read_small(report).ok()?).ok()?;
        let displayed = &data["displayed"];
        let attempt = &data["attempt"];
        let n = event["attempt"].as_u64()?;
        let frame = event["frame"].as_str()?;
        if data["projectId"] != p.id
            || data["platform"] != event["platform"]
            || data["stale"] != false
            || attempt["id"] != n
            || attempt["status"] != event["status"]
            || displayed["attempt"] != n
            || displayed["id"] != frame
            || attempt["frameId"] != frame
            || displayed["png"] != format!("frame-{n}.png")
        {
            return None;
        }
        let file = report.with_file_name(format!("frame-{n}.png"));
        let bytes = catalog::read_small(&file).ok()?;
        if displayed["sha256"] != digest(&bytes)? {
            return None;
        }
        let mut reader =
            image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(1536);
        limits.max_image_height = Some(1024);
        limits.max_alloc = Some(24 * 1024 * 1024);
        reader.limits(limits);
        let rgba = reader.decode().ok()?.to_rgba8();
        let pixels = ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            &rgba,
        );
        Some(Self {
            title,
            file,
            pixels: Some(pixels),
            texture: None,
        })
    }

    pub fn show(&mut self, ui: &mut Ui, l: Lang, w: f32) {
        if let Some(pixels) = self.pixels.take() {
            self.texture = Some(ui.ctx().load_texture(
                "diagnostic",
                pixels,
                TextureOptions::LINEAR,
            ));
        }
        let Some(tex) = &self.texture else {
            return;
        };
        ui.vertical(|ui| {
            ui.set_width(w);
            let size = tex.size_vec2();
            let image = egui::Image::new((tex.id(), vec2(w, w * size.y / size.x)))
                .corner_radius(6)
                .sense(egui::Sense::click());
            let reveal = ui
                .add(image)
                .on_hover_text(l.t("Finder’da göster", "Show in Finder"));
            if ui.link(&self.title).clicked() || reveal.clicked() {
                open(&self.file.to_string_lossy(), true);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    #[test]
    fn mismatched_stale_or_changed_frames_are_not_shown() {
        let dir = super::super::tests::root("preview");
        let p = super::super::tests::sample(&dir, "Luma");
        let file = dir.join("frame-1.png");
        image::RgbImage::new(3, 2).save(&file).unwrap();
        let path = dir.join("latest.json");
        let mut event =
            json!({"platform":"metal", "attempt":1, "frame":"one", "status":"ok", "stale":false});
        let mut meta = json!({
            "projectId":p.id,"platform":"metal","stale":false,
            "attempt":{"id":1,"status":"ok","frameId":"one"},
            "displayed":{"attempt":1,"id":"one","png":"frame-1.png","sha256":digest(&fs::read(&file).unwrap())}
        });
        let save = |data: &Value| fs::write(&path, data.to_string()).unwrap();
        let available = |event: &Value| Preview::load(&p, &path, event, String::new()).is_some();
        save(&meta);
        assert!(available(&event));
        event["attempt"] = json!(2);
        assert!(!available(&event));
        event["attempt"] = json!(1);
        meta["stale"] = json!(true);
        save(&meta);
        assert!(!available(&event));
        meta["stale"] = json!(false);
        save(&meta);
        image::RgbImage::new(4, 2).save(&file).unwrap();
        assert!(!available(&event));
        fs::remove_dir_all(dir).unwrap();
    }
}
