//! One small project-local checkpoint. Only the standalone player owns a store.
//! No user-supplied paths and no I/O while a reload candidate is being validated.
use std::{
    fs::{self, OpenOptions},
    io::{self, ErrorKind, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

pub(crate) struct Slot(PathBuf);

impl Slot {
    pub fn project() -> Option<Self> {
        let id = fs::read_to_string("game-id.txt").ok()?;
        let base = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
        Self::new(&base, &id)
    }

    pub(crate) fn new(base: &Path, id: &str) -> Option<Self> {
        if !base.is_absolute()
            || !(1..=63).contains(&id.len())
            || !id.as_bytes()[0].is_ascii_lowercase()
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return None;
        }
        Some(Self(base.join("Luma").join(id)))
    }

    fn check(&self) -> io::Result<PathBuf> {
        let path = self.0.join("save.json");
        for item in [self.0.parent().unwrap(), &self.0, &path] {
            match fs::symlink_metadata(item) {
                Ok(meta)
                    if if item == path {
                        meta.is_file()
                    } else {
                        meta.is_dir()
                    } =>
                {
                    ()
                }
                Ok(_) => return Err(io::Error::other("Unexpected save path type")),
                Err(e) if e.kind() == ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
        }
        Ok(path)
    }

    // None means unavailable. An empty string is an empty slot. Invalid records
    // are reported to the game, never silently cleared or passed to the parser.
    pub fn read(&self) -> Option<String> {
        let path = self.check().ok()?;
        match fs::metadata(&path) {
            Err(e) if e.kind() == ErrorKind::NotFound => Some(String::new()),
            Err(_) => None,
            Ok(meta) if meta.len() == 0 || meta.len() > 16_384 => Some("invalid".into()),
            Ok(_) => {
                let bytes = fs::read(path).ok()?;
                Some(
                    String::from_utf8(bytes)
                        .ok()
                        .filter(|s| s.len() <= 16_384 && !s.contains('\0') && !s.is_empty())
                        .unwrap_or_else(|| "invalid".into()),
                )
            }
        }
    }

    pub fn commit(&self, json: &str) -> io::Result<()> {
        let path = self.check()?;
        if json.is_empty() {
            return match fs::remove_file(path) {
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                result => result,
            };
        }
        fs::create_dir_all(&self.0)?;
        // The old file remains readable until a complete sibling can replace it.
        let tmp = self.0.join(format!(".save-{}.tmp", std::process::id()));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)?;
        let result = file
            .write_all(json.as_bytes())
            .and_then(|()| file.sync_all())
            .and_then(|()| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_failure_keeps_the_previous_slot_and_never_follows_a_link() {
        let base = std::env::temp_dir().join(format!(
            "luma-k1-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        for bad in [
            "",
            "../test",
            "a/b",
            "A",
            "-slot",
            "a.json",
            &"a".repeat(64),
        ] {
            assert!(Slot::new(&base, bad).is_none());
        }
        let a = Slot::new(&base, "game-a").unwrap();
        let b = Slot::new(&base, "game-b").unwrap();
        assert_eq!(a.read().as_deref(), Some(""));
        assert!(!base.exists());
        let record = r#"{"visited":"Kıyı 🪵"}"#;
        a.commit(record).unwrap();
        assert_eq!(a.read().as_deref(), Some(record));
        assert_eq!(b.read().as_deref(), Some(""));
        let busy = a.0.join(format!(".save-{}.tmp", std::process::id()));
        fs::write(&busy, "busy").unwrap();
        assert!(a.commit("{}").is_err());
        assert_eq!(a.read().as_deref(), Some(record));
        assert_eq!(fs::read_to_string(&busy).unwrap(), "busy");
        std::os::unix::fs::symlink(&a.0, &b.0).unwrap();
        assert_eq!(b.read(), None);
        assert!(b.commit("").is_err());
        assert_eq!(a.read().as_deref(), Some(record));
        fs::remove_file(busy).unwrap();
        a.commit("{}").unwrap();
        assert_eq!(a.read().as_deref(), Some("{}"));
        for bytes in [vec![], vec![b' '; 16_385], vec![255], vec![0]] {
            fs::write(a.0.join("save.json"), bytes).unwrap();
            assert_eq!(a.read().as_deref(), Some("invalid"));
        }
        a.commit("").unwrap();
        a.commit("").unwrap();
        assert_eq!(a.read().as_deref(), Some(""));
        fs::remove_dir_all(base).unwrap();
    }
}
