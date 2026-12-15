//! Optional native editor. The host owns input and scene state. Only the last
//! color attachment is shared with the panel, never the renderer's histories.
mod icons;
mod panel;
#[cfg(test)]
mod tests;
mod timing;

use egui_wgpu_backend::{RenderPass, ScreenDescriptor};
use luma_engine::Engine;
pub use panel::Action;
use panel::{Panel, State, WIDTH};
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

pub fn viewport_width(width: u32, scale: f64, visible: bool) -> u32 {
    if visible {
        width
            .saturating_sub((WIDTH as f64 * scale).round() as u32)
            .max(1)
    } else {
        width.max(1)
    }
}

pub struct Editor {
    pub visible: bool,
    scene: u8,
    gui: Gui,
    events: egui_winit::State,
    pointer: Option<winit::dpi::PhysicalPosition<f64>>,
    pressed_in_panel: bool,
}

impl Editor {
    pub fn new(window: &Window, engine: &Engine, scene: u8) -> Result<Self> {
        let gui = Gui::new(engine)?;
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
            scene,
            gui,
            events,
            pointer: None,
            pressed_in_panel: false,
        })
    }

    pub fn selected(&mut self, slot: Option<u8>) {
        if let Some(slot) = slot {
            self.scene = slot;
        }
        self.gui.panel.gallery = false;
    }

    pub fn toggle(&mut self, window: &Window) {
        self.visible = !self.visible;
        self.gui.panel.gallery = false;
        self.gui.panel.rates = Default::default();
        self.gui.drawn = None;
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

    pub fn event(&mut self, window: &Window, event: &WindowEvent, pressed_in_game: bool) -> bool {
        match event {
            WindowEvent::CursorMoved { position, .. } => self.pointer = Some(*position),
            WindowEvent::CursorLeft { .. } => self.pointer = None,
            WindowEvent::Focused(false) => {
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
        let width = viewport_width(window.inner_size().width, window.scale_factor(), true);
        let over = self.pointer.is_some_and(|p| p.x >= f64::from(width));
        match event {
            // Lock a drag to the side on which it began, even if the pointer
            // crosses the seam before the next redraw.
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                if state.is_pressed() {
                    self.pressed_in_panel = over;
                    over
                } else {
                    std::mem::take(&mut self.pressed_in_panel)
                }
            }
            WindowEvent::MouseWheel { .. } => over || self.pressed_in_panel,
            WindowEvent::CursorMoved { .. } => self.pressed_in_panel || (over && !pressed_in_game),
            WindowEvent::KeyboardInput { event, .. } => match event.physical_key {
                PhysicalKey::Code(KeyCode::Escape) if self.gui.panel.gallery => {
                    if event.state.is_pressed() {
                        self.gui.panel.gallery = false;
                    }
                    true
                }
                PhysicalKey::Code(
                    KeyCode::ArrowLeft
                    | KeyCode::ArrowRight
                    | KeyCode::KeyW
                    | KeyCode::KeyA
                    | KeyCode::KeyS
                    | KeyCode::KeyD,
                ) if event.state.is_pressed() => {
                    self.pressed_in_panel || self.gui.ctx.wants_keyboard_input()
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub fn draw(
        &mut self,
        window: &Window,
        engine: &Engine,
        view: &wgpu::TextureView,
        elapsed: Duration,
    ) -> Result<Option<Action>> {
        if !self.visible {
            return Ok(None);
        }
        self.gui.panel.rates.tick(elapsed.as_secs_f32());
        let input = self.events.take_egui_input(window);
        let (action, platform) = self.gui.paint(engine, view, self.scene, input, None)?;
        if let Some(platform) = platform {
            self.events.handle_platform_output(window, platform);
        }
        Ok(action)
    }
}

struct Gui {
    ctx: egui::Context,
    panel: Panel,
    renderer: RenderPass,
    // Idle frames keep the existing GPU buffers. Events, animation, changed
    // controls or a fresh FPS bucket invalidate them.
    drawn: Option<(State, u64, bool)>,

    jobs: Vec<egui::ClippedPrimitive>,
}

impl Gui {
    fn new(engine: &Engine) -> Result<Self> {
        let ctx = egui::Context::default();
        Ok(Self {
            panel: Panel::new(&ctx)?,
            ctx,
            drawn: None,

            jobs: Vec::new(),
            renderer: RenderPass::new(&engine.device, engine.format, 1),
        })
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
                panel::SCENES.len() - 1
            } else {
                slot.into()
            },
            movement: engine.wants_movement(),
            wind: engine.wind(),
            fog: engine.volumetric_fog(),
            clouds: engine.dynamic_sky(),
            size: [
                viewport_width(size.width, f64::from(scale), true),
                size.height,
            ],
        };
        let mut action = None;
        let mut platform = None;
        let mut free = egui::TexturesDelta::default();
        let screen = ScreenDescriptor {
            physical_width: size.width,
            physical_height: size.height,
            scale_factor: scale,
        };
        let key = (state, self.panel.rates.revision, self.panel.gallery);

        if self.drawn != Some(key) || !input.events.is_empty() || self.ctx.has_requested_repaint() {
            let output = self
                .ctx
                .run(input, |ctx| action = self.panel.show(ctx, state));

            self.jobs = self.ctx.tessellate(output.shapes, output.pixels_per_point);
            self.renderer
                .add_textures(device, queue, &output.textures_delta)?;
            self.renderer
                .update_buffers(device, queue, &self.jobs, &screen);
            self.drawn = output.textures_delta.free.is_empty().then_some(key);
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
                        load: wgpu::LoadOp::Load,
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
pub const EXTRA_WIDTH: u32 = WIDTH as u32 * 2;
pub struct Preview {
    gui: Gui,
    slot: u8,
    last: Instant,
    timing: Option<timing::Timing>,
}
impl Preview {
    pub fn new(engine: &Engine, slot: u8, profile: bool) -> Result<Self> {
        Ok(Self {
            gui: Gui::new(engine)?,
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
        self.gui.panel.rates.tick((start - self.last).as_secs_f32());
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
