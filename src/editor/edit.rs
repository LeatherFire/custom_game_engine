//! UI03 · Source objects are immutable. Each undo record covers one gesture.
//! Only the small set of changed poses crosses the file boundary.
use super::theme::Lang;
pub(super) use luma_engine::editor_scene::Pose;
use luma_engine::{
    Engine,
    editor_scene::{Snapshot, revision},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy)]
pub(super) struct Change {
    pub pose: Pose,
    pub finished: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: u32,
    original: String,
    pose: Pose,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    scene: String,
    source: String,
    changes: Vec<Entry>,
}
#[derive(Clone, Copy)]
struct Step {
    id: u32,
    before: Pose,
    after: Pose,
}

#[derive(Default)]
pub(super) struct Session {
    scene: String,
    source: String,
    path: PathBuf,
    disk: Option<Vec<u8>>,
    generation: Option<(bool, u64)>,
    base: Snapshot,
    poses: BTreeMap<u32, Pose>,
    saved: BTreeMap<u32, Pose>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    preview: Option<Step>,
    blocked: bool,
}
type Result<T> = std::result::Result<T, String>;

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
pub(super) fn directory() -> PathBuf {
    if let Some(root) = std::env::var_os("LUMA_EDITOR_EDITS") {
        return PathBuf::from(root);
    }
    if std::env::current_exe()
        .is_ok_and(|path| path.parent().is_some_and(|p| p.ends_with("Contents/MacOS")))
    {
        return PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
            .join("Library/Application Support/Luma/Editor/Samples");
    }
    PathBuf::from(".luma/edits")
}

impl Session {
    pub fn dirty(&self) -> bool {
        self.poses != self.saved || self.preview.is_some()
    }
    pub fn can_save(&self) -> bool {
        !self.blocked && self.dirty()
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn blocked(&self) -> bool {
        self.blocked
    }
    pub fn pending(&self) -> bool {
        self.preview.is_some()
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    fn object(&self, id: u32) -> Option<&luma_engine::editor_scene::Instance> {
        self.base
            .objects
            .binary_search_by_key(&id, |o| o.id)
            .ok()
            .map(|i| &self.base.objects[i])
    }
    fn current(&self, id: u32) -> Option<Pose> {
        self.poses
            .get(&id)
            .copied()
            .or_else(|| self.object(id).map(|o| o.pose()))
    }
    pub fn target(&self, key: u64) -> Option<(u32, Pose)> {
        if self.blocked {
            return None;
        }
        let o = self
            .base
            .objects
            .iter()
            .find(|o| o.key() == key && o.editable())?;
        Some((o.id, self.current(o.id)?))
    }
    fn validate(&self, file: File) -> Option<BTreeMap<u32, Pose>> {
        if file.version != 1
            || file.scene != self.scene
            || (!file.changes.is_empty() && file.source != self.source)
        {
            return None;
        }
        let mut poses = BTreeMap::new();
        for e in file.changes {
            let obj = self.object(e.id)?;
            if !obj.accepts(e.pose)
                || obj.fingerprint() != e.original
                || poses.insert(e.id, e.pose).is_some()
            {
                return None;
            }
        }
        Some(poses)
    }
    fn file(&self) -> File {
        File {
            version: 1,
            scene: self.scene.clone(),
            source: self.source.clone(),
            changes: self
                .poses
                .iter()
                .map(|(&id, &pose)| Entry {
                    id,
                    original: self.object(id).unwrap().fingerprint(),
                    pose,
                })
                .collect(),
        }
    }
    fn open(
        &mut self,
        path: PathBuf,
        scene: &str,
        source: &str,
        base: Snapshot,
        lang: Lang,
    ) -> Result<()> {
        *self = Self {
            path,
            scene: scene.into(),
            source: source.into(),
            base,
            blocked: true,
            ..Self::default()
        };
        let disk = read(&self.path).map_err(|e| e.to_string())?;
        if let Some(bytes) = &disk {
            let error = lang.t(
                "Kayıt veya kaynak değişti. Düzenlemeler uygulanmadı. Dosyayı denetleyin.",
                "Invalid or outdated edits. Nothing applied. Check the file.",
            );
            self.poses = serde_json::from_slice(bytes)
                .ok()
                .and_then(|file| self.validate(file))
                .ok_or_else(|| format!("{} · {}", error, self.path.display()))?;
        }
        self.saved = self.poses.clone();
        self.disk = disk;
        self.blocked = false;
        Ok(())
    }
    // Apply every entry only after validating the whole document. hecs keys
    // are fresh on each load, never persisted and never looked up by name.
    pub fn bind(
        &mut self,
        engine: &mut Engine,
        scene: &str,
        source: &str,
        dir: &Path,
        lang: Lang,
    ) -> Result<bool> {
        let (sample, epoch, _) = engine.editor_scene_key();
        let generation = (sample, epoch);
        if self.generation == Some(generation) && self.scene == scene {
            return Ok(false);
        }
        engine.editor_prepare()?;
        let mut base = Snapshot::default();
        base.sync(engine);
        let path = dir.join(format!("{scene}.json"));
        let result = self.open(path, scene, source, base, lang);
        self.generation = Some(generation);
        result?;
        for (&id, &pose) in &self.poses {
            let obj = self.object(id).unwrap();
            engine.editor_transform(generation, obj.key(), id, pose)?;
        }
        Ok(true)
    }
    pub fn save(&mut self, lang: Lang) -> Result<()> {
        let bundle = fs::read("dist/game.js").map_err(|e| e.to_string())?;
        self.save_with_revision(&revision(&bundle), lang)
    }
    fn save_with_revision(&mut self, source: &str, lang: Lang) -> Result<()> {
        if self.pending() {
            return Err(lang
                .t("Önce sürüklemeyi tamamla.", "Finish dragging first.")
                .into());
        }
        if self.blocked || source != self.source {
            return Err(lang
                .t(
                    "Oyun kaynağı değişti. Yeniden açmadan kaydedilemez.",
                    "Game source changed. Reopen the scene before saving.",
                )
                .into());
        }
        let bytes = serde_json::to_vec_pretty(&self.file()).map_err(|e| e.to_string())?;
        let write = || -> io::Result<()> {
            let dir = self
                .path
                .parent()
                .ok_or_else(|| io::Error::other("Missing directory"))?;
            fs::create_dir_all(dir)?;
            let guard = fs::File::options()
                .write(true)
                .create(true)
                .truncate(false)
                .open(dir.join(".lock"))?;
            guard.try_lock()?;
            if read(&self.path)? != self.disk {
                return Err(io::Error::other(lang.t(
                    "Dosya dışarıdan değişti, üzerine yazılmadı.",
                    "File changed externally. Refusing to overwrite it.",
                )));
            }
            let tmp = self
                .path
                .with_extension(format!("{}.tmp", std::process::id()));
            let mut f = fs::File::create_new(&tmp)?;
            let result = f
                .write_all(&bytes)
                .and_then(|_| f.sync_all())
                .and_then(|_| fs::rename(&tmp, &self.path));
            if result.is_err() {
                let _ = fs::remove_file(tmp);
            }
            result
        };
        write().map_err(|e| format!("{} · {e}", self.path.display()))?;
        self.disk = Some(bytes);
        self.saved = self.poses.clone();
        Ok(())
    }
    fn put(&mut self, engine: &mut Engine, id: u32, pose: Pose) -> Result<u64> {
        let o = self.object(id).ok_or("Missing object")?;
        let key = o.key();
        if !o.accepts(pose) || self.blocked {
            return Err("Invalid transform".into());
        }
        engine.editor_transform(self.generation.ok_or("Stale scene")?, key, id, pose)?;
        if pose == o.pose() {
            self.poses.remove(&id);
        } else {
            self.poses.insert(id, pose);
        }
        Ok(key)
    }
    pub fn cancel(&mut self, engine: &mut Engine) -> Result<()> {
        if let Some(step) = self.preview.take() {
            self.put(engine, step.id, step.before)?;
        }
        Ok(())
    }
    pub fn change(&mut self, engine: &mut Engine, key: u64, change: Change) -> Result<()> {
        let (id, before) = self.target(key).ok_or("Read-only selection")?;
        if self.preview.is_some_and(|s| s.id != id) {
            self.cancel(engine)?;
        }
        let mut change = change;
        let object = self.object(id).unwrap();
        let initial = self.preview.map_or(before, |s| s.before);
        if object.fixed && object.kind == luma_engine::editor_scene::Kind::Sphere {
            // The gizmo always sends a delta from the drag start. Numeric
            // edits send the two unchanged components from the last preview.
            let [x, y, z] = change.pose.scale;
            let v = match () {
                _ if x == y => z,
                _ if x == z => y,
                _ if y == z => x,
                _ => return Err("Non-uniform sphere scale".into()),
            };
            change.pose.scale = [v; 3];
        }
        self.put(engine, id, change.pose)?;
        let step = Step {
            id,
            before: initial,
            after: change.pose,
        };
        self.preview = (!change.finished).then_some(step);
        if change.finished && step.before != step.after {
            self.undo.push(step);
            self.redo.clear();
        }
        Ok(())
    }
    pub fn position(
        &mut self,
        engine: &mut Engine,
        key: u64,
        ground: bool,
        lang: Lang,
    ) -> Result<()> {
        let (id, mut pose) = self.target(key).ok_or("Read-only selection")?;
        if ground {
            pose.position[1] = engine
                .editor_ground_y(key)
                .ok_or(lang.t("Altta sabit bir yüzey yok.", "No fixed surface below."))?;
        } else {
            pose = self.object(id).unwrap().pose();
        }
        self.change(
            engine,
            key,
            Change {
                pose,
                finished: true,
            },
        )
    }
    pub fn step(&mut self, engine: &mut Engine, redo: bool) -> Result<Option<u64>> {
        self.cancel(engine)?;
        let Some(&s) = (if redo {
            self.redo.last()
        } else {
            self.undo.last()
        }) else {
            return Ok(None);
        };
        let key = self.put(engine, s.id, if redo { s.after } else { s.before })?;
        if redo {
            self.redo.pop();
            self.undo.push(s);
        } else {
            self.undo.pop();
            self.redo.push(s);
        }
        Ok(Some(key))
    }
}
