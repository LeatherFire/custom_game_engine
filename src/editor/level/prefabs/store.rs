//! UI16 · Kaynaklar projeye aittir. Oyun yalnızca sahnedeki nesneleri okur.
use super::*;
use luma_engine::document::valid_id;
use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
};

const SUFFIX: &str = ".luma.prefab.json";

fn name(key: &str) -> Result<String, String> {
    if !valid_id(key) {
        return Err("Geçersiz şablon adı / Invalid prefab key · A–Z, a–z, 0–9, _ -".into());
    }
    Ok(format!("prefabs/{key}{SUFFIX}"))
}

// Menü açılırken model ve lisansları tekrar yükleme. Geçersiz dosya
// türlerini, geçici dosyaları ve dizin bağlantılarını izleme.
pub(super) fn list(source: &Source) -> Result<Vec<String>, String> {
    let dir = source.root.join("prefabs");
    if !source.root.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err("Geçersiz proje dizini / Invalid project folder".into());
    }
    match dir.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Ok(m) if m.is_dir() => {}
        _ => return Err("Geçersiz prefabs dizini / Invalid prefabs folder".into()),
    }
    let mut keys = Vec::new();
    let mut seen = HashSet::new();
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let file = entry.file_name();
        if let Some(key) = file.to_str().and_then(|s| s.strip_suffix(SUFFIX))
            && valid_id(key)
            && entry.file_type().map_err(|e| e.to_string())?.is_file()
        {
            if !seen.insert(key.to_ascii_lowercase()) {
                return Err(format!("Yinelenen şablon / Duplicate prefab · {key}"));
            }
            keys.push(key.to_owned());
        }
    }
    keys.sort_unstable();
    Ok(keys)
}

fn check(source: &Source, doc: &Document) -> Result<(), String> {
    if doc.fog.is_some() || doc.nodes.iter().filter(|n| n.parent.is_none()).count() != 1 {
        return Err("Şablon tek köklü ve sis ayarsız olmalı / Use one root and omit fog".into());
    }
    for n in &doc.nodes {
        if n.prefab.is_some() || n.scatter.is_some() || n.camera.is_some() || n.sun.is_some() {
            return Err(format!(
                "Şablonda desteklenmeyen bileşen / Unsupported prefab component · {}",
                n.id
            ));
        }
    }
    source.check(doc, true)
}

pub(super) fn validate(source: &Source, doc: &Document) -> Result<(), String> {
    check(source, doc)?;
    files::pretty(doc).map(drop)
}

pub(super) fn read(source: &Source, key: &str) -> Result<(Document, Vec<u8>), String> {
    let file = name(key)?;
    // Harf büyüklüğünü ayırt etmeyen disklerde bile aynı bağlantıyı izle.
    if !list(source)?.iter().any(|k| k == key) {
        return Err(format!("Şablon bulunamadı / Missing prefab · {key}"));
    }
    let bytes = files::read(&source.root, &file)?;
    let doc = serde_json::from_slice(&bytes).map_err(|e| format!("{file} · {e}"))?;
    check(source, &doc)?;
    Ok((doc, bytes))
}

pub(super) fn write(
    source: &Source,
    key: &str,
    doc: &Document,
    previous: Option<&[u8]>,
) -> Result<(), String> {
    let file = name(key)?;
    check(source, doc)?;
    let bytes = files::pretty(doc)?;
    let _project = source.lock_project()?;
    source.check_manifest()?;
    let keys = list(source)?;
    if let Some(before) = previous {
        if !keys.iter().any(|k| k == key) {
            return Err(format!("Şablon bulunamadı / Missing prefab · {key}"));
        }
        return files::replace(&source.root, &file, before, &bytes, || {
            source.check_manifest()
        });
    }
    if keys.iter().any(|k| k.eq_ignore_ascii_case(key)) {
        return Err(format!("Şablon zaten var / Prefab already exists · {key}"));
    }
    let dir = source.root.join("prefabs");
    if !dir.exists() {
        fs::create_dir(&dir).map_err(|e| e.to_string())?;
    }
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err("Geçersiz prefabs dizini / Invalid prefabs folder".into());
    }
    // Dosya tamamlanana kadar listede görünmez. Bu arada başka bir
    // uygulama aynı adı oluşturursa hard_link üzerine yazmadan durur.
    let path = source.root.join(file);
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = File::create_new(&tmp).map_err(|e| e.to_string())?;
    let result = (|| {
        f.write_all(&bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?;
        source.check_manifest()?;
        fs::hard_link(&tmp, &path).map_err(|e| e.to_string())
    })();
    let _ = fs::remove_file(&tmp);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::level::tests::sandbox;
    use luma_engine::document::{MAX_BYTES, PrefabLink};

    fn fixture(label: &str, run: impl FnOnce(&Source, Document)) {
        let root = sandbox(label);
        files::create(&root, "main").unwrap();
        let source = Source::open(&root, "main").unwrap();
        let doc = Document::parse(
            r#"{"schema":1,"nodes":[
            {"id":"seat","parent":"group","mesh":"box","body":{}},
            {"id":"group","transform":{"position":[2,3,-4],"rotation":[0,1.57,0],"scale":[2,2,2]}}
        ]}"#,
        )
        .unwrap();
        run(&source, doc);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sorted_project_sources_preserve_transforms_and_stale_writes_fail() {
        fixture("prefab-save", |s, mut doc| {
            let scene = s.root.join("scenes/main.luma.scene.json");
            let original = fs::read(&scene).unwrap();
            assert!(list(s).unwrap().is_empty());
            assert!(!s.root.join("prefabs").exists());
            for key in ["room", "corner-1"] {
                write(s, key, &doc, None).unwrap();
            }
            fs::write(s.root.join("prefabs/draft.tmp"), b"").unwrap();
            assert_eq!(list(s).unwrap(), ["corner-1", "room"]);
            let (saved, before) = read(s, "room").unwrap();
            assert_eq!(saved, doc);
            assert!(write(s, "ROOM", &doc, None).is_err());
            assert!(write(s, "room", &doc, None).is_err());
            assert!(read(s, "ROOM").is_err());
            doc.nodes[0].name = "Koltuk".into();
            write(s, "room", &doc, Some(&before)).unwrap();
            assert!(write(s, "room", &saved, Some(&before)).is_err());
            let (updated, bytes) = read(s, "room").unwrap();
            assert_eq!(updated, doc);
            assert_eq!(fs::read(scene).unwrap(), original);
            fs::write(s.root.join("Game.json"), "{}").unwrap();
            assert!(write(s, "room", &saved, Some(&bytes)).is_err());
            assert!(write(s, "new", &doc, None).is_err());
            assert_eq!(fs::read(s.root.join(name("room").unwrap())).unwrap(), bytes);
        });
    }

    #[test]
    fn invalid_hierarchies_and_unsupported_components_leave_no_file() {
        fixture("prefab-invalid", |s, doc| {
            let reject = |change: fn(&mut Document)| {
                let mut bad = doc.clone();
                change(&mut bad);
                assert!(validate(s, &bad).is_err());
                assert!(write(s, "bad", &bad, None).is_err());
            };
            reject(|d| d.nodes.clear());
            reject(|d| d.schema = 2);
            reject(|d| d.fog = Some(false));
            reject(|d| d.nodes[0].parent = None);
            reject(|d| d.nodes[0].parent = Some("missing".into()));
            reject(|d| d.nodes[0].camera = Some(Default::default()));
            reject(|d| d.nodes[1].sun = Some(luma_engine::document::Sun { intensity: 1. }));
            reject(|d| d.nodes[1].scatter = Some(Default::default()));
            reject(|d| d.nodes[0].mesh = Some(Mesh::Model("assets/missing.glb".into())));
            reject(|d| {
                d.nodes[1].prefab = Some(Box::new(PrefabLink {
                    schema: 1,
                    source: "nested".into(),
                    members: [("group".into(), "group".into())].into(),
                    base: vec![d.nodes[1].clone()],
                }))
            });
            assert!(!s.root.join("prefabs").exists());
        });
    }

    #[test]
    fn declared_assets_still_require_a_license_inside_the_project() {
        fixture("prefab-license", |s, mut doc| {
            let manifest = s.root.join("Game.json");
            let mut game: serde_json::Value =
                serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
            game["assets"] =
                serde_json::json!([{"path":"assets/voice.wav","license":"licenses/source.txt"}]);
            fs::write(manifest, serde_json::to_vec(&game).unwrap()).unwrap();
            let s = Source::open(&s.root, "main").unwrap();
            doc.nodes[0].sound = Some(luma_engine::document::Sound {
                path: "assets/voice.wav".into(),
                looping: false,
            });
            fs::create_dir(s.root.join("assets")).unwrap();
            fs::create_dir(s.root.join("licenses")).unwrap();
            fs::write(s.root.join("assets/voice.wav"), b"dummy").unwrap();
            let license = s.root.join("licenses/source.txt");
            fs::write(&license, " ").unwrap();
            assert!(write(&s, "voice", &doc, None).is_err());
            fs::write(&license, "Test").unwrap();
            write(&s, "voice", &doc, None).unwrap();
            fs::remove_file(license).unwrap();
            assert!(read(&s, "voice").is_err());
        });
    }

    #[test]
    fn refuse_escapes_symlinks_and_oversize_sources() {
        use std::os::unix::fs::symlink;
        fixture("prefab-path", |s, doc| {
            for key in ["", "../x", "/tmp", "a/b", "a.b", "ş", "-x", &"x".repeat(81)] {
                assert!(write(s, key, &doc, None).is_err());
                assert!(read(s, key).is_err());
            }
            let dir = s.root.join("prefabs");
            symlink(s.root.join("scenes"), &dir).unwrap();
            assert!(list(s).is_err());
            assert!(write(s, "x", &doc, None).is_err());
            fs::remove_file(&dir).unwrap();
            fs::create_dir(&dir).unwrap();
            let path = dir.join("x.luma.prefab.json");
            let target = s.root.join("outside");
            let bytes = files::pretty(&doc).unwrap();
            fs::write(&target, &bytes).unwrap();
            symlink(&target, &path).unwrap();
            assert!(read(s, "x").is_err());
            assert!(write(s, "x", &doc, Some(&bytes)).is_err());
            assert!(write(s, "x", &doc, None).is_err());
            assert!(path.is_symlink());
            assert_eq!(fs::read(target).unwrap(), bytes);
            fs::remove_file(&path).unwrap();
            File::create(&path)
                .unwrap()
                .set_len(MAX_BYTES as u64 + 1)
                .unwrap();
            assert!(read(s, "x").is_err());
            assert!(write(s, "x", &doc, Some(&bytes)).is_err());
            assert_eq!(path.metadata().unwrap().len(), MAX_BYTES as u64 + 1);
        });
    }
}
