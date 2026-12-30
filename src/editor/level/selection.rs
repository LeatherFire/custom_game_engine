//! Ordered editor-only selection. The last ID is the primary for existing
//! single-object tools, the inspector and the read-only MCP snapshot.
use super::*;

impl Version {
    pub(in crate::editor) fn multiple(&self) -> bool {
        !self.others.is_empty()
    }
    pub(super) fn selected_ids(&self) -> Vec<&str> {
        self.others
            .iter()
            .chain(&self.selected)
            .map(String::as_str)
            .collect()
    }
    pub(super) fn selection_snapshot(&self) -> Vec<String> {
        self.others.iter().chain(&self.selected).cloned().collect()
    }
    pub(super) fn contains_selected(&self, id: &str) -> bool {
        self.selected.as_deref() == Some(id) || self.others.iter().any(|s| s == id)
    }
    pub(super) fn select_only(&mut self, id: Option<String>) {
        self.others.clear();
        self.selected = id;
    }
    pub(super) fn set_selection(&mut self, mut ids: Vec<String>) {
        let mut seen = HashSet::new();
        ids.reverse();
        ids.retain(|id| seen.insert(id.clone()));
        ids.reverse();
        self.selected = ids.pop();
        self.others = ids;
    }
    // Preserve document order and omit descendants of any selected ancestor.
    pub(super) fn roots(&self) -> Vec<usize> {
        let chosen: HashSet<_> = self.selected_ids().into_iter().collect();
        let parents: HashMap<_, _> = self
            .doc
            .nodes
            .iter()
            .filter_map(|n| Some((n.id.as_str(), n.parent.as_deref()?)))
            .collect();
        self.doc
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| {
                let mut id = n.id.as_str();
                if !chosen.contains(id) {
                    return None;
                }
                while let Some(parent) = parents.get(id) {
                    if chosen.contains(parent) {
                        return None;
                    }
                    id = parent;
                }
                Some(i)
            })
            .collect()
    }
}

impl Level {
    // Shift in the viewport is additive. With an ordered list it extends
    // from the original anchor, including only rows visible under the filter.
    pub(super) fn choose(
        &mut self,
        id: Option<String>,
        toggle: bool,
        shift: bool,
        rows: Option<&[(usize, usize, bool)]>,
    ) {
        if let Some(id) = id.as_deref()
            && let Ok(i) = self.current.doc.index(id)
            && !self.selectable(i)
        {
            return;
        }
        self.finish();
        self.rename = false;
        let v = &mut self.current;
        if let (true, Some(rows), Some(end)) = (shift, rows, id.as_deref()) {
            let find = |id: &str| rows.iter().position(|&(i, _, _)| v.doc.nodes[i].id == id);
            if let Some(start) = self
                .range_anchor
                .as_deref()
                .filter(|s| v.contains_selected(s))
                .or(v.selected.as_deref())
                && let (Some(a), Some(b)) = (find(start), find(end))
            {
                self.range_anchor = Some(start.to_owned());
                let mut ids = if toggle {
                    v.selection_snapshot()
                } else {
                    vec![]
                };
                ids.extend(
                    rows[a.min(b)..=a.max(b)]
                        .iter()
                        .filter(|&&(i, _, _)| self.simulation || self.visibility.selectable(i))
                        .map(|&(i, _, _)| v.doc.nodes[i].id.clone()),
                );
                ids.push(end.to_owned());
                v.set_selection(ids);
                return;
            }
        }
        if toggle || (shift && rows.is_none()) {
            let Some(id) = id else { return };
            let mut ids = v.selection_snapshot();
            if toggle && v.contains_selected(&id) {
                ids.retain(|s| *s != id);
            } else {
                ids.push(id);
            }
            v.set_selection(ids);
        } else {
            v.select_only(id);
        }
        self.range_anchor = None;
    }
}

impl Level {
    pub(super) fn mark_selection(&self, engine: &Engine, tools: &mut crate::editor::tools::Tools) {
        let v = &self.current;
        let keys = engine.editor_document_keys();
        let Ok(world) = v.doc.resolve() else { return };
        let chosen: HashSet<_> = v.selected_ids().into_iter().collect();
        for (i, node) in v.doc.nodes.iter().enumerate() {
            if !chosen.contains(node.id.as_str()) {
                continue;
            }
            let primary = v.selected.as_ref() == Some(&node.id);
            if let Some(points) = keys
                .get(&(i as u32 + 1))
                .and_then(|&key| engine.editor_bounds(key))
            {
                if !primary {
                    tools.secondary.push(points);
                }
            } else {
                tools.markers.push((world[i].position.to_array(), primary));
            }
        }
    }

    pub(in crate::editor) fn frame_branch(&self) -> bool {
        self.current.multiple()
            || self.current.selected.as_ref().is_some_and(|id| {
                self.current
                    .doc
                    .nodes
                    .iter()
                    .any(|node| node.parent.as_ref() == Some(id))
            })
    }

    pub(in crate::editor) fn frame_selection(&self, engine: &Engine) -> Option<(glam::DVec3, f64)> {
        use glam::DVec3;
        let mask = self.current.selected_branch_indices().ok()?;
        let keys = engine.editor_document_keys();
        let origin = DVec3::from_array(engine.editor_camera().1);
        let world = self.current.doc.resolve().ok()?;
        let mut min = DVec3::splat(f64::INFINITY);
        let mut max = -min;
        let visible = self.visible_mask();
        for (i, member) in mask.into_iter().enumerate() {
            if !member || visible.is_some_and(|v| !v[i]) {
                continue;
            }
            if let Some(points) = keys
                .get(&(i as u32 + 1))
                .and_then(|&key| engine.editor_bounds(key))
            {
                for p in points {
                    let p = origin + DVec3::from_array(p.map(f64::from));
                    min = min.min(p);
                    max = max.max(p);
                }
            } else {
                min = min.min(world[i].position);
                max = max.max(world[i].position);
            }
        }
        min.is_finite()
            .then(|| ((min + max) * 0.5, (min.distance(max) * 0.5).max(0.55)))
    }
}
