//! UI13 görünürlük kaydının şemasını ve kalıcı kimlikleri doğrula.
use super::Preferences;
use crate::editor::level::local::LocalFile;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u8,
    filters: Preferences,
}

pub(super) struct Store(Result<LocalFile, String>);

impl Store {
    pub(super) fn open(root: &Path, project: &str, scene: &str) -> (Self, Preferences) {
        Self::load(LocalFile::open(root, project, scene, "visibility-v1"))
    }

    fn load(file: LocalFile) -> (Self, Preferences) {
        match Self::decode(&file) {
            Ok(filters) => (Self(Ok(file)), filters),
            Err(e) => (Self(Err(e)), Preferences::default()),
        }
    }

    fn decode(file: &LocalFile) -> Result<Preferences, String> {
        let Some(data) = file.data()? else {
            return Ok(Preferences::default());
        };
        let record: Record = serde_json::from_slice(data).map_err(|e| e.to_string())?;
        if record.schema != 1 || !record.filters.valid() {
            return Err("Geçersiz görünüm kaydı / Invalid visibility settings".into());
        }
        Ok(record.filters)
    }

    pub(super) fn warning(&self) -> Option<&str> {
        self.0.as_ref().err().map(String::as_str)
    }

    pub(super) fn save(&mut self, filters: &Preferences) -> Result<(), String> {
        let file = self.0.as_mut().map_err(|e| e.clone())?;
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
        file.write(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::level::tests::sandbox;
    use std::fs;

    #[test]
    fn a_placement_only_acquires_persistent_filters_on_scene_save() {
        use super::super::{FilterAction, Level, Node, files};
        let root = sandbox("ui13-placements");
        files::create(&root, "main").unwrap();
        let path = root.join("mock-preferences.json");
        let mut level = Level::open(&root, "main").unwrap();
        level.visibility.store = Store::load(LocalFile::at(Some(path.clone()))).0;
        level.current.add("group", Node::default());
        let id = level.current.selected.clone().unwrap();
        level.change_filter(FilterAction::HideSelected);
        level.save_filters();
        assert!(!path.exists());
        level.save().unwrap();
        assert!(
            Store::load(LocalFile::at(Some(path.clone())))
                .1
                .hidden
                .contains(&id)
        );
        level.current.doc.nodes.retain(|n| n.id != id);
        level.save_filters();
        assert!(
            Store::load(LocalFile::at(Some(path.clone())))
                .1
                .hidden
                .contains(&id)
        );
        level.save().unwrap();
        assert!(!path.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_settings_and_writes_from_another_window_are_preserved() {
        let base = sandbox("ui13-path");
        let a = base.join("settings.json");
        let load = || Store::load(LocalFile::at(Some(a.clone())));
        let (mut first, _) = load();
        let (mut second, _) = load();
        let mut rules = Preferences::default();
        rules.hidden.insert("cube".into());
        first.save(&rules).unwrap();
        assert_eq!(
            fs::read_to_string(&a).unwrap(),
            r#"{"schema":1,"filters":{"hidden":["cube"],"locked":[]}}"#
        );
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
