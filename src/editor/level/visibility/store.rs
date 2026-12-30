//! Only stable IDs are stored. A copy of a project at a different location
//! has its own preferences even if the manifest ID was copied with it.
use super::Preferences;
use crate::editor::dock::Layout;
use luma_engine::{document::MAX_BYTES, editor_scene::revision};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u8,
    filters: Preferences,
}

pub(super) struct Store {
    path: Option<PathBuf>,
    // Compare bytes while holding the per-scene lock. Never replace a file
    // that was unreadable, from a newer version or edited by another window.
    previous: Result<Option<Vec<u8>>, String>,
}

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !meta.is_file() || meta.len() > MAX_BYTES as u64 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    fs::read(path).map(Some)
}

fn location(base: &Path, root: &Path, project: &str, scene: &str) -> PathBuf {
    let mut identity = root.as_os_str().as_encoded_bytes().to_vec();
    identity.push(0);
    identity.extend_from_slice(project.as_bytes());
    identity.push(0);
    identity.extend_from_slice(scene.as_bytes());
    base.join(format!("{}.json", revision(&identity)))
}

impl Store {
    pub(super) fn open(root: &Path, project: &str, scene: &str) -> (Self, Preferences) {
        let path = Layout::path()
            .zip(root.canonicalize().ok())
            .map(|(file, root)| {
                location(&file.with_file_name("visibility-v1"), &root, project, scene)
            });
        Self::load(path)
    }

    fn load(path: Option<PathBuf>) -> (Self, Preferences) {
        let mut filters = Preferences::default();
        let previous = (|| {
            let Some(path) = &path else { return Ok(None) };
            let bytes = read(path).map_err(|e| e.to_string())?;
            if let Some(data) = bytes.as_deref() {
                let record: Record = serde_json::from_slice(data).map_err(|e| e.to_string())?;
                if record.schema != 1 || !record.filters.valid() {
                    return Err("Geçersiz görünüm kaydı / Invalid visibility settings".into());
                }
                filters = record.filters;
            }
            Ok(bytes)
        })();
        (Self { path, previous }, filters)
    }

    pub(super) fn warning(&self) -> Option<&str> {
        self.previous.as_ref().err().map(String::as_str)
    }

    pub(super) fn save(&mut self, filters: &Preferences) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Err("Yerel ayar dizini yok / No settings directory".into());
        };
        let previous = self.previous.as_ref().map_err(Clone::clone)?;
        let next = if filters.empty() {
            None
        } else {
            Some(
                serde_json::to_vec(&Record {
                    schema: 1,
                    filters: filters.clone(),
                })
                .map_err(|e| e.to_string())?,
            )
        };
        if previous == &next {
            return Ok(());
        }
        let parent = path.parent().unwrap();
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        // The lock file lives outside projects and is independent of the
        // data inode replaced by rename. No permanent lock after a crash.
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))
            .map_err(|e| e.to_string())?;
        lock.try_lock()
            .map_err(|_| "Ayarlar kullanımda / Settings busy")?;
        if read(path).map_err(|e| e.to_string())? != *previous {
            return Err(
                "Ayarlar başka pencerede değişti / Settings changed in another window".into(),
            );
        }
        if let Some(bytes) = next.as_deref() {
            let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
            let mut file = File::create_new(&tmp).map_err(|e| e.to_string())?;
            if let Err(e) = file
                .write_all(bytes)
                .and_then(|_| file.sync_all())
                .and_then(|_| fs::rename(&tmp, path))
            {
                let _ = fs::remove_file(tmp);
                return Err(e.to_string());
            }
        } else {
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        self.previous = Ok(next);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::level::tests::sandbox;

    #[test]
    fn a_placement_only_acquires_persistent_filters_on_scene_save() {
        use super::super::{FilterAction, Level, Node, files};
        let root = sandbox("ui13-placements");
        files::create(&root, "main").unwrap();
        let path = root.join("mock-preferences.json");
        let mut level = Level::open(&root, "main").unwrap();
        level.visibility.store = Store::load(Some(path.clone())).0;
        level.current.add("group", Node::default());
        let id = level.current.selected.clone().unwrap();
        level.change_filter(FilterAction::HideSelected);
        level.save_filters();
        assert!(!path.exists());
        level.save().unwrap();
        assert!(Store::load(Some(path.clone())).1.hidden.contains(&id));
        level.current.doc.nodes.retain(|n| n.id != id);
        level.save_filters();
        assert!(Store::load(Some(path.clone())).1.hidden.contains(&id));
        level.save().unwrap();
        assert!(!path.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn settings_never_cross_a_project_or_scene_and_cannot_clobber_another_window() {
        let base = sandbox("ui13-path");
        let make = |root: &str, project, scene| location(&base, Path::new(root), project, scene);
        let a = make("/one", "game", "main");
        for b in [
            make("/two", "game", "main"),
            make("/one", "other", "main"),
            make("/one", "game", "Main"),
        ] {
            assert_ne!(a, b);
        }
        let load = || Store::load(Some(a.clone()));
        let (mut first, _) = load();
        let (mut second, _) = load();
        let mut rules = Preferences::default();
        rules.hidden.insert("cube".into());
        first.save(&rules).unwrap();
        rules.locked.insert("floor".into());
        assert!(second.save(&rules).is_err());
        let (mut third, found) = load();
        assert!(found.hidden.contains("cube") && found.locked.is_empty());
        third.save(&Preferences::default()).unwrap();
        assert!(!a.exists());
        for malformed in [
            "{",
            r#"{"schema":2,"filters":{"hidden":[],"locked":[]}}"#,
            r#"{"schema":1,"filters":{"hidden":[".."],"locked":[]}}"#,
        ] {
            fs::write(&a, malformed).unwrap();
            let (mut store, empty) = load();
            assert!(empty.empty() && store.warning().is_some());
            assert!(store.save(&rules).is_err());
            assert_eq!(fs::read_to_string(&a).unwrap(), malformed);
        }
        fs::remove_dir_all(base).unwrap();
    }
}
