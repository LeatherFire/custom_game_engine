//! Q03 · glTF 2.0 dosyasını değiştirmeden, yükleyiciden önce özellikleri ve
//! uyumsuzlukları kaydet. Tam şema doğrulaması ve ikili verinin okunması
//! yine gltf-rs ile mesh.rs'de yapılır. Çizim döngüsünde belge taranmaz.
use gltf::json::Value;

mod geometry;
mod material;
#[cfg(test)]
mod tests;

#[derive(Clone, Debug)]
pub struct Report {
    path: String,
    issues: Vec<Value>,
    features: Value,
    images: std::collections::BTreeSet<usize>,
}

impl Report {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.into(),
            issues: Vec::new(),
            features: Value::Object(Default::default()),
            images: Default::default(),
        }
    }
    /// Yalnız seçili sahnede yükleyicinin okuyacağı görselleri iste.
    pub fn uses_image(&self, index: usize) -> bool {
        self.images.contains(&index)
    }
    fn issue(
        &mut self,
        severity: &str,
        code: &str,
        pointer: &str,
        message: &str,
        advice: &str,
    ) -> &mut Value {
        self.issues.push(Value::Null);
        let issue = self.issues.last_mut().unwrap();
        issue["severity"] = severity.into();
        issue["code"] = code.into();
        issue["pointer"] = pointer.into();
        issue["message"] = message.into();
        issue["advice"] = advice.into();
        issue
    }
    pub fn error(&mut self, code: &str, pointer: &str, message: &str, advice: &str) {
        self.issue("error", code, pointer, message, advice);
    }
    pub fn warn(&mut self, code: &str, pointer: &str, message: &str, advice: &str) {
        self.issue("warning", code, pointer, message, advice);
    }
    fn first_error(&self) -> Option<&Value> {
        self.issues.iter().find(|i| i["severity"] == "error")
    }
    pub fn blocked(&self) -> bool {
        self.first_error().is_some()
    }
    pub fn json(&self) -> Value {
        let mut result = Value::Null;
        result["schema"] = 1.into();
        result["path"] = self.path.as_str().into();
        result["status"] = if self.blocked() {
            "error"
        } else if self.issues.is_empty() {
            "ok"
        } else {
            "warning"
        }
        .into();
        result["features"] = self.features.clone();
        result["issues"] = self.issues.clone().into();
        result
    }
    pub fn summary(&self) -> String {
        let Some(i) = self.first_error().or_else(|| self.issues.first()) else {
            return format!("{} · Ön denetimde sorun bulunmadı", self.path);
        };
        let field = |key: &str| i[key].as_str().unwrap_or_default();
        let mut location = self.path.clone();
        for (key, name) in [("materialName", "malzeme"), ("nodeName", "düğüm")] {
            if let Some(label) = i[key].as_str() {
                location.push_str(&format!(" · {name} {label}"));
            }
        }
        if !field("pointer").is_empty() {
            location.push_str(" · ");
        }
        format!(
            "{}{} [{}] {} {}",
            location,
            field("pointer"),
            field("code"),
            field("message"),
            field("advice")
        )
    }

    // İndisleri JS sayılarına veya 32 bit WASM usize'a kesmeden önce denetle.
    fn reference(
        &mut self,
        root: &Value,
        array: &str,
        value: &Value,
        pointer: &str,
    ) -> Option<usize> {
        let count = list(&root[array]).len();
        let index = index(value).filter(|&n| n < count);
        if index.is_none() {
            self.error(
                "INVALID_INDEX",
                pointer,
                &format!("{array} listesinde bu kayıt yok. Kayıt sayısı {count}."),
                "Başvuruyu sıfırdan başlayan geçerli bir dizinle düzeltin.",
            );
        }
        index
    }
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn index(v: &Value) -> Option<usize> {
    v.as_u64()?.try_into().ok()
}

/// GLB'nin ikili bölümünü kopyalamadan yalnız JSON'u aç. gltf 1.4.1
/// header.length alanından 12 çıkarıyor, o yüzden boyu önceden doğrula.
fn document(bytes: &[u8]) -> Result<Value, String> {
    let glb;
    let source = if bytes.starts_with(b"glTF") {
        if bytes.len() < 20
            || bytes[8..12] != (bytes.len() as u32).to_le_bytes()
            || bytes.len() > u32::MAX as usize
        {
            return Err("GLB dosya uzunluğu başlıkla eşleşmiyor.".into());
        }
        glb =
            gltf::Glb::from_slice(bytes).map_err(|e| format!("GLB bölümleri okunamadı ({e})."))?;
        if !glb.json.len().is_multiple_of(4)
            || glb.bin.as_ref().is_some_and(|b| !b.len().is_multiple_of(4))
        {
            return Err("GLB bölüm uzunlukları dört bayta hizalanmamış.".into());
        }
        &*glb.json
    } else {
        bytes
    };
    gltf::json::deserialize::from_slice(source).map_err(|e| format!("JSON okunamadı ({e})."))
}

pub fn inspect(path: &str, bytes: &[u8]) -> Report {
    let mut out = Report::new(path);
    let binary = bytes.starts_with(b"glTF");
    out.features["format"] = if binary { "GLB" } else { "glTF" }.into();
    let root = match document(bytes) {
        Ok(doc) => doc,
        Err(message) => {
            let code = if binary {
                "INVALID_GLB"
            } else {
                "INVALID_JSON"
            };
            out.error(
                code,
                "",
                &message,
                "Dosyanın tamamını glTF 2.0 olarak yeniden dışa aktarın.",
            );
            return out;
        }
    };
    if root["asset"]["version"] != "2.0" {
        out.error(
            "INVALID_VERSION",
            "/asset/version",
            "Beklenen glTF sürümü 2.0.",
            "Sürümü ve dışa aktarma biçimini denetleyin.",
        );
        return out;
    }
    for key in [
        "nodes",
        "meshes",
        "materials",
        "images",
        "textures",
        "skins",
        "animations",
    ] {
        out.features[key] = list(&root[key]).len().into();
    }
    extensions(&mut out, &root);
    let (owners, materials) = geometry::active(&root);
    let uv = material::scan(&mut out, &root, &materials);
    geometry::scan(&mut out, &root, &uv, &owners);
    out
}

// Zorunlu uzantı listesi, ikincil belirtilerden (ör. sıkıştırılmış dosyada
// PNG eksikliği) önce gelir. Gltf-rs bazı isteğe bağlı uzantıları yalnızca
// extensions haritası üzerinden okutuyor ve zorunlu sürümünü reddediyor.
fn extensions(out: &mut Report, root: &Value) {
    let mut compression = std::collections::BTreeSet::new();
    for key in ["extensionsRequired", "extensionsUsed"] {
        let names = list(&root[key]);
        out.features[key] = names.into();
        for (i, item) in names.iter().enumerate() {
            let ptr = format!("/{key}/{i}");
            let Some(ext) = item.as_str() else {
                out.error(
                    "INVALID_EXTENSION",
                    &ptr,
                    "Uzantı adı metin olmalıdır.",
                    "Uzantı listesini denetleyin.",
                );
                continue;
            };
            let hint = match ext {
                "KHR_draco_mesh_compression"
                | "EXT_meshopt_compression"
                | "KHR_meshopt_compression" => {
                    compression.insert(ext);
                    "Sıkıştırılmamış üçgen verisi de içeren bir kopya oluşturun."
                }
                "KHR_texture_basisu" | "EXT_texture_webp" | "MSFT_texture_dds"
                | "EXT_texture_avif" => {
                    compression.insert(ext);
                    "Temel dokuya PNG veya JPEG karşılığı ekleyin."
                }
                "KHR_mesh_quantization" => {
                    compression.insert(ext);
                    "Konum ve normalleri 32 bit kayan noktalı sayı olarak dışa aktarın."
                }
                "KHR_texture_transform" => "Dönüşümü UV koordinatlarına uygulayın.",
                _ => "Uzantısız glTF 2.0 karşılığını dışa aktarın.",
            };
            if gltf::json::extensions::ENABLED_EXTENSIONS.contains(&ext) {
                continue;
            }
            let severity = if key == "extensionsRequired" {
                "error"
            } else {
                if list(&root["extensionsRequired"]).contains(item)
                    || matches!(
                        ext,
                        "KHR_materials_volume"
                            | "KHR_materials_clearcoat"
                            | "LUMA_river"
                            | "LUMA_ocean"
                            | "LUMA_terrain"
                            | "LUMA_sea"
                    )
                {
                    continue;
                }
                "warning"
            };
            let (code, message) = if severity == "error" {
                (
                    "UNSUPPORTED_REQUIRED_EXTENSION",
                    format!("Yükleyici zorunlu {ext} uzantısını kabul etmiyor."),
                )
            } else {
                (
                    "UNSUPPORTED_OPTIONAL_EXTENSION",
                    format!("{ext} işlemi uygulanmıyor. Görünüm temel glTF verisine bağlı."),
                )
            };
            let extra = match ext {
                "KHR_materials_diffuse_transmission" => {
                    "Malzemenin arkasındaki ışığın yayılımını kaynakla karşılaştırın."
                }
                "KHR_materials_unlit" => {
                    "Işık almayan yüzeyler yerine aydınlatılan temel PBR yüzeyleri görüntülenebilir."
                }
                "KHR_lights_punctual" => {
                    "Dosyadaki yerel ışıkları Luma taşımıyor. Sahne aydınlatmasını kontrol edin."
                }
                _ => hint,
            };
            let issue = out.issue(severity, code, &ptr, &message, extra);
            issue["extension"] = ext.into();
            // Beyan ve etkilediği ilk konum ayrı tutulur. Aynı uzantının
            // yüzlerce malzemede tekrarı kayıt boyutunu büyütmemeli.
            for (array, tag, label) in [
                ("materials", "material", "materialName"),
                ("nodes", "node", "nodeName"),
            ] {
                if let Some((n, entry)) = list(&root[array])
                    .iter()
                    .enumerate()
                    .find(|(_, v)| v["extensions"].get(ext).is_some())
                {
                    issue[tag] = n.into();
                    if let Some(name) = entry["name"].as_str() {
                        issue[label] = name.into();
                    }
                    issue["usagePointer"] = format!(
                        "/{array}/{n}/extensions/{}",
                        ext.replace('~', "~0").replace('/', "~1")
                    )
                    .into();
                    break;
                }
            }
        }
    }
    out.features["compression"] = compression.into_iter().collect();
}
