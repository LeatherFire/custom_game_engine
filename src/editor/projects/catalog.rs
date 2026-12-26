//! Kullanıcıya ait son projeler. Buradan okunan hiçbir kayda otomatik güvenilmez.
use super::Lang;
use serde::{Deserialize, Serialize};
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Project {
    pub path: PathBuf,
    pub title: String,
    pub language: String,
    pub id: String,
}

#[derive(Deserialize)]
struct Manifest {
    schema: u32,
    title: String,
    id: String,
    language: String,
    assets: Vec<serde_json::Value>,
}

pub(super) fn read_small(path: &Path) -> io::Result<Vec<u8>> {
    const MAX: u64 = 2 * 1024 * 1024;
    let info = path.symlink_metadata()?;
    if !info.is_file() || info.len() > MAX {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::with_capacity(info.len() as usize);
    File::open(path)?.take(MAX + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

pub(super) fn valid_name(name: &str) -> bool {
    name.chars().next().is_some_and(char::is_alphanumeric)
        && name.trim() == name
        && name.chars().count() <= 80
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " _-".contains(c))
}

impl Project {
    pub fn open(folder: &Path, lang: Lang) -> Result<Self, String> {
        let invalid = || {
            lang.t(
                "Geçerli bir Game.json bulunan oyun klasörü seçin.",
                "Choose a game directory with a valid Game.json.",
            )
            .to_owned()
        };
        let path = if folder.file_name().is_some_and(|s| s == "Game.json") {
            folder.parent().ok_or_else(invalid)?
        } else {
            folder
        };
        if !path.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
            return Err(invalid());
        }
        let root = path.canonicalize().map_err(|_| invalid())?;
        let bytes = read_small(&root.join("Game.json")).map_err(|_| invalid())?;
        let m: Manifest = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if m.schema != 1 {
            return Err(lang
                .t(
                    "Bu editör Game.json şema 1 gerektirir. Dosya korundu.",
                    "This editor needs Game.json schema 1. The file is unchanged.",
                )
                .into());
        }
        if !matches!(m.language.as_str(), "ts" | "rust")
            || !valid_name(&m.title)
            || m.id.len() > 63
            || !m.id.starts_with(|c: char| c.is_ascii_lowercase())
            || !m
                .id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            || root.to_str().is_none()
        {
            return Err(invalid());
        }
        let _ = m.assets; // Şemayı oku, dışarıdan bir varlık veya oyun modülü yükleme.
        Ok(Self {
            path: root,
            title: m.title,
            language: m.language,
            id: m.id,
        })
    }
    pub fn current(&self, lang: Lang) -> Result<(), String> {
        if Self::open(&self.path, lang)? != *self {
            return Err(lang
                .t(
                    "Klasördeki oyun değişti. Tekrar açın.",
                    "The project at this path changed. Open it again.",
                )
                .into());
        }
        Ok(())
    }
    pub fn entry(&self) -> &'static str {
        if self.language == "rust" {
            "src/lib.rs"
        } else {
            "src/main.ts"
        }
    }
    pub fn label(&self) -> &'static str {
        if self.language == "rust" {
            "Rust"
        } else {
            "TypeScript"
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Recent {
    pub project: Project,
    pub pinned: bool,
}

pub(super) struct Catalog {
    file: PathBuf,
    original: Option<Vec<u8>>,
    pub items: Vec<Recent>,
    pub conflict: bool,
}

fn read(file: &Path) -> io::Result<Option<Vec<u8>>> {
    match read_small(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub(super) fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

pub(super) fn engine() -> Option<PathBuf> {
    if let Some(dir) = env::var_os("LUMA_ENGINE_ROOT") {
        return PathBuf::from(dir).canonicalize().ok();
    }
    engine_for(&env::current_dir().ok()?)
}

pub(super) fn engine_for(dir: &Path) -> Option<PathBuf> {
    if dir.ends_with("Contents/Resources") {
        let parent = dir.ancestors().nth(3)?;
        let root = parent.parent()?;
        // Sadece iki bilinen paket yerleşimi. Rastgele üst dizinleri tarama.
        if parent.ends_with("Mac") {
            return Some(root.join("Engine"));
        }
        if parent.ends_with("output") {
            return Some(root.to_owned());
        }
        return None;
    }
    dir.join("scripts/projects/hub.mjs")
        .is_file()
        .then(|| dir.to_owned())
}

pub(super) fn validate_engine(root: &Path, l: Lang) -> Result<(), String> {
    let valid = root.is_absolute()
        && root.join("scripts/projects/hub.mjs").is_file()
        && root.join("scripts/luma.mjs").is_file()
        && root.join("Cargo.lock").is_file();
    if !valid {
        return Err(l
            .t(
                "Ayarlarda Luma motor klasörünü seçin.",
                "Select the Luma engine directory in Settings.",
            )
            .into());
    }
    let cargo = read_small(&root.join("Cargo.toml")).unwrap_or_default();
    let cargo = String::from_utf8_lossy(&cargo);
    let package = cargo
        .split("[package]")
        .nth(1)
        .unwrap_or("")
        .split('[')
        .next()
        .unwrap_or("");
    if !package
        .lines()
        .any(|s| s.trim() == "name = \"luma-engine\"")
        || !package
            .lines()
            .any(|s| s.trim() == concat!("version = \"", env!("CARGO_PKG_VERSION"), "\""))
    {
        return Err(l
            .t(
                "Editör ve motor sürümleri farklı. Kaynaklara dokunulmadı.",
                "Engine version mismatch. Project sources are unchanged.",
            )
            .into());
    }
    Ok(())
}

impl Catalog {
    pub fn new() -> Self {
        let file = env::var_os("LUMA_EDITOR_PROJECTS")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                home().join("Library/Application Support/Luma/Editor/projects-v1.json")
            });
        Self::load(file)
    }
    pub fn load(file: PathBuf) -> Self {
        let source = read(&file);
        let mut conflict = source.is_err();
        let original = source.ok().flatten();
        let items = match &original {
            None => vec![],
            Some(bytes) => serde_json::from_slice::<Vec<Recent>>(bytes)
                .ok()
                .filter(|rows| rows.len() <= 100)
                .unwrap_or_else(|| {
                    conflict = true;
                    vec![]
                }),
        };
        Self {
            file,
            original,
            items,
            conflict,
        }
    }
    pub fn first_launch(&self) -> bool {
        self.original.is_none() && self.items.is_empty() && !self.conflict
    }
    pub fn add(&mut self, project: Project) {
        let mut pinned = false;
        self.items.retain(|item| {
            if item.project.path == project.path {
                pinned |= item.pinned && item.project.id == project.id;
                false
            } else {
                true
            }
        });
        self.items.insert(0, Recent { project, pinned });
        self.items.sort_by_key(|item| !item.pinned);
        if self.items.len() > 100 {
            // Preserve a newly opened item even when all 100 older rows were pinned.
            let slot = self.items.len() - 1;
            self.items.remove(if self.items[slot - 1].pinned {
                slot - 1
            } else {
                slot
            });
        }
    }
    pub fn save(&mut self) {
        if !self.conflict && self.try_save().is_err() {
            self.conflict = true;
        }
    }
    fn try_save(&mut self) -> io::Result<()> {
        if !self.file.is_absolute() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        fs::create_dir_all(self.file.parent().unwrap())?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.file.with_extension("lock"))?;
        lock.try_lock().map_err(|_| io::ErrorKind::WouldBlock)?;
        if read(&self.file)? != self.original {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        let next = serde_json::to_vec_pretty(&self.items)?;
        let staging = self
            .file
            .with_extension(format!("tmp-{}", std::process::id()));
        let mut file = File::create_new(&staging)?;
        file.write_all(&next)?;
        file.sync_all()?;
        fs::rename(staging, &self.file)?;
        self.original = Some(next);
        Ok(())
    }
}
