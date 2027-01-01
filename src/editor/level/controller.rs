use super::*;
use crate::editor::{Editor, Panel, dock::Tab, inspect::Inspector, tools::Tools};

impl Editor {
    #[cfg(luma_editor_check)]
    pub fn trace_studio(&mut self) {
        self.gui.panel.level.as_mut().unwrap().studio_requested = true;
    }

    pub fn reset_view(&mut self, engine: &mut Engine) {
        if self
            .gui
            .panel
            .level
            .as_deref_mut()
            .is_some_and(Level::recenter_ride)
        {
            engine.reset_frame_history();
        } else {
            engine.reset_camera();
        }
    }

    pub fn is_document(&self) -> bool {
        self.gui.panel.level.is_some()
    }
    pub fn document_title(&self) -> Option<String> {
        self.gui.panel.level.as_ref().map(|s| {
            format!(
                "{}   /   {}   ·   Luma Editor",
                s.source.title, s.source.key
            )
        })
    }

    pub fn open_document(&mut self, engine: &mut Engine) -> Result<(), String> {
        let (path, key) = if let Some(request) = self.gui.hub.open_scene.take() {
            request
        } else if let Some(s) = self.gui.panel.level.as_mut() {
            (
                s.source.root.clone(),
                s.switch.take().unwrap_or_else(|| s.source.key.clone()),
            )
        } else {
            return Err("Sahne seçin".into());
        };
        let mut next = Level::open(&path, &key)?;
        next.apply(engine, next.current.clone(), true, false)?;
        egui::Popup::close_all(&self.gui.ctx);
        self.gui
            .hub
            .follow_document(&path, self.gui.panel.layout.lang);
        self.selected(None);
        self.set_paused(false);
        let p = &mut self.gui.panel;
        // Never carry a pending drop into a different project's catalog.
        p.dismiss();
        p.tools.spawn = None;
        p.share.stop();
        p.level = Some(Box::new(next));
        p.tools.editing = true;
        p.inspector.select(None);
        p.tab(Tab::Details);
        p.tab(Tab::Tree);
        p.record_added(format!("scenes/{key}.luma.scene.json"));
        Ok(())
    }

    pub fn play_document(&mut self, engine: &mut Engine) -> Result<(), String> {
        self.set_paused(false);
        let p = &mut self.gui.panel;
        let Some(level) = p.level.as_mut() else {
            return Ok(());
        };
        let start = p.tools.editing;
        let studio = level.in_studio();
        level.set_running(engine, start)?;
        if studio != level.in_studio() {
            // The isolated set has its own document, light and entity IDs.
            p.share.stop();
        }
        if start && level.ride.active() {
            p.tab(Tab::Details);
        }
        p.tools.editing = !start;
        p.tools.gizmo.cancel();
        self.gui.drawn = None;
        Ok(())
    }

    pub fn vehicle_step(&mut self, elapsed: f32) -> f32 {
        self.gui
            .panel
            .level
            .as_mut()
            .filter(|s| s.live_vehicle())
            .map_or(elapsed, |s| s.ride.live_step(elapsed))
    }

    pub fn document_drive(
        &mut self,
        engine: &mut Engine,
        extra: [f32; 4],
        camera: [f32; 4],
        dt: f32,
    ) -> Result<(), String> {
        let mut camera = camera;
        self.tune_camera(&mut camera);
        if let Some(level) = self.gui.panel.level.as_mut() {
            level.drive(engine, extra, camera, dt)?;
        }
        Ok(())
    }
    pub(in crate::editor) fn document_after(&mut self, engine: &mut Engine) -> Option<Action> {
        if self.gui.panel.level.as_ref().is_some_and(|l| {
            l.area.toggle_isolation
                || l.area.request.is_some()
                || l.filter_action.is_some()
                || l.sets.recalled
                || l.prefab_pending()
                || l.visibility.suspended != (self.gui.panel.share.active() || l.distributing())
        }) {
            self.gui.drawn = None;
            self.wake();
        }
        let p = &mut self.gui.panel;
        p.process_area(engine);
        let l = p.level.as_mut()?;
        let t = &mut p.tools;
        let spawn = t.spawn.take();
        if l.prefab_pending() && t.editing && !l.reviewing && t.confirm.is_none() {
            t.gizmo.cancel();
            t.delta = None;
            l.process_prefab(engine);
            self.gui.drawn = None;
            if std::mem::take(&mut l.show_details) {
                p.tab(Tab::Details);
            }
            return None;
        }
        if l.distributing() {
            t.gizmo.cancel();
            t.delta = None;
            t.cancel = false;
            l.update_distribution(engine);
            if !l.distributing() {
                l.suspend_filters(engine, p.share.active());
            }
            self.gui.drawn = None;
            return None;
        }
        let finished = !self.gui.ctx.input(|i| i.pointer.primary_down());
        let update = (|| -> Result<(), String> {
            if std::mem::take(&mut t.cancel) {
                l.next = None;
                t.delta = None;
                t.gizmo.cancel();
                l.rollback(engine)?;
            } else if let Some((_, change)) = t.delta.take() {
                l.transform(engine, change.pose, change.finished)?;
            } else if let Some((item, at)) = spawn
                && t.editing
                && t.confirm.is_none()
                && !l.reviewing
            {
                l.place(engine, item, at)?;
                l.show_details = true;
                t.gizmo.cancel();
                self.gui.drawn = None;
            } else if let Some(next) = l.next.take() {
                l.change(engine, next, finished)?;
            } else if finished {
                l.finish();
            }
            Ok(())
        })();
        if let Err(e) = update {
            l.message = Some(match l.rollback(engine) {
                Ok(()) => e,
                Err(restore) => format!("{e} · {restore}"),
            });
            t.gizmo.cancel();
        }
        if let Some(save) = t.resolution.take() {
            if save && let Err(e) = l.save() {
                if !l.dirty() {
                    // D1 succeeded but a local preference could not be written.
                    // Stay in the document so the user can retry that write.
                    t.confirm = None;
                    self.gui.hub.open_scene = None;
                }
                l.message = Some(e);
                self.gui.drawn = None;
                return None;
            }
            t.saved = save;
            l.reviewing = false;
            let out = t.confirm.take();
            t.confirmed = out;
            if save {
                p.record(Action::Save);
            }
            self.gui.drawn = None;
            return out;
        }
        if l.focus {
            l.focus = false;
            p.space.frame = true;
        }
        if l.studio_requested && t.editing && t.confirm.is_none() {
            return Some(Action::Play);
        }
        if l.switch.is_some() && t.confirm.is_none() {
            return Some(Action::OpenDocument);
        }
        if std::mem::take(&mut l.show_details) {
            p.tab(Tab::Details);
        }
        None
    }
}

impl Panel {
    pub(in crate::editor) fn document_action(&mut self, engine: &mut Engine, a: Action) {
        if let Some(l) = self.level.as_mut() {
            match l.act(engine, a) {
                Ok(()) => {
                    if matches!(
                        a,
                        Action::AddBox
                            | Action::AddSphere
                            | Action::AddPointLight
                            | Action::AddSpotLight
                            | Action::Duplicate
                    ) {
                        self.tab(Tab::Details);
                    }
                    self.tools.saved = false;
                    if a != Action::Save {
                        self.record(a);
                    }
                }
                Err(e) => l.message = Some(e),
            }
        }
    }
    pub(in crate::editor) fn document_pick(
        &mut self,
        engine: &Engine,
        x: f32,
        y: f32,
        mods: winit::keyboard::ModifiersState,
    ) {
        if let Some(level) = self.level.as_mut() {
            if level.in_studio() {
                return;
            }
            // A pick may arrive before the first paint after a change of mask.
            level.sync_markers(&mut self.tools);
            let light = self.tools.pick_light(x, y, self.inspector.lights());
            let id = light.or_else(|| {
                engine
                    .editor_pick(x, y)
                    .and_then(|k| engine.editor_object_id(k))
            });
            let picked = id
                .and_then(|n| engine.editor_document_node(n))
                .filter(|&i| level.selectable(i))
                .and_then(|i| level.current.doc.nodes.get(i))
                .map(|n| n.id.clone());
            level.choose(
                picked,
                mods.super_key() || mods.control_key(),
                mods.shift_key(),
                None,
            );
            level.reveal_node = level.current.selected.is_some();
            self.tools.gizmo.cancel();
            self.tab(Tab::Details);
        }
    }
}
impl Level {
    pub(in crate::editor) fn pending(&self) -> bool {
        self.gesture.is_some()
    }
    pub(super) fn rollback(&mut self, engine: &mut Engine) -> Result<(), String> {
        if let Some(old) = self.gesture.as_ref() {
            self.apply(engine, old.clone(), false, true)?;
            self.gesture = None;
        }
        Ok(())
    }
    pub(super) fn transform(
        &mut self,
        engine: &mut Engine,
        pose: Pose,
        finished: bool,
    ) -> Result<(), String> {
        // The handle reports an absolute pose anchored to the button press.
        let start = self.gesture.as_ref().unwrap_or(&self.current);
        if start.selected.is_some() {
            self.change(engine, start.transform_selection(pose)?, finished)?;
        }
        Ok(())
    }
    pub fn refresh(&mut self, engine: &Engine, tools: &mut Tools, inspector: &mut Inspector) {
        self.record_telemetry(engine);
        if self.in_studio() {
            let key = engine.editor_object_key(1);
            inspector.select(key);
            tools.refresh_level(engine, None, key);
            return;
        }
        let index = self.selection();
        let record = index.and_then(|i| self.current.doc.nodes.get(i));
        let id = index.map(|i| i as u32 + 1);
        let key = id.and_then(|i| engine.editor_object_key(i));
        if record.is_some_and(|n| n.light.is_some() && n.mesh.is_none()) {
            if let Some(id) = id {
                inspector.select_light(id);
            }
        } else {
            inspector.select(key);
        }
        let mut selected = None;
        if tools.editing
            && let Some(i) = index
            && let Ok(pose) = self.current.pivot()
        {
            selected = Some((key.unwrap_or(u64::MAX - i as u64), pose));
        }
        tools.refresh_level(engine, selected, key);
        self.sync_markers(tools);
        if selected.is_some() && self.current.multiple() {
            self.mark_selection(engine, tools);
        }
    }
}
