//! UI03 + B1 + A1 · Source objects and lights are immutable. Each undo record
//! covers one gesture (transform, spawn, delete, or light edit). Only changed
//! poses, materials, display names, objects and lights cross the file boundary.
mod names;
pub(super) use names::{MAX_NAME, NameKey};
use names::{NameEntry, Names};
mod surface;
use super::theme::Lang;
pub(super) use luma_engine::editor_scene::{LightSpec, Pose, SpawnKind, SpawnSpec};
use luma_engine::{
    Engine,
    editor_scene::{Kind, LightInstance, Snapshot, Surface, revision},
    game::LightKind,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub(super) use surface::SurfaceChange;
use surface::SurfaceEntry;

#[derive(Debug, Clone, Copy)]
pub(super) struct Change {
    pub pose: Pose,
    pub finished: bool,
}

// Gizmo previews are relative to drag start. A single-axis drag leaves
// two equal components even after the last preview resized the sphere.
pub(super) fn sphere_scale([x, y, z]: [f32; 3]) -> Result<[f32; 3]> {
    let diameter = match () {
        _ if x == y => z,
        _ if x == z => y,
        _ if y == z => x,
        _ => return Err("Non-uniform sphere scale".into()),
    };
    Ok([diameter; 3])
}

#[derive(Debug, Clone, Copy)]
pub(super) struct LightChange {
    pub spec: LightSpec,
    pub finished: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: u32,
    original: String,
    pose: Pose,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AddedEntry {
    id: u32,
    spec: SpawnSpec,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeletedEntry {
    id: u32,
    original: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LightEntry {
    id: u32,
    original: String,
    spec: LightSpec,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AddedLightEntry {
    id: u32,
    spec: LightSpec,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    scene: String,
    source: String,
    changes: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    names: Vec<NameEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    surfaces: Vec<SurfaceEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    added: Vec<AddedEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    deleted: Vec<DeletedEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    light_changes: Vec<LightEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    added_lights: Vec<AddedLightEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    deleted_lights: Vec<DeletedEntry>,
}

#[derive(Clone)]
enum Step {
    Rename {
        key: NameKey,
        before: Option<String>,
        after: Option<String>,
    },
    Surface {
        id: u32,
        before: Surface,
        after: Surface,
    },
    Transform {
        id: u32,
        before: Pose,
        after: Pose,
    },
    Spawn {
        id: u32,
        spec: SpawnSpec,
    },
    Delete {
        id: u32,
        spec: SpawnSpec,
        is_base: bool,
        prev_name: Option<String>,
        prev_pose: Option<Pose>,
        prev_surface: Option<Surface>,
    },
    LightEdit {
        id: u32,
        before: LightSpec,
        after: LightSpec,
    },
    LightSpawn {
        id: u32,
        spec: LightSpec,
    },
    LightDelete {
        id: u32,
        spec: LightSpec,
        is_base: bool,
        prev_name: Option<String>,
        prev_spec: Option<LightSpec>,
    },
}

#[derive(Clone, Copy)]
struct Preview {
    id: u32,
    before: Pose,
}

#[derive(Clone, Copy)]
struct LightPreview {
    id: u32,
    before: LightSpec,
}

#[derive(Default)]
pub(super) struct Session {
    scene: String,
    source: String,
    path: PathBuf,
    disk: Option<Vec<u8>>,
    generation: Option<(bool, u64)>,
    base: Snapshot,
    keys: BTreeMap<u32, u64>,
    names: Names,
    saved_names: Names,
    poses: BTreeMap<u32, Pose>,
    surfaces: BTreeMap<u32, Surface>,
    saved: BTreeMap<u32, Pose>,
    saved_surfaces: BTreeMap<u32, Surface>,
    surface_preview: Option<surface::Drag>,
    added: BTreeMap<u32, SpawnSpec>,
    saved_added: BTreeMap<u32, SpawnSpec>,
    deleted: BTreeSet<u32>,
    saved_deleted: BTreeSet<u32>,
    next_id: u32,
    lights: BTreeMap<u32, LightSpec>,
    saved_lights: BTreeMap<u32, LightSpec>,
    added_lights: BTreeMap<u32, LightSpec>,
    saved_added_lights: BTreeMap<u32, LightSpec>,
    deleted_lights: BTreeSet<u32>,
    saved_deleted_lights: BTreeSet<u32>,
    next_light_id: u32,
    undo: Vec<Step>,
    redo: Vec<Step>,
    preview: Option<Preview>,
    light_preview: Option<LightPreview>,
    last_light: Option<u32>,
    blocked: bool,
}
type Result<T> = std::result::Result<T, String>;
struct Validated {
    names: Names,
    poses: BTreeMap<u32, Pose>,
    surfaces: BTreeMap<u32, Surface>,
    added: BTreeMap<u32, SpawnSpec>,
    deleted: BTreeSet<u32>,
    lights: BTreeMap<u32, LightSpec>,
    added_lights: BTreeMap<u32, LightSpec>,
    deleted_lights: BTreeSet<u32>,
}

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
        self.poses != self.saved
            || self.names != self.saved_names
            || self.surfaces != self.saved_surfaces
            || self.added != self.saved_added
            || self.deleted != self.saved_deleted
            || self.lights != self.saved_lights
            || self.added_lights != self.saved_added_lights
            || self.deleted_lights != self.saved_deleted_lights
            || self.pending()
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
        self.preview.is_some() || self.light_preview.is_some() || self.surface_preview.is_some()
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn take_last_light(&mut self) -> Option<u32> {
        self.last_light.take()
    }
    fn object(&self, id: u32) -> Option<&luma_engine::editor_scene::Instance> {
        self.base
            .objects
            .binary_search_by_key(&id, |o| o.id)
            .ok()
            .map(|i| &self.base.objects[i])
    }
    fn base_light(&self, id: u32) -> Option<&LightInstance> {
        self.base
            .lights
            .binary_search_by_key(&id, |l| l.id)
            .ok()
            .map(|i| &self.base.lights[i])
    }
    fn id_for_key(&self, key: u64) -> Option<u32> {
        self.keys
            .iter()
            .find_map(|(&id, &live)| (live == key).then_some(id))
    }
    fn is_fixed_sphere(&self, id: u32) -> bool {
        if let Some(spec) = self.added.get(&id) {
            spec.fixed && spec.kind == SpawnKind::Sphere
        } else {
            self.object(id)
                .is_some_and(|o| o.fixed && o.kind == Kind::Sphere)
        }
    }
    fn accepts(&self, id: u32, pose: Pose) -> bool {
        if let Some(spec) = self.added.get(&id) {
            let mut candidate = spec.clone();
            candidate.pose = pose;
            candidate.valid()
        } else if !self.deleted.contains(&id)
            && let Some(o) = self.object(id)
        {
            o.accepts(pose)
        } else {
            false
        }
    }
    fn spawn_spec_for(&self, id: u32) -> Option<SpawnSpec> {
        if let Some(spec) = self.added.get(&id) {
            Some(spec.clone())
        } else if !self.deleted.contains(&id)
            && let Some(o) = self.object(id)
        {
            let pose = self.poses.get(&id).copied().unwrap_or_else(|| o.pose());
            o.spawn_spec(pose)
        } else {
            None
        }
    }
    pub fn target(&self, key: u64) -> Option<(u32, Pose)> {
        if self.blocked {
            return None;
        }
        let id = self.id_for_key(key)?;
        if let Some(spec) = self.added.get(&id) {
            return Some((id, spec.pose));
        }
        if self.deleted.contains(&id) {
            return None;
        }
        let o = self.object(id)?;
        if !o.editable() {
            return None;
        }
        let pose = self.poses.get(&id).copied().unwrap_or_else(|| o.pose());
        Some((id, pose))
    }
    pub fn light_target(&self, id: u32) -> Option<LightSpec> {
        if self.blocked {
            return None;
        }
        if let Some(&spec) = self.added_lights.get(&id) {
            return Some(spec);
        }
        if self.deleted_lights.contains(&id) {
            return None;
        }
        let base = self.base_light(id)?;
        Some(self.lights.get(&id).copied().unwrap_or(base.spec))
    }
    fn validate(&self, file: File) -> Option<Validated> {
        let has_edits = !file.changes.is_empty()
            || !file.names.is_empty()
            || !file.surfaces.is_empty()
            || !file.added.is_empty()
            || !file.deleted.is_empty()
            || !file.light_changes.is_empty()
            || !file.added_lights.is_empty()
            || !file.deleted_lights.is_empty();
        if file.version != 1
            || file.scene != self.scene
            || (has_edits && file.source != self.source)
        {
            return None;
        }
        let mut deleted = BTreeSet::new();
        for d in file.deleted {
            let obj = self.object(d.id)?;
            if !obj.editable() || obj.fingerprint() != d.original || !deleted.insert(d.id) {
                return None;
            }
        }
        let mut poses = BTreeMap::new();
        for e in file.changes {
            if deleted.contains(&e.id) {
                return None;
            }
            let obj = self.object(e.id)?;
            if !obj.accepts(e.pose)
                || obj.fingerprint() != e.original
                || poses.insert(e.id, e.pose).is_some()
            {
                return None;
            }
        }
        let mut added = BTreeMap::new();
        for a in file.added {
            if !(1..=0xff_ffff).contains(&a.id)
                || self.object(a.id).is_some()
                || !a.spec.valid()
                || added.insert(a.id, a.spec).is_some()
            {
                return None;
            }
        }
        let surfaces = self.validate_surfaces(file.surfaces, &added, &deleted)?;
        let mut deleted_lights = BTreeSet::new();
        for d in file.deleted_lights {
            let l = self.base_light(d.id)?;
            if l.spec.fingerprint() != d.original || !deleted_lights.insert(d.id) {
                return None;
            }
        }
        let mut lights = BTreeMap::new();
        for e in file.light_changes {
            if deleted_lights.contains(&e.id) {
                return None;
            }
            let l = self.base_light(e.id)?;
            if !e.spec.valid()
                || l.spec.fingerprint() != e.original
                || lights.insert(e.id, e.spec).is_some()
            {
                return None;
            }
        }
        let mut added_lights = BTreeMap::new();
        for a in file.added_lights {
            if !(1..=0xff_ffff).contains(&a.id)
                || self.base_light(a.id).is_some()
                || !a.spec.valid()
                || added_lights.insert(a.id, a.spec).is_some()
            {
                return None;
            }
        }
        let mut valid = Validated {
            names: Names::new(),
            poses,
            surfaces,
            added,
            deleted,
            lights,
            added_lights,
            deleted_lights,
        };
        valid.names = self.validate_names(file.names, &valid)?;
        Some(valid)
    }
    fn file(&self) -> File {
        File {
            version: 1,
            scene: self.scene.clone(),
            source: self.source.clone(),
            names: self.name_entries(),
            surfaces: self.surface_entries(),
            changes: self
                .poses
                .iter()
                .map(|(&id, &pose)| Entry {
                    id,
                    original: self.object(id).unwrap().fingerprint(),
                    pose,
                })
                .collect(),
            added: self
                .added
                .iter()
                .map(|(&id, spec)| AddedEntry {
                    id,
                    spec: spec.clone(),
                })
                .collect(),
            deleted: self
                .deleted
                .iter()
                .map(|&id| DeletedEntry {
                    id,
                    original: self.object(id).unwrap().fingerprint(),
                })
                .collect(),
            light_changes: self
                .lights
                .iter()
                .map(|(&id, &spec)| LightEntry {
                    id,
                    original: self.base_light(id).unwrap().spec.fingerprint(),
                    spec,
                })
                .collect(),
            added_lights: self
                .added_lights
                .iter()
                .map(|(&id, &spec)| AddedLightEntry { id, spec })
                .collect(),
            deleted_lights: self
                .deleted_lights
                .iter()
                .map(|&id| DeletedEntry {
                    id,
                    original: self.base_light(id).unwrap().spec.fingerprint(),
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
        let keys: BTreeMap<u32, u64> = base.objects.iter().map(|o| (o.id, o.key())).collect();
        // The private character mesh has a reserved u32::MAX sort key.
        let max_base = base
            .objects
            .iter()
            .map(|o| o.id)
            .filter(|id| *id <= 0xff_ffff)
            .max()
            .unwrap_or(0);
        let max_light = base.lights.iter().map(|l| l.id).max().unwrap_or(0);
        *self = Self {
            path,
            scene: scene.into(),
            source: source.into(),
            base,
            keys,
            next_id: max_base.saturating_add(1).max(1),
            next_light_id: max_light.saturating_add(1).max(1),
            blocked: true,
            ..Self::default()
        };
        let disk = read(&self.path).map_err(|e| e.to_string())?;
        if let Some(bytes) = &disk {
            let error = lang.t(
                "Kayıt veya kaynak değişti. Düzenlemeler uygulanmadı. Dosyayı denetleyin.",
                "Invalid or outdated edits. Nothing applied. Check the file.",
            );
            let v = serde_json::from_slice(bytes)
                .ok()
                .and_then(|file| self.validate(file))
                .ok_or_else(|| format!("{} · {}", error, self.path.display()))?;
            self.names = v.names;
            self.poses = v.poses;
            self.surfaces = v.surfaces;
            self.added = v.added;
            self.deleted = v.deleted;
            self.lights = v.lights;
            self.added_lights = v.added_lights;
            self.deleted_lights = v.deleted_lights;
        }
        let max_added = self.added.keys().copied().max().unwrap_or(0);
        self.next_id = self.next_id.max(max_added.saturating_add(1));
        let max_added_light = self.added_lights.keys().copied().max().unwrap_or(0);
        self.next_light_id = self.next_light_id.max(max_added_light.saturating_add(1));
        self.saved_names.clone_from(&self.names);
        self.saved = self.poses.clone();
        self.saved_surfaces = self.surfaces.clone();
        self.saved_added = self.added.clone();
        self.saved_deleted = self.deleted.clone();
        self.saved_lights = self.lights.clone();
        self.saved_added_lights = self.added_lights.clone();
        self.saved_deleted_lights = self.deleted_lights.clone();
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
        let apply = (|| -> Result<()> {
            for spec in self.added.values() {
                engine.editor_prepare_spawn(spec)?;
            }
            for &id in &self.deleted {
                let key = self.keys.remove(&id).ok_or("Missing object")?;
                engine.editor_remove(generation, key, id)?;
            }
            for (&id, &pose) in &self.poses {
                let key = *self.keys.get(&id).ok_or("Missing object")?;
                engine.editor_transform(generation, key, id, pose)?;
            }
            let added: Vec<(u32, SpawnSpec)> = self
                .added
                .iter()
                .map(|(&id, spec)| (id, spec.clone()))
                .collect();
            for (id, spec) in added {
                let key = engine.editor_spawn(generation, id, &spec)?;
                self.keys.insert(id, key);
            }
            for (&id, &surface) in &self.surfaces {
                let key = *self.keys.get(&id).ok_or("Missing object")?;
                engine.editor_surface(generation, key, id, surface)?;
            }
            for &id in &self.deleted_lights {
                engine.editor_remove_light(generation, id)?;
            }
            for (&id, spec) in &self.lights {
                engine.editor_update_light(generation, id, spec)?;
            }
            for (&id, spec) in &self.added_lights {
                engine.editor_spawn_light(generation, id, spec)?;
            }
            Ok(())
        })();
        if let Err(err) = apply {
            self.blocked = true;
            return Err(err);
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
        self.saved_names.clone_from(&self.names);
        self.saved = self.poses.clone();
        self.saved_surfaces = self.surfaces.clone();
        self.saved_added = self.added.clone();
        self.saved_deleted = self.deleted.clone();
        self.saved_lights = self.lights.clone();
        self.saved_added_lights = self.added_lights.clone();
        self.saved_deleted_lights = self.deleted_lights.clone();
        Ok(())
    }
    fn put(&mut self, engine: &mut Engine, id: u32, pose: Pose) -> Result<u64> {
        if self.blocked || !self.accepts(id, pose) {
            return Err("Invalid transform".into());
        }
        let key = *self.keys.get(&id).ok_or("Missing object")?;
        engine.editor_transform(self.generation.ok_or("Stale scene")?, key, id, pose)?;
        if let Some(spec) = self.added.get_mut(&id) {
            spec.pose = pose;
        } else {
            let o = self.object(id).ok_or("Missing object")?;
            if pose == o.pose() {
                self.poses.remove(&id);
            } else {
                self.poses.insert(id, pose);
            }
        }
        Ok(key)
    }
    fn put_light(&mut self, engine: &mut Engine, id: u32, spec: LightSpec) -> Result<()> {
        if self.blocked || !spec.valid() {
            return Err("Invalid light".into());
        }
        let generation = self.generation.ok_or("Stale scene")?;
        engine.editor_update_light(generation, id, &spec)?;
        if let Some(existing) = self.added_lights.get_mut(&id) {
            *existing = spec;
        } else {
            let base = self.base_light(id).ok_or("Missing light")?;
            if spec == base.spec {
                self.lights.remove(&id);
            } else {
                self.lights.insert(id, spec);
            }
        }
        Ok(())
    }
    pub fn cancel(&mut self, engine: &mut Engine) -> Result<()> {
        self.cancel_surface(engine)?;
        if let Some(p) = self.preview.take() {
            self.put(engine, p.id, p.before)?;
        }
        if let Some(lp) = self.light_preview.take() {
            self.put_light(engine, lp.id, lp.before)?;
        }
        Ok(())
    }
    pub fn change(&mut self, engine: &mut Engine, key: u64, change: Change) -> Result<()> {
        let (id, before) = self.target(key).ok_or("Read-only selection")?;
        if self.preview.is_some_and(|s| s.id != id)
            || self.light_preview.is_some()
            || self.surface_preview.is_some()
        {
            self.cancel(engine)?;
        }
        let mut change = change;
        let initial = self.preview.map_or(before, |s| s.before);
        if self.is_fixed_sphere(id) {
            change.pose.scale = sphere_scale(change.pose.scale)?;
        }
        self.put(engine, id, change.pose)?;
        self.preview = (!change.finished).then_some(Preview {
            id,
            before: initial,
        });
        if change.finished && initial != change.pose {
            self.undo.push(Step::Transform {
                id,
                before: initial,
                after: change.pose,
            });
            self.redo.clear();
        }
        Ok(())
    }
    pub fn change_light(
        &mut self,
        engine: &mut Engine,
        id: u32,
        change: LightChange,
    ) -> Result<()> {
        let before = self.light_target(id).ok_or("Read-only light")?;
        if self.light_preview.is_some_and(|s| s.id != id)
            || self.preview.is_some()
            || self.surface_preview.is_some()
        {
            self.cancel(engine)?;
        }
        let initial = self.light_preview.map_or(before, |s| s.before);
        self.put_light(engine, id, change.spec)?;
        self.light_preview = (!change.finished).then_some(LightPreview {
            id,
            before: initial,
        });
        if change.finished && initial != change.spec {
            self.undo.push(Step::LightEdit {
                id,
                before: initial,
                after: change.spec,
            });
            self.redo.clear();
        }
        Ok(())
    }
    pub fn spawn(
        &mut self,
        engine: &mut Engine,
        mut spec: SpawnSpec,
        snap_bottom: bool,
    ) -> Result<u64> {
        if self.blocked {
            return Err("Conflict".into());
        }
        self.cancel(engine)?;
        let generation = self.generation.ok_or("Stale scene")?;
        let id = self.next_id;
        let key = engine.editor_spawn(generation, id, &spec)?;
        if snap_bottom && let Some(bottom) = engine.editor_bottom_offset(key) {
            let mut pose = spec.pose;
            pose.position[1] -= bottom;
            if pose.valid() && engine.editor_transform(generation, key, id, pose).is_ok() {
                spec.pose = pose;
            }
        }
        self.next_id = self.next_id.checked_add(1).ok_or("Too many objects")?;
        self.keys.insert(id, key);
        self.added.insert(id, spec.clone());
        self.undo.push(Step::Spawn { id, spec });
        self.redo.clear();
        Ok(key)
    }
    pub fn spawn_light(&mut self, engine: &mut Engine, spec: LightSpec) -> Result<u32> {
        if self.blocked {
            return Err("Conflict".into());
        }
        self.cancel(engine)?;
        let generation = self.generation.ok_or("Stale scene")?;
        let id = self.next_light_id;
        engine.editor_spawn_light(generation, id, &spec)?;
        self.next_light_id = self.next_light_id.checked_add(1).ok_or("Too many lights")?;
        self.added_lights.insert(id, spec);
        self.undo.push(Step::LightSpawn { id, spec });
        self.redo.clear();
        Ok(id)
    }
    pub fn duplicate(&mut self, engine: &mut Engine, key: u64) -> Result<u64> {
        let (id, _) = self.target(key).ok_or("Read-only selection")?;
        let mut spec = self
            .spawn_spec_for(id)
            .ok_or("Cannot duplicate selection")?;
        if let Some(surface) = self.surfaces.get(&id) {
            surface.apply_to(&mut spec);
        }
        let offset = engine
            .editor_bounds(key)
            .map(|pts| {
                let (min_x, max_x) = pts
                    .iter()
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| {
                        (a.min(p[0]), b.max(p[0]))
                    });
                f64::from((max_x - min_x).clamp(0.5, 4.0))
            })
            .unwrap_or(1.0);
        spec.pose.position[0] += offset;
        self.spawn(engine, spec, false)
    }
    pub fn duplicate_light(&mut self, engine: &mut Engine, id: u32) -> Result<u32> {
        let mut spec = self.light_target(id).ok_or("Read-only light")?;
        spec.position[0] += 1.0;
        self.spawn_light(engine, spec)
    }
    pub fn delete(&mut self, engine: &mut Engine, key: u64) -> Result<()> {
        if self.blocked {
            return Err("Conflict".into());
        }
        self.cancel(engine)?;
        let (id, _) = self.target(key).ok_or("Read-only selection")?;
        let spec = self.spawn_spec_for(id).ok_or("Cannot delete selection")?;
        let generation = self.generation.ok_or("Stale scene")?;
        engine.editor_remove(generation, key, id)?;
        self.keys.remove(&id);
        let (is_base, prev_pose) = if self.added.remove(&id).is_some() {
            (false, None)
        } else {
            let prev_pose = self.poses.remove(&id);
            self.deleted.insert(id);
            (true, prev_pose)
        };
        self.undo.push(Step::Delete {
            id,
            spec,
            is_base,
            prev_pose,
            prev_surface: self.surfaces.remove(&id),
            prev_name: self.names.remove(&NameKey::Object(id)),
        });
        self.redo.clear();
        Ok(())
    }
    pub fn delete_light(&mut self, engine: &mut Engine, id: u32) -> Result<()> {
        if self.blocked {
            return Err("Conflict".into());
        }
        self.cancel(engine)?;
        let spec = self.light_target(id).ok_or("Read-only light")?;
        let generation = self.generation.ok_or("Stale scene")?;
        engine.editor_remove_light(generation, id)?;
        let (is_base, prev_spec) = if self.added_lights.remove(&id).is_some() {
            (false, None)
        } else {
            let prev_spec = self.lights.remove(&id);
            self.deleted_lights.insert(id);
            (true, prev_spec)
        };
        self.undo.push(Step::LightDelete {
            id,
            spec,
            is_base,
            prev_name: self.names.remove(&NameKey::Light(id)),
            prev_spec,
        });
        self.redo.clear();
        Ok(())
    }
    pub fn revert_light(&mut self, engine: &mut Engine, id: u32) -> Result<()> {
        let current = self.light_target(id).ok_or("Read-only light")?;
        let spec = if let Some(base) = self.base_light(id) {
            base.spec
        } else {
            match current.kind {
                LightKind::Point => LightSpec::default_point(current.position),
                LightKind::Spot => LightSpec::default_spot(current.position),
            }
        };
        self.change_light(
            engine,
            id,
            LightChange {
                spec,
                finished: true,
            },
        )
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
        } else if let Some(o) = self.object(id) {
            pose = o.pose();
        } else {
            pose.rotation = [0.; 3];
            pose.scale = [1.; 3];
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
        self.last_light = None;
        let Some(step) = (if redo {
            self.redo.last()
        } else {
            self.undo.last()
        })
        .cloned() else {
            return Ok(None);
        };
        let generation = self.generation.ok_or("Stale scene")?;
        let selected = match &step {
            Step::Rename { key, before, after } => {
                self.put_name(*key, if redo { after } else { before }.clone());
                match *key {
                    NameKey::Object(id) => self.keys.get(&id).copied(),
                    NameKey::Light(id) => {
                        self.last_light = Some(id);
                        None
                    }
                }
            }
            Step::Surface { id, before, after } => {
                Some(self.put_surface(engine, *id, if redo { *after } else { *before })?)
            }
            Step::Transform { id, before, after } => {
                let key = self.put(engine, *id, if redo { *after } else { *before })?;
                Some(key)
            }
            Step::Spawn { id, spec } => {
                if redo {
                    let key = engine.editor_spawn(generation, *id, spec)?;
                    self.keys.insert(*id, key);
                    self.added.insert(*id, spec.clone());
                    Some(key)
                } else {
                    let key = *self.keys.get(id).ok_or("Missing object")?;
                    engine.editor_remove(generation, key, *id)?;
                    self.keys.remove(id);
                    self.added.remove(id);
                    None
                }
            }
            Step::Delete {
                id,
                spec,
                is_base,
                prev_name,
                prev_pose,
                prev_surface,
            } => {
                if redo {
                    let key = *self.keys.get(id).ok_or("Missing object")?;
                    engine.editor_remove(generation, key, *id)?;
                    self.keys.remove(id);
                    self.surfaces.remove(id);
                    self.names.remove(&NameKey::Object(*id));
                    if *is_base {
                        self.poses.remove(id);
                        self.deleted.insert(*id);
                    } else {
                        self.added.remove(id);
                    }
                    None
                } else {
                    let mut restored = spec.clone();
                    if let Some(surface) = prev_surface {
                        surface.apply_to(&mut restored);
                    }
                    let key = engine.editor_spawn(generation, *id, &restored)?;
                    self.put_name(NameKey::Object(*id), prev_name.clone());
                    if let Some(surface) = prev_surface {
                        self.surfaces.insert(*id, *surface);
                    }
                    self.keys.insert(*id, key);
                    if *is_base {
                        self.deleted.remove(id);
                        if let Some(pose) = prev_pose {
                            self.poses.insert(*id, *pose);
                        }
                    } else {
                        self.added.insert(*id, spec.clone());
                    }
                    Some(key)
                }
            }
            Step::LightEdit { id, before, after } => {
                self.put_light(engine, *id, if redo { *after } else { *before })?;
                self.last_light = Some(*id);
                None
            }
            Step::LightSpawn { id, spec } => {
                if redo {
                    engine.editor_spawn_light(generation, *id, spec)?;
                    self.added_lights.insert(*id, *spec);
                    self.last_light = Some(*id);
                } else {
                    engine.editor_remove_light(generation, *id)?;
                    self.added_lights.remove(id);
                }
                None
            }
            Step::LightDelete {
                id,
                spec,
                is_base,
                prev_name,
                prev_spec,
            } => {
                if redo {
                    engine.editor_remove_light(generation, *id)?;
                    self.names.remove(&NameKey::Light(*id));
                    if *is_base {
                        self.lights.remove(id);
                        self.deleted_lights.insert(*id);
                    } else {
                        self.added_lights.remove(id);
                    }
                } else {
                    engine.editor_spawn_light(generation, *id, spec)?;
                    self.put_name(NameKey::Light(*id), prev_name.clone());
                    if *is_base {
                        self.deleted_lights.remove(id);
                        if let Some(prev) = prev_spec {
                            self.lights.insert(*id, *prev);
                        }
                    } else {
                        self.added_lights.insert(*id, *spec);
                    }
                    self.last_light = Some(*id);
                }
                None
            }
        };
        if redo {
            self.redo.pop();
            self.undo.push(step);
        } else {
            self.undo.pop();
            self.redo.push(step);
        }
        Ok(selected)
    }
}
