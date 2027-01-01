//! Optional native editor. The host owns input and scene state. Only the last
//! color attachment is shared with the panel, never the renderer's histories.
mod cards;
mod content;
mod controller;
mod dock;
mod edit;
mod gizmo;
mod icons;
mod inspect;
mod level;
mod mac_menu;
mod panel;
mod projects;
mod sharing;
mod standby;
pub(crate) use sharing::Rendered;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../examples/support/mod.rs"]
mod support;
#[cfg(test)]
mod tests;
mod theme;
mod timing;
mod tools;
mod workspace;

pub use self::dock::Layout;
use egui_wgpu_backend::{RenderPass, ScreenDescriptor};
use luma_engine::Engine;
pub use panel::{Action, OptionKey};
use panel::{Panel, State};
use std::{
    error::Error,
    time::{Duration, Instant},
};
use winit::{
    event::{MouseButton, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct Editor {
    pub visible: bool,
    scene: u8,
    gui: Gui,
    still: standby::Standby,
    events: egui_winit::State,
    pointer: Option<winit::dpi::PhysicalPosition<f64>>,
    pressed_in_panel: bool,
    command: bool,
    mods: winit::keyboard::ModifiersState,
    pick_mods: winit::keyboard::ModifiersState,
    saved_preferences: workspace::Preferences,
    protect_preferences: bool,
    saved: Layout,
    menu: mac_menu::Menu,
    directory: std::path::PathBuf,
    pub quit: bool,
}

impl Editor {
    pub fn new(window: &Window, engine: &Engine, scene: u8, layout: Layout) -> Result<Self> {
        let mut gui = Gui::new(engine)?;
        gui.panel.layout = layout.clone();
        gui.panel.tools.editing = true;
        let prefs = workspace::Preferences::load();
        let protect_preferences = prefs.is_err();
        if protect_preferences {
            gui.panel.error(
                layout
                    .lang
                    .t(
                        "Tercih kaydı okunamadı. Ayarlar bu oturumda saklanmayacak.",
                        "Could not read preferences. Changes will stay in this session.",
                    )
                    .into(),
            );
        }
        let saved_preferences = prefs.unwrap_or_default();
        gui.panel.space.prefs = saved_preferences.clone();
        let events = egui_winit::State::new(
            gui.ctx.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(engine.device.limits().max_texture_dimension_2d as usize),
        );
        Ok(Self {
            visible: true,
            menu: mac_menu::Menu::new(),
            directory: edit::directory(),
            quit: false,
            command: false,
            mods: Default::default(),
            pick_mods: Default::default(),
            saved_preferences,
            protect_preferences,
            saved: layout,
            scene,
            gui,
            still: Default::default(),
            events,
            pointer: None,
            pressed_in_panel: false,
        })
    }

    pub fn viewport(&self, window: &Window) -> [u32; 4] {
        let s = window.inner_size();
        if self.visible {
            self.gui
                .panel
                .layout
                .physical(s.width, s.height, window.scale_factor())
        } else {
            [0, 0, s.width.max(1), s.height.max(1)]
        }
    }
    pub fn presented(
        &mut self,
        wait: Instant,
        acquired: Instant,
        kind: crate::native::Presentation,
    ) {
        let end = Instant::now();
        if std::mem::take(&mut self.still.skip_interval) || !self.visible || self.resting() {
            self.gui.panel.rates.end = None;
            return;
        }
        self.gui.panel.rates.submit(wait, acquired, end, kind);
    }
    pub fn lang(&self) -> bool {
        self.gui.panel.layout.lang == theme::Lang::En
    }
    pub fn paused(&self) -> bool {
        self.gui.paused
    }
    pub fn set_paused(&mut self, paused: bool) {
        self.gui.paused = paused;
    }
    pub fn error(&mut self, msg: String) {
        self.gui.panel.error(msg);
        self.gui.drawn = None;
    }
    pub fn record(&mut self, action: Action) {
        self.gui.panel.record(action);
        self.gui.drawn = None;
    }
    pub fn selected(&mut self, slot: Option<u8>) {
        if self.is_document() || slot != Some(self.scene) {
            self.gui.panel.share.stop();
        }
        if let Some(slot) = slot {
            self.scene = slot;
        }
        self.gui.panel.dismiss();
        self.gui.panel.level = None;
        self.gui.panel.tools.doc = Default::default();
        self.gui.panel.tools.spawn = None;
        self.gui.panel.tools.gizmo.cancel();
        self.gui.drawn = None;
    }

    pub fn toggle(&mut self, window: &Window) {
        self.visible = !self.visible;
        if !self.visible {
            self.gui.panel.share.stop();
            if let Some(level) = self.gui.panel.level.as_mut() {
                level.area.cancel();
            }
        }
        self.gui.panel.tools.gizmo.cancel();
        self.gui.panel.tools.cancel = self.gui.panel.tools.doc.pending();
        self.gui.panel.dismiss();
        self.gui.panel.rates = Default::default();
        self.gui.drawn = None;
        self.gui.badge_drawn = None;
        self.pressed_in_panel = false;
        self.events.take_egui_input(window);
        self.gui.ctx.memory_mut(|mem| mem.stop_text_input());
        if self.visible {
            let input = self.events.egui_input_mut();
            if self.gui.ctx.input(|i| i.pointer.primary_down()) {
                // End any drag interrupted by U outside the controls.
                input.events.push(egui::Event::PointerButton {
                    pos: egui::Pos2::ZERO,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: input.modifiers,
                });
            }
            input
                .events
                .push(self.pointer.map_or(egui::Event::PointerGone, |p| {
                    let pos = p.to_logical::<f32>(window.scale_factor());
                    egui::Event::PointerMoved(egui::pos2(pos.x, pos.y))
                }));
        }
        window.set_cursor(winit::window::CursorIcon::Default);
    }

    pub fn projects(&self) -> bool {
        self.gui.hub.active
    }
    pub fn open_scene_file(
        &mut self,
        engine: &mut Engine,
        root: &std::path::Path,
        key: &str,
    ) -> std::result::Result<(), String> {
        self.gui.hub.open_scene = Some((root.to_owned(), key.to_owned()));
        self.open_document(engine)
    }
    pub fn open_projects(&mut self, returning: bool) {
        self.gui.panel.share.stop();
        self.gui.panel.space.join = None;
        self.gui.hub.show_projects(returning);
        self.gui.panel.dismiss();
        self.gui.panel.tools.gizmo.cancel();
        self.pressed_in_panel = false;
        self.gui.ctx.memory_mut(|m| m.stop_text_input());
        self.gui.drawn = None;
    }
    pub fn open_source(&mut self, action: Action) {
        self.open_projects(true);
        let l = self.gui.panel.layout.lang;
        if let Some(level) = &self.gui.panel.level {
            self.gui.hub.follow_document(&level.source.root, l);
            if action == Action::Inputs {
                self.gui.hub.open_mapping(l, true);
            } else {
                self.gui.hub.open_source(l, true);
            }
        } else if let Action::Code(slot) = action {
            self.gui.hub.open_example(slot, l);
        }
    }
    pub fn project_error(&mut self, message: String) {
        self.open_projects(true);
        self.gui.hub.fail(message);
    }
    pub fn leave_projects(&mut self) {
        for edit in self.gui.hub.binding_edits.drain(..) {
            if let Some(level) = self.gui.panel.level.as_mut() {
                level
                    .source
                    .accept_binding(&edit.path, &edit.before, edit.after);
            }
        }
        self.gui.hub.active = false;
        self.gui.hub.closing = false;
        self.gui.ctx.memory_mut(|m| m.stop_text_input());
        self.gui.drawn = None;
        self.gui.panel.rates = Default::default();
    }
    pub fn cancel_before_exit(&mut self) -> bool {
        if self.projects() && self.gui.hub.confirm_source_quit() {
            return true;
        }
        if self.projects() && self.gui.hub.busy() {
            self.gui.hub.cancel();
            self.gui.hub.closing = true;
            return true;
        }
        false
    }
    pub fn schedule(
        &mut self,
        window: &Window,
        events: &winit::event_loop::ActiveEventLoop,
        visible: bool,
        last_frame: Instant,
    ) {
        use winit::event_loop::ControlFlow;
        if !self.projects() {
            // AppKit can coalesce an outstanding redraw while switching
            // windows. Don't rely on the next mouse event to restart play.
            // A wake only requests a draw. Simulation and FPS stay on
            // real submissions. Standby has its own event-driven schedule.
            if visible && !self.resting() {
                let now = Instant::now();
                let retry = Duration::from_millis(32);
                let deadline = last_frame + retry;
                if now >= deadline {
                    window.request_redraw();
                    events.set_control_flow(ControlFlow::WaitUntil(now + retry));
                } else {
                    events.set_control_flow(ControlFlow::WaitUntil(deadline));
                }
            } else {
                events.set_control_flow(ControlFlow::Wait);
            }
            return;
        }
        if !visible {
            self.gui.hub.poll(self.gui.panel.layout.lang);
            events.set_control_flow(if self.gui.hub.busy() {
                ControlFlow::wait_duration(Duration::from_millis(120))
            } else {
                ControlFlow::Wait
            });
        } else if let Some(next) = self.gui.hub.next_paint {
            if next <= Instant::now() {
                self.gui.hub.next_paint = None;
                window.request_redraw();
                events.set_control_flow(ControlFlow::Wait);
            } else {
                events.set_control_flow(ControlFlow::WaitUntil(next));
            }
        } else {
            events.set_control_flow(ControlFlow::Wait);
        }
    }

    pub fn event(&mut self, window: &Window, event: &WindowEvent, pressed_in_game: bool) -> bool {
        if self.projects() {
            if self
                .gui
                .hub
                .capture_binding(event, self.gui.panel.layout.lang)
            {
                window.request_redraw();
                return true;
            }
            let response = self.events.on_window_event(window, event);
            if let WindowEvent::DroppedFile(path) = event {
                self.gui.hub.select_dir(path, self.gui.panel.layout.lang);
                window.request_redraw();
            }
            if response.repaint && !matches!(event, WindowEvent::RedrawRequested) {
                window.request_redraw();
            }
            return !matches!(
                event,
                WindowEvent::CloseRequested
                    | WindowEvent::Resized(_)
                    | WindowEvent::Occluded(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::RedrawRequested
            );
        }
        if self.resting()
            && matches!(
                event,
                WindowEvent::CursorMoved { .. }
                    | WindowEvent::CursorEntered { .. }
                    | WindowEvent::CursorLeft { .. }
                    | WindowEvent::MouseInput { .. }
                    | WindowEvent::MouseWheel { .. }
                    | WindowEvent::KeyboardInput { .. }
                    | WindowEvent::Focused(_)
                    | WindowEvent::Ime(_)
                    | WindowEvent::ModifiersChanged(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::PinchGesture { .. }
                    | WindowEvent::PanGesture { .. }
            )
        {
            window.request_redraw();
        }
        match event {
            WindowEvent::CursorMoved { position, .. } => self.pointer = Some(*position),
            WindowEvent::CursorLeft { .. } => self.pointer = None,
            WindowEvent::ModifiersChanged(m) => {
                self.mods = m.state();
                self.command = self.mods.super_key()
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(level) = self.gui.panel.level.as_mut()
                    && level.area.dragging()
                {
                    level.area.cancel();
                }
            }
            WindowEvent::Focused(false) => {
                if let Some(level) = self.gui.panel.level.as_mut() {
                    level.area.cancel();
                }
                self.command = false;
                self.mods = Default::default();
                self.pick_mods = Default::default();
                self.gui.panel.tools.cancel = self.gui.panel.tools.doc.pending()
                    || self
                        .gui
                        .panel
                        .level
                        .as_deref()
                        .is_some_and(level::Level::pending);
                self.gui.panel.tools.gizmo.cancel();
                self.gui.panel.dismiss();
                self.pressed_in_panel = false;
                self.pointer = None;
            }
            _ => {}
        }
        if !self.visible {
            // winit reports button events without coordinates. Keep its last
            // cursor location current, without accumulating hidden UI events.
            if matches!(
                event,
                WindowEvent::CursorMoved { .. }
                    | WindowEvent::CursorLeft { .. }
                    | WindowEvent::Focused(_)
                    | WindowEvent::ModifiersChanged(_)
                    | WindowEvent::ScaleFactorChanged { .. }
            ) {
                let _ = self.events.on_window_event(window, event);
                self.events.egui_input_mut().events.clear();
            }
            return false;
        }
        let _ = self.events.on_window_event(window, event);
        let [x, y, w, h] = self.viewport(window);
        let over = self.gui.panel.modal()
            || egui::Popup::is_any_open(&self.gui.ctx)
            || self.pointer.is_some_and(|p| {
                let pos = p.to_logical::<f32>(window.scale_factor());
                if self.gui.panel.space.hit(egui::pos2(pos.x, pos.y))
                    || (self.gui.panel.tools.gizmo.hit(egui::pos2(pos.x, pos.y))
                        && !(self.gui.panel.level.is_some()
                            && (self.mods.super_key()
                                || self.mods.control_key()
                                || self.mods.shift_key())))
                {
                    return true;
                }
                let size = window.inner_size();
                let scale = window.scale_factor();
                // The splitter has a three-point hit target inside the view.
                let grip = 3. * scale;
                let bottom = (y + h) as f64;
                p.x < x as f64 + if x > 0 { grip } else { 0. }
                    || p.x >= (x + w) as f64 - if x + w < size.width { grip } else { 0. }
                    || p.y < y as f64
                    || p.y
                        >= bottom
                            - if bottom + dock::STATUS as f64 * scale + 1. < size.height as f64 {
                                grip
                            } else {
                                0.
                            }
            });
        match event {
            // Lock a drag to the side on which it began, even if the pointer
            // crosses the seam before the next redraw.
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                if state.is_pressed() {
                    self.pick_mods = self.mods;
                    self.pressed_in_panel = over
                        || (self.editing()
                            && self.gui.panel.level.as_ref().is_some_and(|l| l.area.armed));
                    self.pressed_in_panel
                } else {
                    std::mem::take(&mut self.pressed_in_panel)
                }
            }
            // Never start an assigned right/middle action on an editor widget.
            // Releases still reach the player if the press began in the view.
            WindowEvent::MouseInput { state, .. } => {
                state.is_pressed() && (over || self.pressed_in_panel)
            }
            WindowEvent::MouseWheel { .. } => over || self.pressed_in_panel,
            WindowEvent::CursorMoved { .. } => self.pressed_in_panel || (over && !pressed_in_game),
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                let key = event.physical_key;
                if self.gui.panel.tools.confirm.is_some() {
                    if key == PhysicalKey::Code(KeyCode::Escape) {
                        self.gui.cancel_navigation();
                        self.gui.panel.tools.confirm = None;
                    }
                    self.gui.drawn = None;
                    return true;
                }
                if key == PhysicalKey::Code(KeyCode::Escape)
                    && egui::Popup::is_any_open(&self.gui.ctx)
                {
                    self.gui.drawn = None;
                    return true;
                }
                if key == PhysicalKey::Code(KeyCode::Escape)
                    && self.editing()
                    && !self.gui.panel.modal()
                    && !self.gui.panel.drag.active()
                    && !self.gui.panel.dragging_content()
                    && !self.gui.panel.tools.gizmo.active()
                    && self.gui.panel.space.join.is_none()
                    && !self.gui.ctx.wants_keyboard_input()
                    && let Some(level) = self.gui.panel.level.as_deref_mut()
                    && !level.pending()
                    && (level.area.armed || level.isolated())
                {
                    if !event.repeat {
                        if level.area.armed {
                            level.area.cancel();
                        } else {
                            level.area.toggle_isolation = true;
                        }
                    }
                    self.gui.drawn = None;
                    return true;
                }
                // Reserve the first drag even if the key and press arrive before
                // the same redraw. egui still receives both events for text input.
                if matches!(key, PhysicalKey::Code(KeyCode::KeyB | KeyCode::KeyI))
                    && self.mods.is_empty()
                    && self.editing()
                    && !event.repeat
                    && !pressed_in_game
                    && !self.pressed_in_panel
                    && !self.gui.panel.modal()
                    && !self.gui.panel.drag.active()
                    && !self.gui.panel.dragging_content()
                    && !self.gui.panel.tools.gizmo.active()
                    && !self.gui.ctx.wants_keyboard_input()
                    && !self.gui.ctx.is_using_pointer()
                    && !egui::Popup::is_any_open(&self.gui.ctx)
                    && let Some(level) = self.gui.panel.level.as_mut()
                    && !level.pending()
                    && !level.area.dragging()
                {
                    if key == PhysicalKey::Code(KeyCode::KeyB) {
                        let arm = !level.area.armed;
                        level.area.cancel();
                        level.area.armed = arm;
                    } else {
                        level.area.toggle_isolation = true;
                    }
                    self.gui.drawn = None;
                    window.request_redraw();
                    return true;
                }
                if self.workspace_key(key) {
                    self.gui.drawn = None;
                    return true;
                }
                if self.command
                    && key == PhysicalKey::Code(KeyCode::KeyF)
                    && !self.gui.panel.modal()
                {
                    self.gui.panel.search();
                    self.gui.drawn = None;
                    return true;
                }
                if key == PhysicalKey::Code(KeyCode::Escape)
                    && self.gui.panel.space.join.take().is_some()
                {
                    self.gui.drawn = None;
                    return true;
                }
                if key == PhysicalKey::Code(KeyCode::Escape)
                    && (self.gui.panel.modal()
                        || self.gui.panel.drag.active()
                        || self.gui.panel.dragging_content()
                        || self.gui.panel.tools.gizmo.active()
                        || self.gui.panel.tools.doc.pending()
                        || self
                            .gui
                            .panel
                            .level
                            .as_deref()
                            .is_some_and(level::Level::pending)
                        || self.gui.ctx.wants_keyboard_input())
                {
                    self.gui.panel.dismiss();
                    self.gui.panel.tools.gizmo.cancel();
                    self.gui.panel.tools.cancel = true;
                    self.gui.ctx.memory_mut(|m| m.stop_text_input());
                    self.gui.drawn = None;
                    return true;
                }
                self.pressed_in_panel
                    || self.gui.panel.modal()
                    || self.gui.ctx.wants_keyboard_input()
            }
            _ => false,
        }
    }

    pub fn draw(
        &mut self,
        window: &Window,
        engine: &mut Engine,
        view: &wgpu::TextureView,
    ) -> Result<Option<Action>> {
        if !self.projects() && !self.visible {
            if engine.frame_generation() {
                self.gui
                    .paint_fg_badge(engine, view, window.scale_factor() as f32)?;
            }
            return Ok(self.after_paint(engine));
        }
        #[cfg(luma_editor_check)]
        if self.resting() {
            self.still.overlays += 1;
        }
        let input = self.events.take_egui_input(window);
        let waiting_for_switch = self.gui.panel.tools.confirm == Some(Action::OpenDocument);
        let (action, platform) = self.gui.paint(engine, view, self.scene, input, None)?;
        self.still.repaint = self.gui.repaint;
        if waiting_for_switch
            && self.gui.panel.tools.confirm.is_none()
            && self.gui.panel.tools.resolution.is_none()
        {
            self.gui.cancel_navigation();
        }
        if let Some(platform) = platform {
            self.events.handle_platform_output(window, platform);
        }
        if !self.protect_preferences
            && self.saved_preferences != self.gui.panel.space.prefs
            && !self.gui.ctx.input(|i| i.pointer.any_down())
        {
            self.saved_preferences = self.gui.panel.space.prefs.clone();
            if let Err(err) = self.saved_preferences.save() {
                self.error(format!("preferences-v1.json · {err}"));
            }
            self.gui.drawn = None;
        }
        if self.saved != self.gui.panel.layout {
            self.saved = self.gui.panel.layout.clone();
            if let Err(error) = self.saved.save() {
                self.error(format!("layout-v1.json · {error}"));
            }
            self.gui.drawn = None;
        }
        if self.projects() {
            return Ok(action);
        }
        Ok(self.after_paint(engine).or(action))
    }
}

fn flags(engine: &Engine) -> [bool; OptionKey::ALL.len()] {
    [
        engine.wind(),
        engine.volumetric_fog(),
        engine.dynamic_sky(),
        engine.depth_of_field(),
        engine.transmission(),
        engine.local_reflections(),
        engine.probe_gi(),
        engine.frame_generation(),
        engine.vegetation_lod(),
        engine.occlusion(),
        engine.tree_impostors(),
    ]
}

struct Gui {
    hub: projects::Hub,
    paused: bool,
    repaint: Option<Instant>,
    ctx: egui::Context,
    panel: Panel,
    renderer: RenderPass,
    // Idle frames keep the existing GPU buffers. Events, animation, changed
    // controls or a fresh FPS bucket invalidate them.
    drawn: Option<(State, u64, bool)>,
    badge_drawn: Option<(u32, u32, u32)>,

    jobs: Vec<egui::ClippedPrimitive>,
}

impl Gui {
    fn cancel_navigation(&mut self) {
        self.hub.open_scene = None;
        if let Some(level) = self.panel.level.as_mut() {
            level.switch = None;
            level.reviewing = false;
        }
    }
    fn new(engine: &Engine) -> Result<Self> {
        let ctx = egui::Context::default();
        Ok(Self {
            panel: Panel::new(&ctx)?,
            hub: projects::Hub::new(),
            paused: false,
            repaint: None,
            ctx,
            drawn: None,
            badge_drawn: None,

            jobs: Vec::new(),
            renderer: RenderPass::new(&engine.device, engine.format, 1),
        })
    }

    /// Focus-view (`U`) overlay: draw only the compact translucent Luma FG badge.
    fn paint_fg_badge(
        &mut self,
        engine: &Engine,
        view: &wgpu::TextureView,
        scale: f32,
    ) -> Result<()> {
        let device = &engine.device;
        let queue = &engine.queue;
        let size = view.texture().size();
        let screen = ScreenDescriptor {
            physical_width: size.width,
            physical_height: size.height,
            scale_factor: scale,
        };
        let key = (size.width, size.height, scale.to_bits());
        let mut free = egui::TexturesDelta::default();
        if self.badge_drawn != Some(key) || self.drawn.is_some() {
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&input.viewport_id)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            input.screen_rect = Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(size.width as f32, size.height as f32) / scale,
            ));
            let output = self.ctx.run(input, |ctx| {
                self.panel.show_fg_badge_only(ctx);
            });
            self.jobs = self.ctx.tessellate(output.shapes, output.pixels_per_point);
            self.renderer
                .add_textures(device, queue, &output.textures_delta)?;
            self.renderer
                .update_buffers(device, queue, &self.jobs, &screen);
            self.drawn = None;
            self.badge_drawn = output.textures_delta.free.is_empty().then_some(key);
            free = output.textures_delta;
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Luma FG badge"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.renderer
                .execute_with_renderpass(&mut pass, &self.jobs, &screen)?;
        }
        queue.submit([encoder.finish()]);
        self.renderer.remove_textures(free)?;
        Ok(())
    }

    fn paint(
        &mut self,
        engine: &Engine,
        view: &wgpu::TextureView,
        slot: u8,
        input: egui::RawInput,
        timing: Option<&timing::Timing>,
    ) -> Result<(Option<Action>, Option<egui::PlatformOutput>)> {
        let device = &engine.device;
        let queue = &engine.queue;
        let size = view.texture().size();
        let scale = input.viewport().native_pixels_per_point.unwrap_or(1.);
        let state = State {
            scene: if engine.showing_model() {
                content::SCENES.len() - 1
            } else {
                slot.into()
            },
            paused: self.paused,
            revision: engine.editor_scene_key(),
            flags: flags(engine),
            frame_gen_supported: engine.frame_generation_supported(),
            size: {
                let [_, _, w, h] =
                    self.panel
                        .layout
                        .physical(size.width, size.height, scale.into());
                [w, h]
            },
        };
        let mut action = None;
        let mut platform = None;
        let mut free = egui::TexturesDelta::default();
        let screen = ScreenDescriptor {
            physical_width: size.width,
            physical_height: size.height,
            scale_factor: scale,
        };
        let key = (state, self.panel.rates.revision, self.panel.modal());

        if self.hub.active
            || self.panel.level.as_ref().is_some_and(|s| s.live_vehicle())
            || self.drawn != Some(key)
            || !input.events.is_empty()
            || self.ctx.has_requested_repaint()
        {
            let output = if self.hub.active {
                let out = self.ctx.run(input, |ctx| {
                    action = self.hub.update(
                        ctx,
                        &mut self.panel.layout.lang,
                        state.frame_gen_supported,
                    );
                });
                self.hub.next_paint = out
                    .viewport_output
                    .get(&egui::ViewportId::ROOT)
                    .and_then(|v| Instant::now().checked_add(v.repaint_delay));
                out
            } else {
                self.panel.inspector.sync(engine);
                self.panel.sync_preferences(engine);
                if let Some(level) = &mut self.panel.level {
                    level.refresh(engine, &mut self.panel.tools, &mut self.panel.inspector);
                } else {
                    self.panel.tools.refresh(
                        engine,
                        self.panel.inspector.selected_key(),
                        self.panel.inspector.selected_light(),
                    );
                }
                self.ctx.run(input, |ctx| {
                    action = self.panel.show(ctx, state, self.hub.engine_dir())
                })
            };

            self.repaint = output
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .and_then(|v| Instant::now().checked_add(v.repaint_delay));
            self.jobs = self.ctx.tessellate(output.shapes, output.pixels_per_point);
            self.renderer
                .add_textures(device, queue, &output.textures_delta)?;
            self.renderer
                .update_buffers(device, queue, &self.jobs, &screen);
            self.drawn = (!self.hub.active && output.textures_delta.free.is_empty()).then_some(key);
            self.badge_drawn = None;
            free = output.textures_delta;
            platform = Some(output.platform_output);
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Luma scene panel"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if self.hub.active {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                timestamp_writes: timing.and_then(timing::Timing::writes),
                ..Default::default()
            });
            self.renderer
                .execute_with_renderpass(&mut pass, &self.jobs, &screen)?;
        }
        queue.submit([encoder.finish()]);
        self.renderer.remove_textures(free)?;
        Ok((action, platform))
    }
}

// Explicit --panel diagnostic. Ordinary captures and measurements never render UI.
pub const EXTRA_WIDTH: u32 = dock::SIDE as u32 * 2;
pub const EXTRA_HEIGHT: u32 = (dock::TOP + dock::STATUS + dock::TRAY) as u32 * 2;
pub const VIEW_Y: u32 = dock::TOP as u32 * 2;
pub struct Preview {
    gui: Gui,
    slot: u8,
    last: Instant,
    timing: Option<timing::Timing>,
}
impl Preview {
    pub fn document(
        &mut self,
        engine: &mut Engine,
        root: &std::path::Path,
        key: &str,
    ) -> Result<()> {
        let mut doc = level::Level::open(root, key)?;
        doc.current.selected = doc
            .current
            .doc
            .nodes
            .iter()
            .find(|n| n.mesh.is_some() || n.vehicle.is_some())
            .map(|n| n.id.clone());
        doc.apply(engine, doc.current.clone(), true, false)?;
        egui::Popup::close_all(&self.gui.ctx);
        self.gui.panel.tools.editing = true;
        self.gui.panel.level = Some(Box::new(doc));
        Ok(())
    }
    pub fn new(engine: &Engine, slot: u8, profile: bool, projects: bool) -> Result<Self> {
        Ok(Self {
            gui: {
                let mut gui = Gui::new(engine)?;
                if projects {
                    gui.hub.show_projects(false);
                }
                if std::env::var("LUMA_EDITOR_LANG").as_deref() == Ok("en") {
                    gui.panel.layout.lang = theme::Lang::En;
                }
                gui
            },
            slot,
            last: Instant::now(),
            timing: profile.then(|| timing::Timing::new(&engine.device)),
        })
    }
    pub fn paint(
        &mut self,
        engine: &Engine,
        view: &wgpu::TextureView,
        measure: bool,
    ) -> Result<Duration> {
        // Isolate panel timestamps from earlier vertex work on tile GPUs.
        // Only the explicit --panel --profile diagnostic inserts this fence.
        if measure && self.timing.is_some() {
            engine.device.poll(wgpu::PollType::Wait)?;
        }
        let start = Instant::now();
        self.gui.panel.rates.tick(
            (start - self.last).as_secs_f32(),
            crate::native::Presentation::Direct,
        );
        self.last = start;
        let size = view.texture().size();
        let mut input = egui::RawInput::default();
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(2.);
        input.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(size.width as f32, size.height as f32) * 0.5,
        ));
        self.gui.paint(
            engine,
            view,
            self.slot,
            input,
            if measure { self.timing.as_ref() } else { None },
        )?;
        Ok(start.elapsed())
    }
    pub fn sample(&mut self, engine: &Engine, cpu: Duration) -> Result<()> {
        if let Some(timer) = &mut self.timing {
            timer.sample(&engine.device, &engine.queue, cpu)?;
        }
        Ok(())
    }
    pub fn report(&self) {
        if let Some(timer) = &self.timing {
            println!("{}", timer.report());
        }
    }
}
