//! UI13 · D1 belgesinden ayrı, editöre özel görünürlük ve seçim.
use super::*;
use luma_engine::document::{MAX_NODES, valid_id};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
mod store;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FilterAction {
    Hide(usize),
    Lock(usize),
    HideSelected,
    LockSelected,
    ShowAll,
    UnlockAll,
    Reset,
}

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct RowFlags {
    pub hidden: bool,
    pub locked: bool,
    pub inherited_hidden: bool,
    pub inherited_locked: bool,
}

// Keep explicit choices separate from inheritance. Revealing a branch must
// not also reveal a child that was already hidden on its own.
#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Preferences {
    hidden: BTreeSet<String>,
    locked: BTreeSet<String>,
}
impl Preferences {
    fn valid(&self) -> bool {
        [&self.hidden, &self.locked]
            .into_iter()
            .all(|ids| ids.len() <= MAX_NODES && ids.iter().all(|id| valid_id(id)))
    }
    fn empty(&self) -> bool {
        self.hidden.is_empty() && self.locked.is_empty()
    }
    fn retain(&mut self, doc: &Document) {
        if self.empty() {
            return;
        }
        let stable: HashSet<_> = doc.nodes.iter().map(|n| n.id.as_str()).collect();
        self.hidden.retain(|id| stable.contains(id.as_str()));
        self.locked.retain(|id| stable.contains(id.as_str()));
    }
    fn toggle(ids: &mut BTreeSet<String>, id: &str) {
        if !ids.remove(id) {
            ids.insert(id.to_owned());
        }
    }
}

// Built only when a document or a filter changes. Indexing matches D1,
// independently of tree expansion, sorting and scene search.
#[derive(Default)]
struct Masks {
    rows: Vec<RowFlags>,
    visible: Vec<bool>,
    locked: Vec<bool>,
    counts: (usize, usize),
}
impl Masks {
    fn build(doc: &Document, rules: &Preferences, scope: Option<&[bool]>) -> Self {
        if rules.empty() && scope.is_none() {
            return Self::default();
        }
        let count = doc.nodes.len();
        let mut result = Self {
            rows: vec![RowFlags::default(); count],
            visible: vec![true; count],
            locked: vec![false; count],
            counts: (0, 0),
        };
        let mut children = HashMap::<&str, Vec<usize>>::new();
        let mut stack = Vec::new();
        for (i, n) in doc.nodes.iter().enumerate() {
            if let Some(parent) = n.parent.as_deref() {
                children.entry(parent).or_default().push(i);
            } else {
                stack.push((i, RowFlags::default()));
            }
        }
        while let Some((i, parent)) = stack.pop() {
            let id = &doc.nodes[i].id;
            let row = RowFlags {
                hidden: parent.hidden || rules.hidden.contains(id),
                locked: parent.locked || rules.locked.contains(id),
                inherited_hidden: parent.hidden,
                inherited_locked: parent.locked,
            };
            let in_scope = scope.is_none_or(|s| s[i]);
            result.rows[i] = row;
            result.visible[i] = in_scope && !row.hidden;
            result.locked[i] = row.locked;
            if in_scope {
                result.counts.0 += usize::from(row.hidden);
                result.counts.1 += usize::from(row.locked);
            }
            if let Some(branch) = children.remove(id.as_str()) {
                stack.extend(branch.into_iter().map(|k| (k, row)));
            }
        }
        result
    }
    fn selectable(&self, index: usize) -> bool {
        self.visible.is_empty() || (self.visible.get(index) == Some(&true) && !self.locked[index])
    }
    fn prune(&self, v: &mut Version) {
        if self.rows.is_empty() || v.selected.is_none() {
            return;
        }
        let ids: HashSet<_> = v
            .doc
            .nodes
            .iter()
            .enumerate()
            .filter(|(i, _)| self.selectable(*i))
            .map(|(_, n)| n.id.as_str())
            .collect();
        v.others.retain(|id| ids.contains(id.as_str()));
        if v.selected
            .as_ref()
            .is_some_and(|id| !ids.contains(id.as_str()))
        {
            v.selected = v.others.pop();
        }
    }
}

pub(super) struct Visibility {
    pub(super) rules: Preferences,
    masks: Masks,
    store: store::Store,
    pub(super) suspended: bool,
}

impl Visibility {
    pub(super) fn open(source: &Source, v: &mut Version) -> Self {
        let (store, mut rules) = store::Store::open(&source.root, &source.project_id, &source.key);
        rules.retain(&v.doc);
        let masks = Masks::build(&v.doc, &rules, None);
        masks.prune(v);
        Self {
            rules,
            masks,
            store,
            suspended: false,
        }
    }
    pub(super) fn refresh(&mut self, v: &mut Version, scope: Option<&[bool]>) {
        self.masks = Masks::build(&v.doc, &self.rules, scope);
        if self.suspended {
            // MCP and scatter need all geometry. Selection locks remain in force
            // while the editor still accepts selection and delete commands.
            self.masks.visible.fill(true);
            self.masks.counts.0 = 0;
            for row in &mut self.masks.rows {
                row.hidden = false;
                row.inherited_hidden = false;
            }
        }
        self.masks.prune(v);
    }
    pub(super) fn sync(&self, engine: &mut Engine) {
        let active = !self.masks.visible.is_empty();
        engine.editor_isolate(
            (active && self.masks.visible.contains(&false))
                .then_some(self.masks.visible.as_slice()),
        );
        engine.editor_pick_locks(
            (active && self.masks.counts.1 > 0).then_some(self.masks.locked.as_slice()),
        );
    }
    pub(super) fn selectable(&self, i: usize) -> bool {
        self.masks.selectable(i)
    }
}

impl Level {
    pub(in crate::editor) fn filters_suspended(&self) -> bool {
        self.simulation || self.visibility.suspended
    }
    pub(super) fn tree_mask(&self) -> Option<&[bool]> {
        if self.filters_suspended() {
            return None;
        }
        self.isolation.as_ref().map(|s| s.visible.as_slice())
    }
    pub(super) fn visible_mask(&self) -> Option<&[bool]> {
        let mask = &self.visibility.masks.visible;
        (!self.simulation && !mask.is_empty()).then_some(mask)
    }
    pub(super) fn sync_markers(&self, tools: &mut crate::editor::tools::Tools) {
        tools.visible_nodes.clear();
        tools.locked_nodes.clear();
        if let Some(mask) = self.visible_mask() {
            tools.visible_nodes.extend_from_slice(mask);
            if self.visibility.masks.counts.1 > 0 {
                tools
                    .locked_nodes
                    .extend_from_slice(&self.visibility.masks.locked);
            }
        }
    }
    pub(super) fn row_flags(&self, i: usize) -> RowFlags {
        if self.simulation {
            return RowFlags::default();
        }
        self.visibility
            .masks
            .rows
            .get(i)
            .copied()
            .unwrap_or_default()
    }
    pub(super) fn selectable(&self, i: usize) -> bool {
        self.simulation || self.visibility.selectable(i)
    }
    pub(in crate::editor) fn filter_counts(&self) -> (usize, usize) {
        if self.simulation {
            return (0, 0);
        }
        self.visibility.masks.counts
    }
    pub(super) fn rebuild_filters(&mut self) {
        let scope = self.isolation.as_ref().map(|s| s.visible.as_slice());
        self.visibility.refresh(&mut self.current, scope);
        self.range_anchor = None;
        self.rename = false;
    }
    pub(super) fn suspend_filters(&mut self, engine: &mut Engine, pause: bool) {
        if pause == self.visibility.suspended {
            return;
        }
        self.visibility.suspended = pause;
        if pause {
            self.end_isolation();
        }
        // Play owns its selection (the driver). Stop reapplies the whole document.
        if !self.simulation {
            self.rebuild_filters();
            self.visibility.sync(engine);
        }
    }
    pub(super) fn change_filter(&mut self, action: FilterAction) {
        use FilterAction::*;
        if self.filters_suspended() {
            return;
        }
        self.finish();
        let rules = &mut self.visibility.rules;
        match action {
            Hide(i) | Lock(i) => {
                let Some(node) = self.current.doc.nodes.get(i) else {
                    return;
                };
                let row = self
                    .visibility
                    .masks
                    .rows
                    .get(i)
                    .copied()
                    .unwrap_or_default();
                match action {
                    Hide(_) if !row.inherited_hidden => {
                        Preferences::toggle(&mut rules.hidden, &node.id)
                    }
                    Lock(_) if !row.inherited_locked => {
                        Preferences::toggle(&mut rules.locked, &node.id)
                    }
                    _ => return,
                }
            }
            HideSelected => rules.hidden.extend(self.current.selection_snapshot()),
            LockSelected => rules.locked.extend(self.current.selection_snapshot()),
            ShowAll => rules.hidden.clear(),
            UnlockAll => rules.locked.clear(),
            Reset => *rules = Preferences::default(),
        }
        self.rebuild_filters();
    }
    // Only IDs in the last saved scene can outlive the tab. In particular,
    // discarded placements cannot hide a future object with the same ID.
    pub(super) fn save_filters(&mut self) {
        let mut stable = self
            .isolation
            .as_ref()
            .map_or(&self.visibility.rules, |s| &s.original)
            .clone();
        stable.retain(&self.source.baseline);
        if let Err(e) = self.visibility.store.save(&stable) {
            self.message = Some(format!(
                "Görünüm yalnız bu oturumda / Visibility for this session only · {e}"
            ));
        }
    }
    pub(super) fn filter_warning(&self) -> Option<String> {
        self.visibility
            .store
            .warning()
            .map(|s| format!("Görünüm ayarları okunamadı / Cannot read visibility settings · {s}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::level::tests::sandbox;

    #[test]
    fn visibility_follows_ids_even_when_a_child_precedes_its_parent() {
        let root = sandbox("filter-order");
        files::create(&root, "main").unwrap();
        let mut level = Level::open(&root, "main").unwrap();
        let v = &mut level.current;
        v.doc = Document::parse(
            r#"{"schema":1,"nodes":[
            {"id":"leaf","parent":"branch"},{"id":"branch","parent":"root"},
            {"id":"root"},{"id":"other"}]}"#,
        )
        .unwrap();
        v.set_selection(vec!["other".into(), "leaf".into()]);
        level.change_filter(FilterAction::Hide(0));
        assert_eq!(level.current.selected_ids(), ["other"]);
        level.change_filter(FilterAction::Lock(1));
        level.change_filter(FilterAction::Hide(2));
        assert_eq!(level.filter_counts(), (3, 2));
        let leaf = level.row_flags(0);
        assert!(leaf.inherited_hidden && leaf.inherited_locked);
        level.current.doc.nodes.reverse();
        level.rebuild_filters();
        level.change_filter(FilterAction::Hide(1));
        assert_eq!(level.filter_counts(), (1, 2));
        assert!(level.row_flags(3).hidden && !level.row_flags(3).inherited_hidden);
        assert!(level.selectable(1) && !level.selectable(2));
        level.change_filter(FilterAction::ShowAll);
        assert!(level.row_flags(3).locked);
        level.change_filter(FilterAction::LockSelected);
        assert!(level.current.selected.is_none());
        level.change_filter(FilterAction::UnlockAll);
        assert!(level.visible_mask().is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
}
