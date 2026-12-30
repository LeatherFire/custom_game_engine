//! D1 dosyasından ayrı, bu Mac'te bir proje sahnesine ait kişisel ayarlar.
//! Şemayı çağıran araç doğrular. Burada istemeden üzerine yazmayı önlemek
//! için ilk okunan baytlar ve dosya yolu korunur.
use crate::editor::dock::Layout;
use luma_engine::{document::MAX_BYTES, editor_scene::revision};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

pub(in crate::editor::level) struct LocalFile {
    path: Option<PathBuf>,
    previous: Result<Option<Vec<u8>>, String>,
}

// Aynı Game.json kimliğiyle başka bir dizine kopyalanan proje ayrı kalır.
// UI13 kayıtları için kimlik baytlarını ve ayraçları değiştirme.
fn location(base: &Path, root: &Path, project: &str, scene: &str) -> PathBuf {
    let mut identity = root.as_os_str().as_encoded_bytes().to_vec();
    identity.push(0);
    identity.extend_from_slice(project.as_bytes());
    identity.push(0);
    identity.extend_from_slice(scene.as_bytes());
    base.join(format!("{}.json", revision(&identity)))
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
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    File::open(path)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(Some(bytes))
}

impl LocalFile {
    pub(in crate::editor::level) fn open(
        root: &Path,
        project: &str,
        scene: &str,
        folder: &str,
    ) -> Self {
        let path = Layout::path()
            .zip(root.canonicalize().ok())
            .map(|(file, root)| location(&file.with_file_name(folder), &root, project, scene));
        Self::load(path)
    }

    #[cfg(test)]
    pub(in crate::editor::level) fn at(path: Option<PathBuf>) -> Self {
        Self::load(path)
    }

    fn load(path: Option<PathBuf>) -> Self {
        let previous = match &path {
            Some(path) => read(path).map_err(|e| e.to_string()),
            None => Ok(None),
        };
        Self { path, previous }
    }

    pub(in crate::editor::level) fn data(&self) -> Result<Option<&[u8]>, String> {
        self.previous
            .as_ref()
            .map(Option::as_deref)
            .map_err(Clone::clone)
    }

    pub(in crate::editor::level) fn write(&mut self, next: Option<Vec<u8>>) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Err("Yerel ayar dizini yok / No settings directory".into());
        };
        let previous = self.previous.as_ref().map_err(Clone::clone)?;
        if previous == &next {
            return Ok(());
        }
        if next.as_ref().is_some_and(|bytes| bytes.len() > MAX_BYTES) {
            return Err("Ayar dosyası çok büyük / Settings file too large".into());
        }
        let parent = path.parent().unwrap();
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        // Kilit dosyası, atomik değişim sırasında yerinde kalır. İşlem
        // kapanırsa işletim sistemi kilidi bırakır.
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
    fn local_settings_keep_filters_and_selections_for_different_projects_and_scenes_apart() {
        let base = sandbox("local-file-path");
        let make = |folder, root: &str, project, scene| {
            location(&base.join(folder), Path::new(root), project, scene)
        };
        let filters = make("visibility-v1", "/one", "game", "main");
        let sets = make("selections-v1", "/one", "game", "main");
        for other in [
            make("visibility-v1", "/two", "game", "main"),
            make("visibility-v1", "/one", "other", "main"),
            make("visibility-v1", "/one", "game", "Main"),
            sets.clone(),
        ] {
            assert_ne!(filters, other);
        }
        LocalFile::at(Some(filters.clone()))
            .write(Some(vec![1]))
            .unwrap();
        let mut file = LocalFile::at(Some(sets.clone()));
        assert_eq!(file.data().unwrap(), None);
        file.write(Some(vec![2])).unwrap();
        assert_eq!(file.data().unwrap(), Some([2].as_slice()));
        file.write(None).unwrap();
        assert!(!sets.exists());
        assert_eq!(fs::read(&filters).unwrap(), [1]);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn oversized_and_linked_local_files_cannot_be_replaced() {
        let base = sandbox("local-file-invalid");
        let target = base.join("record.json");
        let link = base.join("other.json");
        fs::write(&target, b"old").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let mut linked = LocalFile::at(Some(link.clone()));
        assert!(linked.data().is_err());
        assert!(linked.write(Some(vec![7])).is_err());
        assert!(link.is_symlink());
        let mut normal = LocalFile::at(Some(target.clone()));
        assert!(normal.write(Some(vec![1; MAX_BYTES + 1])).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"old");
        File::create(&target)
            .unwrap()
            .set_len(MAX_BYTES as u64 + 1)
            .unwrap();
        let mut large = LocalFile::at(Some(target.clone()));
        assert!(large.data().is_err());
        assert!(large.write(None).is_err());
        assert_eq!(target.metadata().unwrap().len(), MAX_BYTES as u64 + 1);
        fs::remove_dir_all(base).unwrap();
    }
}
