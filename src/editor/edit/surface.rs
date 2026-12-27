//! UI06 · Per-instance overrides have an independent undo history entry.
//! The saved identifier refers to the source fingerprint or to a new object
//! in the same file. Validate every reference before touching the live scene.
use super::*;

#[derive(Debug, Clone, Copy)]
pub(in crate::editor) struct SurfaceChange {
    /// None restores the authored surface or the new object's initial values.
    pub surface: Option<Surface>,
    pub finished: bool,
}
#[derive(Clone, Copy)]
pub(super) struct Drag {
    id: u32,
    before: Surface,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SurfaceEntry {
    id: u32,
    original: Option<String>,
    surface: Surface,
}

impl Session {
    pub(super) fn validate_surfaces(
        &self,
        entries: Vec<SurfaceEntry>,
        added: &BTreeMap<u32, SpawnSpec>,
        deleted: &BTreeSet<u32>,
    ) -> Option<BTreeMap<u32, Surface>> {
        let mut map = BTreeMap::new();
        for record in entries {
            let id = record.id;
            if deleted.contains(&id)
                || !record.surface.valid()
                || map.insert(id, record.surface).is_some()
            {
                return None;
            }
            if let Some(original) = record.original {
                let object = self.object(id)?;
                if !object.editable() || original != object.fingerprint() {
                    return None;
                }
            } else if !added.contains_key(&id) {
                return None;
            }
        }
        Some(map)
    }
    pub(super) fn surface_entries(&self) -> Vec<SurfaceEntry> {
        self.surfaces
            .iter()
            .map(|(&id, &surface)| SurfaceEntry {
                id,
                original: self.object(id).map(|o| o.fingerprint()),
                surface,
            })
            .collect()
    }
    fn authored(&self, id: u32) -> Option<Surface> {
        self.added.get(&id).map(SpawnSpec::surface).or_else(|| {
            self.object(id)
                .filter(|o| o.editable())
                .map(|o| o.surface())
        })
    }
    pub(super) fn put_surface(
        &mut self,
        engine: &mut Engine,
        id: u32,
        surface: Surface,
    ) -> Result<u64> {
        if self.blocked {
            return Err("Conflict".into());
        }
        let key = *self.keys.get(&id).ok_or("Missing object")?;
        let original = self.authored(id).ok_or("Read-only surface")?;
        engine.editor_surface(self.generation.ok_or("Stale scene")?, key, id, surface)?;
        if original == surface {
            self.surfaces.remove(&id);
        } else {
            self.surfaces.insert(id, surface);
        }
        Ok(key)
    }
    pub(super) fn cancel_surface(&mut self, engine: &mut Engine) -> Result<()> {
        if let Some(drag) = self.surface_preview.take() {
            self.put_surface(engine, drag.id, drag.before)?;
        }
        Ok(())
    }
    pub(in crate::editor) fn change_surface(
        &mut self,
        engine: &mut Engine,
        key: u64,
        change: SurfaceChange,
    ) -> Result<()> {
        let (id, _) = self.target(key).ok_or("Read-only selection")?;
        if self.preview.is_some()
            || self.light_preview.is_some()
            || self.surface_preview.is_some_and(|drag| drag.id != id)
        {
            self.cancel(engine)?;
        }
        let original = self.authored(id).ok_or("Read-only surface")?;
        let before = self
            .surface_preview
            .map(|drag| drag.before)
            .or_else(|| self.surfaces.get(&id).copied())
            .unwrap_or(original);
        let after = change.surface.unwrap_or(original);
        self.put_surface(engine, id, after)?;
        self.surface_preview = (!change.finished).then_some(Drag { id, before });
        if change.finished && before != after {
            self.undo.push(Step::Surface { id, before, after });
            self.redo.clear();
        }
        Ok(())
    }
}
