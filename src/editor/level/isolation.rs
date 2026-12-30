//! UI12 · The filter belongs to the open tab, never to a scene version.
use super::*;
use crate::editor::{Panel, dock::Tab};
use egui::Modifiers;

#[derive(Default)]
pub(super) struct Isolation {
    // Never cache ECS keys. Document edits rebuild the world and reorder IDs.
    roots: HashSet<String>,
    pub(super) original: visibility::Preferences,
    pub(super) visible: Vec<bool>,
}

impl Isolation {
    fn rebuild(&mut self, doc: &Document) {
        let mut children: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut pending = Vec::new();
        for (i, node) in doc.nodes.iter().enumerate() {
            if self.roots.contains(&node.id) {
                pending.push(i);
            }
            if let Some(parent) = node.parent.as_deref() {
                children.entry(parent).or_default().push(i);
            }
        }
        self.visible.clear();
        self.visible.resize(doc.nodes.len(), false);
        while let Some(i) = pending.pop() {
            if !std::mem::replace(&mut self.visible[i], true)
                && let Some(branch) = children.get(doc.nodes[i].id.as_str())
            {
                pending.extend(branch);
            }
        }
    }
}

impl Level {
    pub(in crate::editor) fn selection_count(&self) -> usize {
        self.current.others.len() + usize::from(self.current.selected.is_some())
    }

    pub(in crate::editor) fn isolated(&self) -> bool {
        !self.simulation && self.isolation.is_some()
    }

    // The per-scene filters at entry are restored even when the user
    // changes visibility or locks while editing the isolated branch.
    pub(super) fn end_isolation(&mut self) {
        if let Some(scope) = self.isolation.take() {
            self.visibility.rules = scope.original;
            self.reveal_node = true;
            self.range_anchor = None;
        }
    }

    // A group may gain or lose children, or be replaced by an undo. Include
    // freshly placed nodes, copies and groups. Never edit a hidden selection.
    pub(super) fn refresh_isolation(&mut self, next: &Version) {
        let Some(filter) = &mut self.isolation else {
            return;
        };
        let previous: HashSet<_> = self
            .current
            .doc
            .nodes
            .iter()
            .map(|n| n.id.as_str())
            .collect();
        for id in next.selected_ids() {
            if !previous.contains(id) {
                filter.roots.insert(id.to_owned());
            }
        }
        filter.rebuild(&next.doc);
        let chosen: HashSet<_> = next.selected_ids().into_iter().collect();
        if !filter.visible.contains(&true)
            || next
                .doc
                .nodes
                .iter()
                .enumerate()
                .any(|(i, n)| !filter.visible[i] && chosen.contains(n.id.as_str()))
        {
            self.end_isolation();
        }
    }

    pub(super) fn toggle_isolation(&mut self, engine: &mut Engine) -> Result<(), String> {
        if self.filters_suspended() {
            return Ok(());
        }
        self.finish();
        if self.isolation.is_some() {
            self.end_isolation();
        } else {
            let visible = self.current.selected_branch_indices()?;
            let roots = self.current.selection_snapshot().into_iter().collect();
            self.isolation = Some(Isolation {
                roots,
                visible,
                original: self.visibility.rules.clone(),
            });
            self.reveal_node = true;
            self.range_anchor = None;
        }
        self.rebuild_filters();
        self.visibility.sync(engine);
        Ok(())
    }

    // Stabilize the order independently of hash iteration, renderer batches or
    // drag direction. A repeated vehicle part never toggles the same ID twice.
    fn select_area(&mut self, hits: HashSet<u32>, mods: Modifiers) {
        let toggle = mods.command || mods.ctrl;
        let mut ids = if toggle || mods.shift {
            self.current.selection_snapshot()
        } else {
            vec![]
        };
        let old: HashSet<_> = ids.iter().cloned().collect();
        let mut removed = HashSet::new();
        for (i, node) in self.current.doc.nodes.iter().enumerate() {
            if !hits.contains(&(i as u32 + 1)) || !self.selectable(i) {
                continue;
            }
            if !old.contains(&node.id) {
                ids.push(node.id.clone());
            } else if toggle {
                removed.insert(node.id.as_str());
            }
        }
        ids.retain(|id| !removed.contains(id.as_str()));
        self.finish();
        self.current.set_selection(ids);
        self.range_anchor = None;
        self.rename = false;
        self.reveal_node = self.current.selected.is_some();
    }
}

impl Panel {
    pub(in crate::editor) fn process_area(&mut self, engine: &mut Engine) {
        let Some(level) = self.level.as_deref_mut() else {
            return;
        };
        let l = self.layout.lang;
        let sharing = self.share.active();
        // Only complete documents are shared with MCP or used for scatter.
        level.suspend_filters(engine, level.distributing() || sharing);
        if !self.tools.editing
            || level.distributing()
            || level.reviewing
            || level.prefab_reviewing()
            || self.tools.confirm.is_some()
        {
            level.area.cancel();
            level.filter_action = None;
            return;
        }
        if std::mem::take(&mut level.sets.recalled) {
            self.tools.gizmo.cancel();
            self.tools.delta = None;
            return;
        }
        if let Some(action) = level.filter_action.take() {
            if level.filters_suspended() {
                return;
            }
            level.area.cancel();
            self.tools.gizmo.cancel();
            self.tools.delta = None;
            level.change_filter(action);
            level.visibility.sync(engine);
            if !level.isolated() {
                level.save_filters();
            }
            return;
        }
        if std::mem::take(&mut level.area.toggle_isolation) {
            level.area.cancel();
            self.tools.gizmo.cancel();
            if sharing {
                self.space
                    .tell(l.t("Yalıtmak için paylaşımı durdur", "Stop sharing to isolate"));
            } else if !level.isolated() && level.current.selected.is_none() {
                self.space
                    .tell(l.t("Önce bir nesne seç", "Select an object first"));
            } else if let Err(e) = level.toggle_isolation(engine) {
                level.message = Some(e);
            }
            return;
        }
        let Some((rect, mods)) = level.area.request.take() else {
            return;
        };
        self.tools.gizmo.cancel();
        // A pending nudge belongs to the selection before this gesture.
        self.tools.delta = None;
        if rect[0] == rect[2] && rect[1] == rect[3] {
            use winit::keyboard::ModifiersState as Keys;
            let mut keys = Keys::empty();
            keys.set(Keys::SHIFT, mods.shift);
            keys.set(Keys::SUPER, mods.command || mods.ctrl);
            self.document_pick(engine, rect[0], rect[1], keys);
            return;
        }
        let mut hits: HashSet<_> = engine
            .editor_area_hits(rect, level.area.through)
            .into_iter()
            .collect();
        if !self.tools.hide_lights {
            let unit = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1., 1.));
            let area = egui::Rect::from_min_max(
                egui::pos2(rect[0], rect[1]),
                egui::pos2(rect[2], rect[3]),
            );
            for light in self.inspector.lights() {
                if let Some(pos) = self.tools.project(unit, light.spec.position)
                    && area.contains(pos)
                {
                    hits.insert(light.id);
                }
            }
        }
        level.select_area(hits, mods);
        self.tab(Tab::Details);
    }
}
