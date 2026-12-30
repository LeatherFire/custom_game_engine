//! UI14 · Listeler editör kullanıcısına aittir. Belgeye ve geri alma
//! geçmişine yalnızca nesnelerin kendisi girer.
use super::*;
use crate::editor::theme::Lang;
use local::LocalFile;
use luma_engine::document::{MAX_BYTES, MAX_NODES, valid_id};
use serde::{Deserialize, Serialize};

mod evaluate;
mod rule;
pub(super) mod rules;
#[cfg(test)]
mod tests;
mod ui;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    members: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u8,
    sets: Vec<Entry>,
}

pub(super) struct Sets {
    entries: Vec<Entry>,
    file: LocalFile,
    // Only IDs previously on disk survive closing without saving the scene.
    // Keep absent saved IDs so Undo and reopening an older scene can recover them.
    stable: HashSet<String>,
    pending: bool,
    write_error: Option<String>,
    error: Option<String>,
    controls: ui::Controls,
    pub(super) recalled: bool,
}

enum Command {
    Create(String),
    Rename(usize, String),
    Include(usize),
    Exclude(usize),
    Remove(usize, usize),
    Delete(usize),
    Recall(usize, bool),
    Retry,
    Rule(ui::RuleAction),
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Status {
    available: usize,
    hidden: usize,
    locked: usize,
    outside: usize,
    missing: usize,
}

#[derive(Default, Clone, Copy)]
struct Member {
    index: usize,
    hidden: bool,
    locked: bool,
    outside: bool,
}
impl Member {
    fn available(self) -> bool {
        !self.hidden && !self.locked && !self.outside
    }
}

fn member(level: &Level, index: usize) -> Member {
    let flags = level.row_flags(index);
    Member {
        index,
        hidden: flags.hidden,
        locked: flags.locked,
        outside: level.tree_mask().is_some_and(|mask| !mask[index]),
    }
}

fn members(level: &Level) -> HashMap<&str, Member> {
    level
        .current
        .doc
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), member(level, i)))
        .collect()
}

impl Status {
    fn count(&mut self, m: Member) {
        self.available += usize::from(m.available());
        self.hidden += usize::from(m.hidden);
        self.locked += usize::from(m.locked);
        self.outside += usize::from(m.outside);
    }
}

impl Entry {
    fn status(&self, index: &HashMap<&str, Member>) -> Status {
        let mut result = Status::default();
        for id in &self.members {
            if let Some(m) = index.get(id.as_str()) {
                result.count(*m);
            } else {
                result.missing += 1;
            }
        }
        result
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name == name.trim()
        && name.chars().count() <= 64
        && !name.chars().any(char::is_control)
}
// Keep the editor's Turkish and English spellings of I consistent
// without conflating e.g. s and ş in distinct names.
fn name_key(name: &str) -> String {
    name.replace(['İ', 'ı'], "i").to_lowercase()
}

fn decode(data: &[u8]) -> Result<Vec<Entry>, String> {
    let record: Record = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    let mut names = HashSet::new();
    if record.schema != 1
        || record.sets.iter().any(|set| {
            let mut ids = HashSet::new();
            !valid_name(&set.name)
                || !names.insert(name_key(&set.name))
                || set.members.is_empty()
                || set.members.len() > MAX_NODES
                || set.members.iter().any(|m| !valid_id(m) || !ids.insert(m))
        })
    {
        return Err("Geçersiz seçim kaydı / Invalid selection file".into());
    }
    Ok(record.sets)
}

impl Sets {
    pub(super) fn open(source: &Source, v: &Version) -> Self {
        let file = LocalFile::open(
            &source.root,
            &source.project_id,
            &source.key,
            "selections-v1",
        );
        Self::load(file, v)
    }
    fn load(file: LocalFile, v: &Version) -> Self {
        let parsed = file
            .data()
            .and_then(|data| data.map_or(Ok(Vec::new()), decode));
        let (entries, error) = match parsed {
            Ok(entries) => (entries, None),
            Err(e) => (vec![], Some(e)),
        };
        let mut stable: HashSet<_> = v.doc.nodes.iter().map(|n| n.id.clone()).collect();
        let ids = entries.iter().flat_map(|set| set.members.iter().cloned());
        // Do not let a new placement silently take over a missing member's ID.
        let mut serials = v.serials.borrow_mut();
        for id in ids {
            serials.existing.insert(id.clone());
            stable.insert(id);
        }
        Self {
            entries,
            file,
            stable,
            error,
            pending: false,
            write_error: None,
            controls: Default::default(),
            recalled: false,
        }
    }
    fn persist(&mut self, entries: &[Entry]) -> Result<(), String> {
        let mut pending = false;
        let mut sets = vec![];
        for entry in entries {
            let mut set = entry.clone();
            set.members.retain(|id| self.stable.contains(id));
            pending |= set.members.len() != entry.members.len();
            if !set.members.is_empty() {
                sets.push(set);
            }
        }
        let bytes = if sets.is_empty() {
            None
        } else {
            let data =
                serde_json::to_vec(&Record { schema: 1, sets }).map_err(|e| e.to_string())?;
            if data.len() > MAX_BYTES {
                return Err("Seçim kaydı çok büyük / Selection file too large".into());
            }
            Some(data)
        };
        self.file.write(bytes)?;
        self.write_error = None;
        self.pending = pending;
        Ok(())
    }

    pub(super) fn scene_saved(&mut self, doc: &Document) -> Result<(), String> {
        self.stable.extend(doc.nodes.iter().map(|n| n.id.clone()));
        self.retry()
    }

    fn retry(&mut self) -> Result<(), String> {
        if self.pending {
            let entries = std::mem::take(&mut self.entries);
            let result = self.persist(&entries);
            self.entries = entries;
            self.write_error = result.as_ref().err().cloned();
            result?;
        }
        Ok(())
    }

    fn change(&mut self, cmd: Command, selected: Vec<String>, l: Lang) -> Result<(), String> {
        use Command::*;
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        let mut sets = self.entries.clone();
        let invalid = l.t("Liste bulunamadı", "List not found");
        let name_for = |s: &str, skip: Option<usize>| -> Result<String, String> {
            let name = s.trim();
            if !valid_name(name) {
                return Err(l
                    .t(
                        "1–64 karakterlik bir ad yaz",
                        "Enter a name with 1–64 characters",
                    )
                    .into());
            }
            let key = name_key(name);
            if sets
                .iter()
                .enumerate()
                .any(|(i, row)| Some(i) != skip && name_key(&row.name) == key)
            {
                return Err(l.t("Bu ad kullanımda", "Name already in use").into());
            }
            Ok(name.to_owned())
        };
        match cmd {
            Create(s) => {
                if selected.is_empty() {
                    return Err(l.t("Önce nesne seç", "Select objects first").into());
                }
                let name = name_for(&s, None)?;
                sets.push(Entry {
                    name,
                    members: selected,
                });
            }
            Rename(i, s) => {
                let name = name_for(&s, Some(i))?;
                sets.get_mut(i).ok_or(invalid)?.name = name;
            }
            Delete(i) => {
                if i >= sets.len() {
                    return Err(invalid.into());
                }
                sets.remove(i);
            }
            Include(i) | Exclude(i) | Remove(i, _) => {
                let ids = &mut sets.get_mut(i).ok_or(invalid)?.members;
                match cmd {
                    Include(_) => {
                        let existing: HashSet<_> = ids.iter().cloned().collect();
                        ids.extend(selected.into_iter().filter(|id| !existing.contains(id)));
                        if ids.len() > MAX_NODES {
                            return Err(l.t("Liste dolu", "List is full").into());
                        }
                    }
                    Exclude(_) => {
                        let remove: HashSet<_> = selected.into_iter().collect();
                        ids.retain(|id| !remove.contains(id));
                    }
                    Remove(_, k) => {
                        if k >= ids.len() {
                            return Err(invalid.into());
                        }
                        ids.remove(k);
                    }
                    _ => unreachable!(),
                }
                if ids.is_empty() {
                    return Err(l
                        .t(
                            "Son üyeyi çıkarmak için listeyi sil",
                            "Delete the list to remove its last member",
                        )
                        .into());
                }
            }
            Retry => return self.retry(),
            Recall(..) | Rule(_) => unreachable!(),
        }
        self.persist(&sets)?;
        self.entries = sets;
        Ok(())
    }
}

impl Level {
    fn recall_set(&mut self, i: usize, add: bool) -> Option<Status> {
        if self.simulation || self.in_studio() || self.distributing() || self.reviewing {
            return None;
        }
        let entry = self.sets.entries.get(i)?;
        let index = members(self);
        let status = entry.status(&index);
        if status.available == 0 {
            return Some(status);
        }
        let available = entry
            .members
            .iter()
            .filter(|id| index.get(id.as_str()).is_some_and(|m| m.available()))
            .cloned()
            .collect();
        self.apply_members(available, add);
        Some(status)
    }

    // UI14 preserves the saved order. UI15 supplies D1 order. In both cases
    // keep the existing primary when there are no new members to append.
    fn apply_members(&mut self, available: Vec<String>, add: bool) {
        let mut ids = if add {
            self.current.selection_snapshot()
        } else {
            vec![]
        };
        let present: HashSet<_> = ids.iter().cloned().collect();
        ids.extend(available.into_iter().filter(|id| !present.contains(id)));
        self.finish();
        self.current.set_selection(ids);
        self.range_anchor = None;
        self.rename = false;
        self.query.clear();
        self.tree_filter = None;
        self.reveal_node = true;
        self.show_details = true;
        self.area.cancel();
    }
}
