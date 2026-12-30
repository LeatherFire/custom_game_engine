//! AppKit commands and workspace widgets share the same transactions.
use super::{
    Action, Editor,
    content::PlaceKind,
    dock::Tab,
    edit::{LightSpec, SpawnKind, SpawnSpec},
    gizmo::Tool,
    mac_menu::{self, Command},
};
use luma_engine::{Engine, game::LightKind};
use winit::window::Window;

impl Editor {
    pub fn editing(&self) -> bool {
        self.gui.panel.tools.editing
    }
    pub fn dirty(&self) -> bool {
        self.gui
            .panel
            .level
            .as_ref()
            .map_or_else(|| self.gui.panel.tools.doc.dirty(), |s| s.dirty())
    }

    pub fn bind(&mut self, engine: &mut Engine, revision: &str) {
        if self.is_document() {
            return;
        }
        let name = if engine.showing_model() {
            "lantern"
        } else {
            crate::native::SCENES[self.scene as usize]
        };
        let panel = &mut self.gui.panel;
        match panel
            .tools
            .doc
            .bind(engine, name, revision, &self.directory, panel.layout.lang)
        {
            Ok(false) => return,
            Err(error) => panel.error(error),
            Ok(true) => {}
        }
        panel.space.join = None;
        panel.tools.gizmo.cancel();
        panel.tools.delta = None;
        panel.tools.light_delta = None;
        panel.tools.surface_delta = None;
        panel.tools.spawn = None;
        panel.tools.selected = None;
        panel.tools.selected_light = None;
        panel.tools.saved = false;
        self.gui.drawn = None;
    }

    pub fn pick(&mut self, engine: &Engine, x: f32, y: f32) {
        let p = &mut self.gui.panel;
        if p.level.is_some() {
            p.document_pick(engine, x, y, self.pick_mods);
            self.gui.drawn = None;
            return;
        }
        if p.tools.editing
            && (p.space.join.is_some() || (self.mods.shift_key() && p.tools.selected.is_some()))
        {
            p.snap_to_object(engine, engine.editor_pick(x, y));
        } else if let Some(light_id) = p.tools.pick_light(x, y, p.inspector.lights()) {
            p.inspector.select_light(light_id);
        } else {
            let key = engine.editor_pick(x, y);
            p.inspector.select(key);
        }
        p.tab(Tab::Details);
        p.tools.gizmo.cancel();
        self.gui.drawn = None;
    }

    // Called for keyboard shortcuts, window close, toolbar and native menus.
    pub fn guard(&mut self, window: &Window, action: Action) -> bool {
        if self
            .gui
            .panel
            .level
            .as_ref()
            .is_some_and(|l| l.prefab_reviewing())
        {
            return true;
        }
        if let Some(level) = self.gui.panel.level.as_mut().filter(|s| s.distributing()) {
            if action == Action::Quit {
                level.cancel_distribution();
            }
            return true;
        }
        if self.gui.panel.tools.confirmed.take() == Some(action) {
            return false;
        }
        if self.gui.panel.tools.confirm.is_some() {
            return true;
        }
        if self.dirty()
            && !(self.is_document() && action == Action::Play)
            && matches!(
                action,
                Action::Select(_)
                    | Action::Restart
                    | Action::Quit
                    | Action::OpenDocument
                    | Action::Play
            )
        {
            if !self.visible {
                self.toggle(window);
            }
            let panel = &mut self.gui.panel;
            panel.dismiss();
            panel.tools.confirm = Some(action);
            panel.tools.blocked_message = None;
            self.gui.drawn = None;
            return true;
        }
        false
    }

    pub fn play(&mut self) {
        self.gui.panel.tools.editing = !self.editing();
        self.set_paused(false);
        self.gui.panel.tools.gizmo.cancel();
        self.gui.drawn = None;
    }

    fn spawn_item(&mut self, engine: &mut Engine, item: PlaceKind, at: Option<[f32; 2]>) {
        let p = &mut self.gui.panel;
        if !p.tools.editing {
            return;
        }
        let l = p.layout.lang;
        let [x, y] = at.unwrap_or([0.5, 0.5]);
        let Some(pos) = engine.editor_place_point(x, y) else {
            p.error(
                l.t(
                    "Yerleştirme konumu hesaplanamadı.",
                    "Could not compute drop position.",
                )
                .into(),
            );
            self.gui.drawn = None;
            return;
        };
        match item {
            // Prefab keys are meaningful only inside their project document.
            PlaceKind::Prefab(_) => return,
            PlaceKind::Light(kind) => {
                // Place lights 1.5 m above the hit point so they immediately illuminate surfaces.
                let light_pos = [pos[0], pos[1] + 1.5, pos[2]];
                let (spec, label) = match kind {
                    LightKind::Point => (
                        LightSpec::default_point(light_pos),
                        l.t("Nokta ışık", "Point light").to_owned(),
                    ),
                    LightKind::Spot => (
                        LightSpec::default_spot(light_pos),
                        l.t("Spot ışık", "Spot light").to_owned(),
                    ),
                };
                match p.tools.doc.spawn_light(engine, spec) {
                    Ok(id) => {
                        p.inspector.sync(engine);
                        p.inspector.select_light(id);
                        p.tab(Tab::Details);
                        p.tools.gizmo.cancel();
                        if p.tools.tool == Tool::Select {
                            p.tools.tool = Tool::Move;
                        }
                        p.record_added(label);
                    }
                    Err(error) => p.error(error),
                }
            }
            PlaceKind::Object(kind) => {
                let (spec, label) = match kind {
                    SpawnKind::Box => (SpawnSpec::default_box(pos), l.t("Küp", "Cube").to_owned()),
                    SpawnKind::Sphere => (
                        SpawnSpec::default_sphere(pos),
                        l.t("Küre", "Sphere").to_owned(),
                    ),
                    SpawnKind::Model { path } => {
                        let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
                        (SpawnSpec::default_model(path, pos), name)
                    }
                };
                match p.tools.doc.spawn(engine, spec, true) {
                    Ok(key) => {
                        p.inspector.sync(engine);
                        p.inspector.select(Some(key));
                        p.tab(Tab::Details);
                        p.tools.gizmo.cancel();
                        if p.tools.tool == Tool::Select {
                            p.tools.tool = Tool::Move;
                        }
                        p.record_added(label);
                    }
                    Err(error) => p.error(error),
                }
            }
        }
        self.gui.drawn = None;
    }

    pub fn edit_action(&mut self, engine: &mut Engine, action: Action) {
        if !self.gui.panel.tools.editing {
            return;
        }
        if self.is_document() {
            self.gui.panel.document_action(engine, action);
            self.gui.drawn = None;
            return;
        }
        match action {
            Action::AddBox => {
                self.spawn_item(engine, PlaceKind::Object(SpawnKind::Box), None);
                return;
            }
            Action::AddSphere => {
                self.spawn_item(engine, PlaceKind::Object(SpawnKind::Sphere), None);
                return;
            }
            Action::AddPointLight => {
                self.spawn_item(engine, PlaceKind::Light(LightKind::Point), None);
                return;
            }
            Action::AddSpotLight => {
                self.spawn_item(engine, PlaceKind::Light(LightKind::Spot), None);
                return;
            }
            _ => {}
        }
        let p = &mut self.gui.panel;
        let l = p.layout.lang;
        let t = &mut p.tools;
        let result = match action {
            Action::Save if t.doc.can_save() => t.doc.save(l).map(|_| {
                t.saved = true;
            }),
            Action::Undo | Action::Redo => match t.doc.step(engine, action == Action::Redo) {
                Ok(key) => {
                    let light_id = t.doc.take_last_light();
                    p.inspector.sync(engine);
                    if let Some(id) = light_id {
                        p.inspector.select_light(id);
                    } else if key.is_some() {
                        p.inspector.select(key);
                    }
                    Ok(())
                }
                Err(err) => Err(err),
            },
            Action::Duplicate => {
                if let Some(light_id) = p.inspector.selected_light() {
                    if t.doc.light_target(light_id).is_none() {
                        return;
                    }
                    match t.doc.duplicate_light(engine, light_id) {
                        Ok(new_id) => {
                            t.gizmo.cancel();
                            p.inspector.sync(engine);
                            p.inspector.select_light(new_id);
                            p.tab(Tab::Details);
                            Ok(())
                        }
                        Err(err) => Err(err),
                    }
                } else {
                    let Some(key) = p.inspector.selected_key() else {
                        return;
                    };
                    if t.doc.target(key).is_none() {
                        return;
                    }
                    match t.doc.duplicate(engine, key) {
                        Ok(new_key) => {
                            t.gizmo.cancel();
                            p.inspector.sync(engine);
                            p.inspector.select(Some(new_key));
                            p.tab(Tab::Details);
                            Ok(())
                        }
                        Err(err) => Err(err),
                    }
                }
            }
            Action::Delete => {
                if let Some(light_id) = p.inspector.selected_light() {
                    if t.doc.light_target(light_id).is_none() {
                        return;
                    }
                    t.doc.delete_light(engine, light_id).map(|_| {
                        p.inspector.sync(engine);
                        p.inspector.select(None);
                        t.gizmo.cancel();
                    })
                } else {
                    let Some(key) = p.inspector.selected_key() else {
                        return;
                    };
                    if t.doc.target(key).is_none() {
                        return;
                    }
                    t.doc.delete(engine, key).map(|_| {
                        p.inspector.sync(engine);
                        p.inspector.select(None);
                        t.gizmo.cancel();
                    })
                }
            }
            Action::Revert => {
                if let Some(light_id) = p.inspector.selected_light() {
                    t.doc.revert_light(engine, light_id)
                } else {
                    let Some(key) = p.inspector.selected_key() else {
                        return;
                    };
                    t.doc.position(engine, key, false, l)
                }
            }
            Action::Ground => {
                let Some(key) = p.inspector.selected_key() else {
                    return;
                };
                t.doc.position(engine, key, true, l)
            }
            _ => return,
        };
        match result {
            Ok(()) => p.record(action),
            Err(error) => p.error(error),
        }
        self.gui.drawn = None;
    }
    pub(super) fn after_paint(&mut self, engine: &mut Engine) -> Option<Action> {
        if self.gui.panel.apply_view(engine) {
            self.gui.drawn = None;
        }
        if self.is_document() {
            return self.document_after(engine);
        }
        if let Some((item, at)) = self.gui.panel.tools.spawn.take() {
            self.spawn_item(engine, item, at);
        }
        let p = &mut self.gui.panel;
        let t = &mut p.tools;
        if t.cancel || t.delta.is_some() || t.light_delta.is_some() || t.surface_delta.is_some() {
            let result = if std::mem::take(&mut t.cancel) {
                t.delta = None;
                t.light_delta = None;
                t.surface_delta = None;
                t.gizmo.cancel();
                t.doc.cancel(engine)
            } else if let Some((key, change)) = t.delta.take() {
                t.doc.change(engine, key, change)
            } else if let Some((id, change)) = t.light_delta.take() {
                t.doc.change_light(engine, id, change)
            } else if let Some((key, change)) = t.surface_delta.take() {
                t.doc.change_surface(engine, key, change)
            } else {
                Ok(())
            };
            if let Err(error) = result {
                t.gizmo.cancel();
                let _ = t.doc.cancel(engine);
                p.error(error)
            }
            self.gui.drawn = None;
        }
        let t = &mut p.tools;
        let save = t.resolution.take()?;
        if save && let Err(e) = t.doc.save(p.layout.lang) {
            t.blocked_message = Some(e);
            self.gui.drawn = None;
            return None;
        }
        let action = t.confirm.take();
        // Keep the document until the replacement VM produces a valid first
        // frame. A failed open must leave both the scene and history intact.
        t.confirmed = action;
        self.gui.drawn = None;
        action
    }

    pub fn native_action(&mut self, window: &Window, engine: &Engine) -> Option<Action> {
        let p = &self.gui.panel;
        let t = &p.tools;
        let editing = t.editing;
        if self.gui.hub.closing && !self.gui.hub.busy() {
            return Some(Action::Quit);
        }
        self.menu.sync(mac_menu::State {
            projects: self.projects(),
            source: self.gui.hub.coding() && !self.gui.hub.mapping(),
            busy: self.gui.hub.busy() || self.gui.hub.mapping(),
            lang: p.layout.lang,
            paused: self.paused(),
            visible: self.visible,
            flags: super::flags(engine),
            frame_gen_supported: engine.frame_generation_supported(),
            tabs: Tab::ALL.map(|tab| p.layout.current(tab)),
            can_save: if self.gui.hub.coding() {
                self.gui.hub.source_dirty()
            } else {
                p.level
                    .as_ref()
                    .map_or_else(|| t.doc.can_save(), |s| editing && s.dirty())
            },
            can_undo: editing
                && p.level
                    .as_ref()
                    .map_or_else(|| t.doc.can_undo(), |s| s.can_undo()),
            can_redo: editing
                && p.level
                    .as_ref()
                    .map_or_else(|| t.doc.can_redo(), |s| s.can_redo()),
            can_add: editing && !t.doc.blocked(),
            typing: self.gui.ctx.wants_keyboard_input() || egui::Popup::is_any_open(&self.gui.ctx),
            editable: editing && (t.selected.is_some() || t.selected_light.is_some()),
            editing,
        });
        let command = self.menu.next()?;
        if t.confirm.is_some() {
            return None;
        }
        self.gui.drawn = None;
        if self.projects() {
            match command {
                Command::Save => self.gui.hub.save_source(),
                Command::Projects if self.gui.hub.coding() => self.gui.hub.source_home(),
                Command::NewProject => self.gui.hub.new_project(),
                Command::Projects => self.gui.hub.show_projects(self.gui.hub.returning),
                Command::Open => self.gui.hub.choose(self.gui.panel.layout.lang),
                Command::Language(lang) => self.gui.panel.layout.lang = lang,
                _ => (),
            }
            window.request_redraw();
            return None;
        }
        if !self.visible
            && matches!(
                command,
                Command::Open
                    | Command::Tab(_)
                    | Command::ResetLayout
                    | Command::Settings
                    | Command::Share
                    | Command::Help
                    | Command::Language(_)
            )
        {
            self.toggle(window);
        }
        let p = &mut self.gui.panel;
        p.dismiss();
        match command {
            Command::Projects => return Some(Action::Projects),
            Command::NewProject => {
                self.open_projects(true);
                self.gui.hub.new_project();
                return Some(Action::Projects);
            }
            Command::Open => p.open_scenes(),
            Command::Save => return Some(Action::Save),
            Command::Undo => return Some(Action::Undo),
            Command::Redo => return Some(Action::Redo),
            Command::AddBox => return Some(Action::AddBox),
            Command::AddSphere => return Some(Action::AddSphere),
            Command::AddPointLight => return Some(Action::AddPointLight),
            Command::AddSpotLight => return Some(Action::AddSpotLight),
            Command::Duplicate => return Some(Action::Duplicate),
            Command::Delete => return Some(Action::Delete),
            Command::Ground => return Some(Action::Ground),
            Command::Revert => return Some(Action::Revert),
            Command::Reset => return Some(Action::Reset),
            Command::Restart => return Some(Action::Restart),
            Command::Play => return Some(Action::Play),
            Command::Pause => return Some(Action::Pause),
            Command::Hide => return Some(Action::Hide),
            Command::Toggle(key) => return Some(Action::Toggle(key)),
            Command::Tab(tab) => p.tab(tab),
            Command::ResetLayout => p.layout.reset(),
            Command::Settings => p.space.show(p.space.page),
            Command::Share => p.share.open = true,
            Command::Help => p.help(),
            Command::Language(lang) => p.layout.lang = lang,
        }
        window.request_redraw();
        None
    }
}
