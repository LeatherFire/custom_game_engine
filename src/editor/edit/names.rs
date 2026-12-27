//! UI06 · Display names only. The renderer, script names and shared MCP
//! inventory keep using the original stable IDs and asset paths.
use super::*;

pub(in crate::editor) const MAX_NAME: usize = 64;

#[derive(Debug, Copy, Clone, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::editor) enum NameKey {
    Object(u32),
    Light(u32),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct NameEntry {
    key: NameKey,
    original: Option<String>,
    name: String,
}

pub(super) type Names = BTreeMap<NameKey, String>;

fn valid(name: &str) -> bool {
    !name.is_empty()
        && name.trim() == name
        && name.chars().count() <= MAX_NAME
        && !name.chars().any(|c| {
            c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

impl Session {
    fn name_source(&self, key: NameKey) -> Option<String> {
        match key {
            NameKey::Object(id) => self
                .object(id)
                .filter(|o| o.editable())
                .map(|o| o.fingerprint()),
            NameKey::Light(id) => self.base_light(id).map(|l| l.spec.fingerprint()),
        }
    }

    pub(super) fn validate_names(&self, entries: Vec<NameEntry>, v: &Validated) -> Option<Names> {
        let mut labels = BTreeMap::new();
        for NameEntry {
            key,
            original,
            name,
        } in entries
        {
            let added = match key {
                NameKey::Object(id) if !v.deleted.contains(&id) => v.added.contains_key(&id),
                NameKey::Light(id) if !v.deleted_lights.contains(&id) => {
                    v.added_lights.contains_key(&id)
                }
                _ => return None,
            };
            // Existing targets require a fingerprint. Added targets must
            // be present in the same validated edit file.
            if added != original.is_none()
                || original != self.name_source(key)
                || !valid(&name)
                || labels.insert(key, name).is_some()
            {
                return None;
            }
        }
        Some(labels)
    }

    pub(super) fn name_entries(&self) -> Vec<NameEntry> {
        self.names
            .iter()
            .map(|(&key, name)| NameEntry {
                key,
                original: self.name_source(key),
                name: name.clone(),
            })
            .collect()
    }

    pub(in crate::editor) fn display_name(&self, key: NameKey) -> Option<&str> {
        self.names.get(&key).map(String::as_str)
    }

    pub(super) fn put_name(&mut self, key: NameKey, value: Option<String>) {
        if let Some(name) = value {
            self.names.insert(key, name);
        } else {
            self.names.remove(&key);
        }
    }

    pub(in crate::editor) fn rename(
        &mut self,
        key: NameKey,
        draft: &str,
        lang: Lang,
    ) -> Result<()> {
        let available = match key {
            NameKey::Light(id) => self.light_target(id).is_some(),
            NameKey::Object(id) => self
                .keys
                .get(&id)
                .is_some_and(|key| self.target(*key).is_some()),
        };
        if !available || self.generation.is_none() || self.pending() {
            return Err(lang
                .t(
                    "Seçim şu anda düzenlenemiyor.",
                    "Selection is not editable right now.",
                )
                .into());
        }
        let name = draft.trim();
        if !name.is_empty() && !valid(name) {
            return Err(lang
                .t(
                    "En fazla 64 karakterlik tek satırlık bir ad kullan.",
                    "Use one line with up to 64 characters.",
                )
                .into());
        }
        let before = self.names.get(&key).cloned();
        let after = (!name.is_empty()).then(|| name.to_owned());
        if before != after {
            self.put_name(key, after.clone());
            self.undo.push(Step::Rename { key, before, after });
            self.redo.clear();
        }
        Ok(())
    }
}
