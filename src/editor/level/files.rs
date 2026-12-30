//! Proje koduna dokunmadan veri belgesini oku ve değiştir.
use luma_engine::{
    document::{Document, MAX_BYTES, valid_id},
    editor_scene::{project_file, project_inputs},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

pub(super) fn read(root: &Path, file: &str) -> Result<Vec<u8>, String> {
    let path = project_file(root, file)?;
    if path.metadata().map_err(|e| e.to_string())?.len() > MAX_BYTES as u64 {
        return Err(format!("Dosya çok büyük · {file}"));
    }
    fs::read(path).map_err(|e| e.to_string())
}

pub(in crate::editor) fn replace(
    root: &Path,
    name: &str,
    previous: &[u8],
    bytes: &[u8],
    check: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let path = project_file(root, name)?;
    let lock = File::open(&path).map_err(|e| e.to_string())?;
    lock.try_lock()
        .map_err(|_| format!("Başka bir kayıt işlemi sürüyor · {name}"))?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = File::create_new(&tmp).map_err(|e| e.to_string())?;
    let result = (|| {
        f.write_all(bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?;
        check()?;
        if read(root, name)? != previous {
            return Err(format!(
                "Dosya dışarıdan değişti, üzerine yazılmadı · {name}"
            ));
        }
        fs::rename(&tmp, &path).map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn list(root: &Path) -> Result<Vec<String>, String> {
    names(&manifest(root)?.1)
}

fn manifest(root: &Path) -> Result<(Vec<u8>, Value), String> {
    let bytes = read(root, "Game.json")?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if json["schema"] != 1
        || !json["assets"].is_array()
        || !matches!(json["language"].as_str(), Some("ts" | "rust"))
    {
        return Err("Game.json · sürüm 1 bekleniyor".into());
    }
    Ok((bytes, json))
}

fn names(game: &Value) -> Result<Vec<String>, String> {
    let Some(raw) = game.get("scenes") else {
        return Ok(Vec::new());
    };
    let names: Vec<String> = serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
    let mut seen = HashSet::new();
    if names.len() > 128
        || names
            .iter()
            .any(|k| !valid_id(k) || !seen.insert(k.to_ascii_lowercase()))
    {
        return Err("Game.json · geçersiz veya yinelenen sahne".into());
    }
    Ok(names)
}

/// Same allow-list and total budget as J01. Ignore drafts, and count the
/// incoming bytes instead of adding them to the file they replace.
fn budget(root: &Path, keys: &[String], current: &str, bytes: usize) -> Result<(), String> {
    let mut total = bytes as u64;
    for key in keys.iter().filter(|id| id.as_str() != current) {
        let file = format!("scenes/{key}.luma.scene.json");
        let size = project_file(root, &file)?
            .metadata()
            .map_err(|e| e.to_string())?
            .len();
        if size > MAX_BYTES as u64 {
            return Err(format!("Dosya çok büyük · {file}"));
        }
        total += size;
    }
    if total > 16 * 1024 * 1024 {
        return Err("Proje sahneleri toplam 16 MiB sınırını aşıyor".into());
    }
    Ok(())
}

pub(super) fn pretty<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    if bytes.len() > MAX_BYTES {
        return Err("Belge 4 MiB sınırını aşıyor".into());
    }
    Ok(bytes)
}

/// Yalnız açık bir kullanıcı işlemiyle. Eski oyunların kaynaklarına çağrı eklemez.
pub fn create(root: &Path, key: &str) -> Result<(), String> {
    let (previous, mut game) = manifest(root)?;
    let mut keys = names(&game)?;
    if !valid_id(key) || keys.len() >= 128 || keys.iter().any(|x| x.eq_ignore_ascii_case(key)) {
        return Err("Yeni bir sahne adı kullanın · A–Z, a–z, 0–9, _ -".into());
    }
    keys.push(key.to_string());
    game["scenes"] = serde_json::json!(keys);
    let data = pretty(&game)?;
    let template = Document::parse(
        r#"{"schema":1,"nodes":[
        {"id":"floor","mesh":"ground","body":{},"transform":{"scale":[32,1,32]}},
        {"id":"sun","sun":{"intensity":1},"transform":{"rotation":[-0.85,-0.5,0]}},
        {"id":"camera","camera":{"distance":8.5},"transform":{"position":[0,3,8],"rotation":[-0.28,0,0]}}
    ]}"#,
    )?;
    let bytes = pretty(&template)?;
    let dir = root.join("scenes");
    if !dir.exists() {
        fs::create_dir(&dir).map_err(|e| e.to_string())?;
    }
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err("Geçersiz scenes dizini".into());
    }
    let path = dir.join(format!("{key}.luma.scene.json"));
    let mut new = File::create_new(&path).map_err(|e| e.to_string())?;
    let result = new
        .write_all(&bytes)
        .and_then(|_| new.sync_all())
        .map_err(|e| e.to_string())
        .and_then(|_| {
            replace(root, "Game.json", &previous, &data, || {
                budget(root, &keys, key, bytes.len())
            })
        });
    if result.is_err() && fs::read(&path).ok().as_deref() == Some(bytes.as_slice()) {
        let _ = fs::remove_file(path);
    }
    result
}

pub struct Source {
    pub root: PathBuf,
    pub(super) project_id: String,
    pub key: String,
    pub title: String,
    pub models: Vec<String>,
    pub sounds: Vec<String>,
    pub baseline: Document,
    name: String,
    manifest: Vec<u8>,
    disk: Vec<u8>,
    licenses: BTreeMap<String, String>,
    emitters: std::cell::RefCell<BTreeMap<String, Vec<String>>>,
}
impl Source {
    pub fn open(root: &Path, key: &str) -> Result<Self, String> {
        let (manifest, game) = manifest(root)?;
        let keys = names(&game)?;
        if !keys.iter().any(|s| s == key) {
            return Err(format!("Game.json · sahne bulunamadı · {key}"));
        }
        let name = format!("scenes/{key}.luma.scene.json");
        let disk = read(root, &name)?;
        budget(root, &keys, key, disk.len())?;
        let baseline = Document::parse(std::str::from_utf8(&disk).map_err(|e| e.to_string())?)?;
        let mut licenses = BTreeMap::new();
        let mut models = Vec::new();
        let mut sounds = Vec::new();
        for a in game["assets"].as_array().unwrap() {
            let file = a["path"]
                .as_str()
                .filter(|x| x.starts_with("assets/"))
                .ok_or("Game.json · varlık yolu eksik")?;
            let notice = a["license"]
                .as_str()
                .filter(|x| x.starts_with("licenses/"))
                .ok_or("Game.json · lisans yolu eksik")?;
            if licenses
                .insert(file.to_owned(), notice.to_owned())
                .is_some()
            {
                return Err(format!("Yinelenen varlık · {file}"));
            }
            match file.to_lowercase().rsplit('.').next() {
                Some("glb" | "gltf") => models.push(file.to_owned()),
                Some("wav") => sounds.push(file.to_owned()),
                _ => {}
            }
        }
        let session = Self {
            root: root.into(),
            project_id: game["id"].as_str().unwrap_or_default().to_owned(),
            key: key.into(),
            name,
            manifest,
            disk,
            baseline,
            licenses,
            emitters: Default::default(),
            models,
            sounds,
            title: game["title"].as_str().unwrap_or(key).to_owned(),
        };
        session.check(&session.baseline, true)?;
        Ok(session)
    }
    pub fn emitters(&self, file: &str) -> Result<Vec<String>, String> {
        if !self.licenses.contains_key(file) {
            return Err(format!("Game.json · {file}"));
        }
        if let Some(list) = self.emitters.borrow().get(file) {
            return Ok(list.clone());
        }
        let names = project_inputs(&self.root, file)?.emitters;
        self.emitters
            .borrow_mut()
            .insert(file.to_owned(), names.clone());
        Ok(names)
    }
    pub fn body_emitters(
        &self,
        spec: &luma_engine::vehicle::VehicleSpec,
    ) -> Result<Vec<String>, String> {
        let mut names = Vec::new();
        for model in spec.body_models() {
            names.extend(self.emitters(model)?);
        }
        names.sort();
        names.dedup();
        Ok(names)
    }
    pub fn check(&self, doc: &Document, full: bool) -> Result<(), String> {
        doc.resolve()?;
        let mut seen = HashSet::new();
        for n in &doc.nodes {
            for file in n.assets() {
                let notice = self
                    .licenses
                    .get(file)
                    .ok_or_else(|| format!("{} · Game.json içinde bulunamadı · {file}", n.id))?;
                if !full || !seen.insert(file) {
                    continue;
                }
                if !std::str::from_utf8(&read(&self.root, notice)?)
                    .is_ok_and(|text| !text.trim().is_empty() && !text.contains('\0'))
                {
                    return Err(format!("Geçersiz lisans · {notice}"));
                }
                project_file(&self.root, file)?;
                if !file.to_ascii_lowercase().ends_with(".wav") {
                    let inputs = project_inputs(&self.root, file)?;
                    self.emitters
                        .borrow_mut()
                        .insert(file.to_owned(), inputs.emitters);
                    for path in inputs.files {
                        project_file(&self.root, &path)?;
                    }
                }
            }
            if let Some(spec) = &n.vehicle
                && let Some(lamps) = &spec.lamps
            {
                let names = self.body_emitters(spec)?;
                for key in lamps.materials() {
                    if !names.iter().any(|s| s == key) {
                        return Err(format!("{} · Işıklı malzeme bulunamadı · {key}", n.id));
                    }
                }
            }
        }
        Ok(())
    }
    pub fn accept_binding(&mut self, root: &Path, before: &[u8], after: Vec<u8>) {
        if self.root == root && self.manifest == before {
            self.manifest = after;
        }
    }
    // Only a project predating U06 has implicit driving controls. An
    // explicitly empty input object means the player has unbound all actions.
    pub fn bindings(&self) -> Result<Option<luma_engine::actions::Bindings>, String> {
        let game: serde_json::Value =
            serde_json::from_slice(&self.manifest).map_err(|e| e.to_string())?;
        game.get("input")
            .map(|_| luma_engine::actions::read(&game))
            .transpose()
    }
    pub(super) fn encoded(&self, next: &Document) -> Result<Vec<u8>, String> {
        super::write::update(&self.disk, &self.baseline, next)
    }
    pub(super) fn check_manifest(&self) -> Result<(), String> {
        if read(&self.root, "Game.json")? != self.manifest {
            return Err("Game.json dışarıdan değişti. Sahneyi yeniden açın.".into());
        }
        Ok(())
    }
    // Sahne ve şablon kayıtları aynı kısa kilidi kullanır.
    pub(super) fn lock_project(&self) -> Result<File, String> {
        let project =
            File::open(project_file(&self.root, "Game.json")?).map_err(|e| e.to_string())?;
        project
            .try_lock()
            .map_err(|_| "Başka bir proje kaydı sürüyor".to_string())?;
        Ok(project)
    }
    pub fn save(&mut self, next: &Document) -> Result<(), String> {
        self.check(next, true)?;
        let data = self.encoded(next)?;
        let _project = self.lock_project()?;
        replace(&self.root, &self.name, &self.disk, &data, || {
            self.check_manifest()?;
            let game = serde_json::from_slice(&self.manifest).map_err(|e| e.to_string())?;
            budget(&self.root, &names(&game)?, &self.key, data.len())
        })?;
        self.disk = data;
        self.baseline = next.clone();
        Ok(())
    }
}
