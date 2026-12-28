//! İki platform için aynı belge ve yan dosya kararları. Başarılı belgeleri
//! tekrar çözme. Web'de son yan dosya gelene kadar belge bekleyebilir.
use super::{Assets, Mesh, mesh, relative, valid};
use crate::model_check::{self, Report};
#[cfg(not(target_arch = "wasm32"))]
use gltf::json::Value;

struct Sidecar {
    uri: String,
    path: String,
    pointer: String,
}

pub(super) struct Document {
    gltf: gltf::Gltf,
    report: Report,
    sidecars: Vec<Sidecar>,
}

fn fail(path: &str, code: &str, message: &str, advice: &str) -> Report {
    let mut report = Report::new(path);
    report.error(code, "", message, advice);
    report
}

impl Document {
    fn parse(path: &str, bytes: &[u8]) -> Result<Self, Report> {
        let mut report = model_check::inspect(path, bytes);
        if report.blocked() {
            return Err(report);
        }
        let gltf = match gltf::Gltf::from_slice(bytes) {
            Ok(doc) => doc,
            Err(error) => {
                report.error("GLTF_PARSE", "", &format!("glTF belgesi okunamadı. {error}"),
                    "Dizinleri, zorunlu alanları ve dosya sürümünü glTF Validator ile kontrol edin.");
                return Err(report);
            }
        };
        let mut sidecars = Vec::new();
        let mut add = |report: &mut Report, uri: &str, pointer: String| {
            if uri.starts_with("data:") {
                return;
            }
            if let Some(file) = relative(path, uri) {
                sidecars.push(Sidecar {
                    uri: uri.into(),
                    path: file,
                    pointer,
                });
            } else {
                report.error("RESOURCE_PATH", &pointer, &format!("Geçersiz yan dosya yolu · {uri}"),
                    "Modelin klasöründe göreli bir dosya yolu kullanın. Üst dizin ve ağ adresleri desteklenmiyor.");
            }
        };
        for b in gltf.buffers() {
            if let gltf::buffer::Source::Uri(uri) = b.source() {
                add(&mut report, uri, format!("/buffers/{}/uri", b.index()));
            }
        }
        for image in gltf.images() {
            if !report.uses_image(image.index()) {
                continue;
            }
            if let gltf::image::Source::Uri { uri, .. } = image.source() {
                add(&mut report, uri, format!("/images/{}/uri", image.index()));
            }
        }
        if report.blocked() {
            return Err(report);
        }
        Ok(Self {
            gltf,
            report,
            sidecars,
        })
    }

    fn resolve(
        self,
        path: &str,
        mut read: impl FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(Vec<Mesh>, Report), Report> {
        let Self {
            mut gltf,
            mut report,
            sidecars,
        } = self;
        let mut resources = std::collections::HashMap::<&str, (Vec<u8>, bool)>::new();
        for file in &sidecars {
            if let Some((_, single_buffer)) = resources.get_mut(file.uri.as_str()) {
                *single_buffer = false;
                continue;
            }
            if let Some(bytes) = read(&file.path) {
                resources.insert(
                    file.uri.as_str(),
                    (bytes, file.pointer.starts_with("/buffers/")),
                );
            } else {
                report.error("RESOURCE_MISSING", &file.pointer,
                    &format!("Yan dosyaya erişilemedi · {}", file.path),
                    "URI, büyük/küçük harf ve paket içeriğini kontrol edin. Doku veya tamponu modelin yanına ekleyin.");
                report.annotate_resource(&gltf.document);
            }
        }
        if report.blocked() {
            return Err(report);
        }
        // Tek okumada birden fazla malzeme aynı dokuyu kullanabilir.
        let resources = std::cell::RefCell::new(resources);
        match mesh::load_document(&mut gltf, |uri| {
            let mut files = resources.borrow_mut();
            let (bytes, single_buffer) = files.get_mut(uri)?;
            // Aktarılan tamponu kopyalama. Görselleri birden fazla malzeme isteyebilir.
            Some(if *single_buffer {
                std::mem::take(bytes)
            } else {
                bytes.clone()
            })
        }) {
            Ok(meshes) => {
                // Bitki isimleri yalnız tanı ipucu. Örneğin alfa deneme panosu
                // ve delikli çit rüzgâr uyarısı almaz. Sınıflandırma değişmez.
                let plant_name = crate::wind::Plant::named(path).is_some()
                    || gltf
                        .materials()
                        .filter_map(|m| m.name())
                        .any(|name| crate::wind::Plant::named(name).is_some());
                if plant_name
                    && meshes
                        .iter()
                        .any(|m| super::thin_foliage(&m.material) && m.material.transmission == 0.)
                {
                    report.warn("WIND_NAME_DEPENDENT","","Çift yüzlü, maskeli yüzeyler var. Rüzgâr ve bitki ayrıntısı dosya adına bağlı olabilir.",
                        "Bir bitkiyi yeniden adlandırırken iki sürümün hareketini karşılaştırın. Maskeli bir yüzey tek başına bitki kanıtı değildir.");
                }
                Ok((meshes, report))
            }
            Err(error) => {
                let (code, pointer, advice) = if let Some(tex) = error
                    .strip_prefix("glTF texture ")
                    .and_then(|s| s.split_once(':'))
                    .and_then(|(s, _)| s.parse::<usize>().ok())
                {
                    (
                        "TEXTURE_DECODE",
                        format!("/textures/{tex}"),
                        "Dokunun gerçekten PNG veya JPEG olduğunu ve eksiksiz aktarıldığını kontrol edin.",
                    )
                } else if error.contains("buffer") || error.contains("accessor") {
                    (
                        "BUFFER_DATA",
                        String::new(),
                        "Tampon uzunluğu, başlangıç ve eleman sayısını kaynak dosyayla karşılaştırın.",
                    )
                } else {
                    (
                        "MESH_LOAD",
                        String::new(),
                        "Etkin sahne, üçgenler, UV ve malzeme ayarlarını kontrol edin.",
                    )
                };
                report.error(
                    code,
                    &pointer,
                    &format!("Model çözülemedi. {error}"),
                    advice,
                );
                report.annotate_resource(&gltf.document);
                Err(report)
            }
        }
    }
}

impl Assets {
    fn document(&mut self, path: &str) -> Result<Option<Document>, Report> {
        if !valid(path) {
            return Err(fail(
                path,
                "MODEL_PATH",
                "Geçersiz model yolu.",
                "assets/ altındaki bir model yolunu kullanın.",
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let bytes = self.read_file(path).map_err(|_| {
            fail(
                path,
                "MODEL_MISSING",
                "Model dosyasına erişilemedi.",
                "Dosya adını, izinleri ve oyun paketini kontrol edin.",
            )
        })?;
        #[cfg(target_arch = "wasm32")]
        let bytes = {
            if let Some(doc) = self.waiting.remove(path) {
                return Ok(Some(doc));
            }
            if self.missing.contains(path) {
                return Err(fail(
                    path,
                    "MODEL_MISSING",
                    "Model dosyasına erişilemedi.",
                    "Dosya adını, izinleri ve oyun paketini kontrol edin.",
                ));
            }
            let Some(data) = self.files.get(path) else {
                if !self.requests.iter().any(|p| p == path) {
                    self.requests.push(path.into());
                }
                return Ok(None);
            };
            data
        };
        if path == crate::stream::SOURCE {
            self.valley_bytes = self.valley_bytes.saturating_add(bytes.len() as u32);
        }
        Document::parse(path, bytes.as_slice()).map(Some)
    }

    #[cfg(target_arch = "wasm32")]
    fn queue_images_and_buffers(&mut self, doc: &Document) -> bool {
        let mut pending = false;
        for file in &doc.sidecars {
            if !self.files.contains_key(&file.path) && !self.missing.contains(&file.path) {
                pending = true;
                if !self.requests.contains(&file.path) {
                    self.requests.push(file.path.clone());
                }
            }
        }
        pending
    }

    // Bir HTTP turu için oyun saatini veya kamera geçmişini ilerletme.
    // Sonuç ve hata tanısı çizim anında olağan yükleyiciden gelecek.
    #[cfg(all(feature = "diagnostics", target_arch = "wasm32"))]
    pub(crate) fn diagnostic_queue(&mut self, shape: &crate::scene::Shape) {
        let Some(path) = super::model_path(shape) else {
            return;
        };
        if self.meshes.contains_key(shape) || self.failures.contains(shape) {
            return;
        }
        if path == crate::stream::SOURCE && !self.full_valley {
            self.valley_active = true;
            let base = crate::stream::BASE;
            if !self.files.contains_key(base) && !self.requests.iter().any(|p| p == base) {
                self.requests.push(base.into());
            }
        }
        if let Ok(Some(doc)) = self.document(path) {
            self.queue_images_and_buffers(&doc);
            self.waiting.insert(path.into(), doc);
        }
    }

    fn decode(&mut self, path: &str) -> Result<Option<(Vec<Mesh>, Report)>, Report> {
        let Some(doc) = self.document(path)? else {
            return Ok(None);
        };
        #[cfg(target_arch = "wasm32")]
        {
            if self.queue_images_and_buffers(&doc) {
                self.waiting.insert(path.into(), doc);
                return Ok(None);
            }
        }
        #[cfg(any(feature = "diagnostics", all(feature = "editor", target_os = "macos")))]
        self.model_inputs.insert(
            path.into(),
            std::iter::once(path.to_string())
                .chain(doc.sidecars.iter().map(|f| f.path.clone()))
                .collect(),
        );
        doc.resolve(path, |file| {
            #[cfg(target_arch = "wasm32")]
            {
                self.files.get(file).cloned()
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.read_file(file).ok()
            }
        })
        .map(Some)
    }

    pub(super) fn read(&mut self, path: &str) -> Result<Option<Vec<Mesh>>, String> {
        let (meshes, report) = match self.decode(path) {
            Ok(Some(data)) => data,
            Ok(None) => return Ok(None),
            Err(report) => {
                let error = report.summary();
                self.reports.insert(path.into(), report.json());
                return Err(error);
            }
        };
        let data = report.json();
        self.reports.insert(path.into(), data);
        Ok(Some(meshes))
    }
}

/// Dosyayı gerçekten çözer. GPU gerektirmez, dosyayı veya sahneyi değiştirmez.
#[cfg(not(target_arch = "wasm32"))]
pub fn check_model(path: &str) -> Value {
    let mut assets = Assets::default();
    let meshes = assets.read(path);
    let mut data = assets
        .reports
        .remove(path)
        .expect("Yerel yükleme eşzamanlıdır");
    // Yalnız çevrimdışı inceleme kamerası için. Normal yükleme köşeleri tekrar gezmez.
    if let Ok(Some(meshes)) = meshes {
        let mut min = glam::Vec3::splat(f32::INFINITY);
        let mut max = -min;
        for v in meshes.iter().flat_map(|m| &m.vertices) {
            let p = glam::Vec3::from(v.position);
            min = min.min(p);
            max = max.max(p);
        }
        if min.is_finite() && max.is_finite() {
            data["bounds"] = Value::Array(
                [min, max]
                    .map(|p| Value::Array(p.to_array().map(Value::from).to_vec()))
                    .to_vec(),
            );
        }
    }
    data
}

#[cfg(all(target_os = "macos", feature = "editor"))]
pub struct ProjectInputs {
    pub files: Vec<String>,
    pub emitters: Vec<String>,
}

#[cfg(all(target_os = "macos", feature = "editor"))]
pub fn project_inputs(root: &std::path::Path, path: &str) -> Result<ProjectInputs, String> {
    let source = crate::editor_scene::project_file(root, path)?;
    let bytes = std::fs::read(source).map_err(|e| e.to_string())?;
    let d = Document::parse(path, &bytes).map_err(|_| format!("Geçersiz glTF · {path}"))?;
    // Expose only names reachable by the same default scene as mesh::load.
    // Never read buffers, images or other project paths to build a selector.
    let mut names = std::collections::BTreeSet::new();
    let mut visited = std::collections::HashSet::new();
    if let Some(scene) = d.gltf.default_scene().or_else(|| d.gltf.scenes().next()) {
        let mut stack = scene.nodes().collect::<Vec<_>>();
        while let Some(node) = stack.pop() {
            if !visited.insert(node.index()) {
                continue;
            }
            stack.extend(node.children());
            if let Some(mesh) = node.mesh() {
                for part in mesh.primitives() {
                    let m = part.material();
                    if m.emissive_strength().unwrap_or(1.) > 0.
                        && m.emissive_factor().iter().any(|&v| v > 0.)
                        && let Some(name) = m.name()
                        && !name.trim().is_empty()
                    {
                        names.insert(name.to_owned());
                    }
                }
            }
        }
    }
    Ok(ProjectInputs {
        files: d.sidecars.into_iter().map(|s| s.path).collect(),
        emitters: names.into_iter().collect(),
    })
}
