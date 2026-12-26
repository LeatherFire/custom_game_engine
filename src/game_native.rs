//! Bağımsız oyunlar için macOS penceresi. Girdi ve çizim motorla ortaktır.
use crate::{
    Engine,
    input::Input,
    play::{Game, Player},
    script::Script,
};
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::{MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

/// Ana iş parçacığında bir kez çağrılır. Pencere kapanınca geri döner.
pub fn run(title: &str, game: impl Game + 'static) -> Result<(), String> {
    launch(title, game, None)
}

/// Etkileşimli Metal oyuncusunu sınırlı bir deneme için açar.
/// Yalnız sunuma gönderilen kareler sayılır. Zaman adımı canlı kalır.
pub fn run_frames(title: &str, game: impl Game + 'static, frames: u32) -> Result<(), String> {
    if frames == 0 {
        return Err("Kare sayısı en az bir olmalı".into());
    }
    launch(title, game, Some(frames))
}

fn resources() -> Result<bool, String> {
    // Finder oyunun çalışma dizinini ayarlamaz. Cargo ile başlatılan
    // oyunlarda ise projenin kendi çalışma dizinini koru.
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Some(dir) = executable.parent()
        && dir.ends_with("Contents/MacOS")
        && let Some(contents) = dir.parent()
    {
        std::env::set_current_dir(contents.join("Resources"))
            .map_err(|e| format!("Oyun kaynak dizini açılamadı. {e}"))?;
        return Ok(true);
    }
    Ok(false)
}

fn launch(title: &str, game: impl Game + 'static, remaining: Option<u32>) -> Result<(), String> {
    resources()?;
    let mut player = Player::new(game);
    window(title, remaining, &mut |engine, view, camera, extra, dt| {
        player.render(engine, view, camera, extra, dt)
    })
}

/// Tek TS girişini aynı pencere, ses ve girdi yolunda çalıştır.
#[doc(hidden)]
pub fn run_typescript(smoke: bool) -> Result<(), String> {
    let packaged = resources()?;
    let title = std::fs::read_to_string("title.txt").map_err(|e| e.to_string())?;
    let slot = (!smoke).then(crate::checkpoint::Slot::project).flatten();
    let mut player = ProjectPlayer::new(packaged, smoke, slot)?;
    window(
        &title,
        smoke.then_some(24),
        &mut |engine, view, camera, extra, dt| player.render(engine, view, camera, extra, dt),
    )
}

/// JavaScriptCore, etkileşim, çizim ve kayıt için tek bağımsız oyuncu.
pub struct ProjectPlayer {
    script: Script,
    slot: Option<crate::checkpoint::Slot>,
    live_edit: bool,
    time: f32,
    last_error: Option<String>,
}

impl ProjectPlayer {
    fn new(
        packaged: bool,
        smoke: bool,
        slot: Option<crate::checkpoint::Slot>,
    ) -> Result<Self, String> {
        Ok(Self {
            script: Script::project(packaged, slot.as_ref())?,
            slot,
            live_edit: !packaged && !smoke,
            time: 0.,
            last_error: None,
        })
    }

    #[cfg(feature = "diagnostics")]
    pub fn isolated(root: &std::path::Path) -> Result<Self, String> {
        let id = std::fs::read_to_string("game-id.txt").map_err(|e| e.to_string())?;
        let slot = crate::checkpoint::Slot::new(root, &id).ok_or("Invalid game id")?;
        Self::new(true, false, Some(slot))
    }

    pub fn render(
        &mut self,
        engine: &mut Engine,
        view: &wgpu::TextureView,
        camera: [f32; 4],
        extra: [f32; 4],
        dt: f32,
    ) -> Result<(), String> {
        let hit = if extra[3] as u8 & 1 != 0 && self.last_error.is_none() {
            engine.pick(extra[1], extra[2])
        } else {
            None
        };
        let events = engine.ui_events();
        let pose = engine.character_frame();
        let result = self.script.frame_with_feedback(
            dt,
            self.time,
            camera,
            extra,
            [hit.as_deref(), events.as_deref(), pose.as_deref()],
        );
        let packet = match result {
            Ok(packet) => {
                self.last_error = None;
                packet
            }
            // Geliştirmede son sahneyi çizerek düzeltme için VM'yi canlı tut.
            Err(error) if self.live_edit => {
                if self.last_error.as_ref() != Some(&error) {
                    eprintln!("Oyun hatası · {error}");
                    self.last_error = Some(error);
                }
                Vec::new()
            }
            Err(error) => return Err(error),
        };
        engine.render(view, &packet, camera, dt)?;
        if let Some(record) = engine.game.checkpoint.take() {
            let ok = self
                .slot
                .as_ref()
                .is_some_and(|s| s.commit(&record).is_ok());
            self.script.acknowledge(record, ok);
        }
        if !engine.ui_paused() {
            self.time += dt;
        }
        Ok(())
    }
}

type Draw<'a> =
    dyn FnMut(&mut Engine, &wgpu::TextureView, [f32; 4], [f32; 4], f32) -> Result<(), String> + 'a;

fn window<'a>(
    title: &'a str,
    remaining: Option<u32>,
    player: &'a mut Draw<'a>,
) -> Result<(), String> {
    let mut app = App {
        title,
        player,
        live: None,
        remaining,
        error: None,
    };
    EventLoop::new()
        .and_then(|events| events.run_app(&mut app))
        .map_err(|e| e.to_string())?;
    if let Some(error) = app.error {
        return Err(error);
    }
    if let Some(left) = app.remaining
        && left > 0
    {
        return Err(format!("Deneme erken kapandı. Kalan kare sayısı {left}"));
    }
    if let Some(frames) = remaining {
        eprintln!("Luma | Smoke | {frames}");
    }
    Ok(())
}

struct App<'a> {
    title: &'a str,
    player: &'a mut Draw<'a>,
    live: Option<Live>,
    remaining: Option<u32>,
    error: Option<String>,
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.live.is_none() {
            match Live::new(events, self.title, self.remaining.is_some()) {
                Ok(live) => self.live = Some(live),
                Err(error) => {
                    self.error = Some(error);
                    events.exit();
                }
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if events.exiting() {
            return;
        }
        let Some(live) = &mut self.live else { return };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => live.resize(size),
            WindowEvent::Occluded(hidden) => {
                live.hidden = hidden;
                live.visibility_changed();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                live.engine.ui_scale(scale_factor as f32);
                live.reset_controls("cancel");
            }
            WindowEvent::Focused(false) => live.blur(),
            WindowEvent::ModifiersChanged(mods) => live.input.modifiers = mods.state(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                let down = event.state.is_pressed();
                if down && (event.repeat || is_synthetic) {
                    return;
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    if down && live.ui_key(code) {
                        live.reset_controls("cancel");
                    } else if !live.input.key(code, down, true) && code == KeyCode::Escape {
                        events.exit();
                    }
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                live.button(state.is_pressed());
            }
            WindowEvent::CursorLeft { .. } => {
                live.cursor = None;
                live.ui_pointer("cancel", 0.);
                live.ui_capture = false;
                live.input.leave();
            }
            WindowEvent::CursorMoved { position, .. } => {
                live.cursor = Some(position);
                if live.ui_pointer("move", 0.) || live.ui_capture {
                    live.input.leave();
                } else {
                    live.input.motion(position, live.window.scale_factor());
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (scroll, zoom) = match delta {
                    MouseScrollDelta::LineDelta(_, y) => {
                        (-y * 16. * live.window.scale_factor() as f32, -y * 90.)
                    }
                    MouseScrollDelta::PixelDelta(p) => (-p.y as f32, -p.y as f32),
                };
                if !live.ui_pointer("scroll", scroll) && !live.ui_capture {
                    live.input.zoom += zoom;
                }
            }
            WindowEvent::RedrawRequested if live.can_draw() => {
                match live.draw(self.player) {
                    Err(error) => {
                        self.error = Some(error);
                        events.exit();
                        return;
                    }
                    Ok(true) => {
                        if let Some(left) = &mut self.remaining {
                            *left -= 1;
                            if *left == 0 {
                                events.exit();
                                return;
                            }
                        }
                    }
                    Ok(false) => {}
                }
                live.window.request_redraw();
            }
            _ => {}
        }
    }
}

struct Live {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    engine: Engine,
    input: Input,
    cursor: Option<PhysicalPosition<f64>>,
    ui_capture: bool,
    previous: Instant,
    hidden: bool,
    drawable: bool,
    smoke: bool,
}

impl Live {
    fn new(events: &ActiveEventLoop, title: &str, bounded: bool) -> Result<Self, String> {
        let attrs = Window::default_attributes()
            .with_title(title)
            .with_inner_size(PhysicalSize::new(1440, 900));
        let window = Arc::new(events.create_window(attrs).map_err(|e| e.to_string())?);
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::METAL,
            ..Default::default()
        });
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let mut engine = pollster::block_on(Engine::new(
            &instance,
            Some(&surface),
            size.width.max(1),
            size.height.max(1),
        ))?;
        engine.ui_scale(window.scale_factor() as f32);
        engine.enable_audio();
        window.request_redraw();
        Ok(Self {
            window,
            surface,
            engine,
            input: Input::default(),
            cursor: None,
            ui_capture: false,
            previous: Instant::now(),
            hidden: false,
            smoke: bounded && std::env::args_os().nth(1).is_some_and(|a| a == "--smoke"),
            drawable: size.width > 0 && size.height > 0,
        })
    }

    fn ui_key(&mut self, key: KeyCode) -> bool {
        let mods = self.input.modifiers;
        if mods.super_key() || mods.control_key() || mods.alt_key() {
            return false;
        }
        if self.engine.ui_active() {
            let code = match key {
                KeyCode::Tab => "Tab",
                KeyCode::Enter | KeyCode::NumpadEnter => "Enter",
                KeyCode::Space => "Space",
                KeyCode::Escape => "Escape",
                KeyCode::ArrowUp => "ArrowUp",
                KeyCode::ArrowDown => "ArrowDown",
                KeyCode::ArrowLeft => "ArrowLeft",
                KeyCode::ArrowRight => "ArrowRight",
                KeyCode::Home => "Home",
                KeyCode::End => "End",
                _ => return self.engine.ui_modal(),
            };
            if self.engine.ui_key(code, mods.shift_key()) {
                return true;
            }
        }
        self.engine.ui_modal()
    }

    // winit fiziksel koordinat verir. Kamera yalnız sahnede başlayıp arayüz
    // tarafından alınmamış hareketleri görür. Bırakma düğmeye aitse seçime gitmez.
    fn ui_pointer(&mut self, event: &str, scroll: f32) -> bool {
        let (x, y) = self.cursor.map_or((-1., -1.), |p| (p.x as f32, p.y as f32));
        (self.engine.ui_active() && self.engine.ui_pointer(event, x, y, scroll))
            || self.engine.ui_modal()
    }

    fn button(&mut self, down: bool) {
        let used = self.ui_pointer(if down { "down" } else { "up" }, 0.);
        let captured = std::mem::replace(&mut self.ui_capture, down && used);
        if captured || used {
            self.input.reset();
            self.input.leave();
        } else {
            if let Some(p) = self.cursor {
                self.input.motion(p, self.window.scale_factor());
            }
            self.input.button(down);
        }
    }

    fn reset_controls(&mut self, event: &str) {
        self.ui_pointer(event, 0.);
        self.ui_capture = false;
        self.input.reset();
        self.input.leave();
    }

    fn blur(&mut self) {
        self.reset_controls("blur");
        self.cursor = None;
        self.input = Input::default();
    }

    // A different Space can obscure a smoke test before the first frame.
    // Only --smoke keeps submitting real surfaces. Normal play and frame
    // benchmarks still suspend when hidden. Zero-sized surfaces always wait.
    fn can_draw(&self) -> bool {
        self.drawable && (!self.hidden || self.smoke)
    }

    fn visibility_changed(&mut self) {
        let paused = self.hidden || !self.drawable;
        self.engine.pause_audio(paused);
        if paused {
            self.blur();
        } else {
            self.previous = Instant::now();
        }
        if self.can_draw() {
            self.window.request_redraw();
        }
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        self.reset_controls("cancel");
        let was_drawable = self.drawable;
        self.drawable = size.width > 0 && size.height > 0;
        self.engine
            .configure(&self.surface, size.width, size.height);
        if self.drawable != was_drawable {
            self.visibility_changed();
        } else if self.can_draw() {
            self.window.request_redraw();
        }
    }

    fn draw(&mut self, player: &mut Draw<'_>) -> Result<bool, String> {
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                self.resize(self.window.inner_size());
                return Ok(false);
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(false),
            Err(error) => return Err(error.to_string()),
        };
        let now = Instant::now();
        let paused = self.engine.ui_paused();
        let modal = self.engine.ui_modal();
        let dt = if paused {
            0.
        } else {
            (now - self.previous).as_secs_f32().min(0.1)
        };
        self.previous = now;
        let size = frame.texture.size();
        if modal {
            self.input.reset();
            self.input.leave();
        }
        let (camera, extra) = self
            .input
            .take(dt, PhysicalSize::new(size.width, size.height));
        let view = frame.texture.create_view(&Default::default());
        player(&mut self.engine, &view, camera, extra, dt)?;
        if modal != self.engine.ui_modal() || paused != self.engine.ui_paused() {
            self.reset_controls("cancel");
        }
        self.window.pre_present_notify();
        frame.present();
        Ok(true)
    }
}
