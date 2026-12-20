//! AppKit commands and workspace widgets share the same transactions.
use super::{
    Action, Editor,
    dock::Tab,
    mac_menu::{self, Command},
};
use luma_engine::Engine;
use winit::window::Window;

impl Editor {
    pub fn editing(&self) -> bool {
        self.gui.panel.tools.editing
    }
    pub fn dirty(&self) -> bool {
        self.gui.panel.tools.doc.dirty()
    }

    pub fn bind(&mut self, engine: &mut Engine, revision: &str) {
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
        panel.tools.gizmo.cancel();
        panel.tools.delta = None;
        panel.tools.selected = None;
        panel.tools.saved = false;
        self.gui.drawn = None;
    }

    pub fn pick(&mut self, engine: &Engine, x: f32, y: f32) {
        let p = &mut self.gui.panel;
        let key = engine.editor_pick(x, y);
        p.inspector.select(key);
        p.tab(Tab::Details);
        p.tools.gizmo.cancel();
        self.gui.drawn = None;
    }

    // Called for keyboard shortcuts, window close, toolbar and native menus.
    pub fn guard(&mut self, window: &Window, action: Action) -> bool {
        if self.gui.panel.tools.confirmed.take() == Some(action) {
            return false;
        }
        if self.gui.panel.tools.confirm.is_some() {
            return true;
        }
        if self.dirty()
            && matches!(
                action,
                Action::Select(_) | Action::Restart | Action::Quit | Action::Play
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

    pub fn edit_action(&mut self, engine: &mut Engine, action: Action) {
        let p = &mut self.gui.panel;
        if !p.tools.editing {
            return;
        }
        let l = p.layout.lang;
        let t = &mut p.tools;
        let result = match action {
            Action::Save if t.doc.can_save() => t.doc.save(l).map(|_| {
                t.saved = true;
            }),
            Action::Undo | Action::Redo => t.doc.step(engine, action == Action::Redo).map(|key| {
                if key.is_some() {
                    p.inspector.select(key);
                }
            }),
            Action::Ground | Action::Revert => {
                let Some(key) = p.inspector.selected_key() else {
                    return;
                };
                t.doc.position(engine, key, action == Action::Ground, l)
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
        let p = &mut self.gui.panel;
        let t = &mut p.tools;
        if t.cancel || t.delta.is_some() {
            let result = if std::mem::take(&mut t.cancel) {
                t.delta = None;
                t.gizmo.cancel();
                t.doc.cancel(engine)
            } else if let Some((key, change)) = t.delta.take() {
                t.doc.change(engine, key, change)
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
        self.menu.sync(mac_menu::State {
            lang: p.layout.lang,
            paused: self.paused(),
            visible: self.visible,
            flags: super::flags(engine),
            tabs: Tab::ALL.map(|tab| p.layout.current(tab)),
            can_save: t.doc.can_save(),
            can_undo: editing && t.doc.can_undo(),
            can_redo: editing && t.doc.can_redo(),
            typing: self.gui.ctx.wants_keyboard_input(),
            editable: editing && t.selected.is_some(),
            editing,
        });
        let command = self.menu.next()?;
        if t.confirm.is_some() {
            return None;
        }
        self.gui.drawn = None;
        if !self.visible
            && matches!(
                command,
                Command::Open
                    | Command::Tab(_)
                    | Command::ResetLayout
                    | Command::Help
                    | Command::Language(_)
            )
        {
            self.toggle(window);
        }
        let p = &mut self.gui.panel;
        p.dismiss();
        match command {
            Command::Open => p.open_scenes(),
            Command::Save => return Some(Action::Save),
            Command::Undo => return Some(Action::Undo),
            Command::Redo => return Some(Action::Redo),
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
            Command::Help => p.help(),
            Command::Language(lang) => p.layout.lang = lang,
        }
        window.request_redraw();
        None
    }
}
