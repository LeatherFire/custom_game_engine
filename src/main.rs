//! macOS Metal host and deterministic, offscreen image capture.
//! Browsers enter the library through wasm-bindgen instead.
#[cfg(all(feature = "editor", target_os = "macos"))]
mod editor;
#[cfg(all(luma_presented, target_os = "macos"))]
mod live;
#[cfg(all(
    target_os = "macos",
    any(luma_presented, all(luma_editor_check, feature = "live-check"))
))]
mod presentation_probe;
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The native host requires macOS. Use npm run web for WebGPU.");
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    native::run()
}

#[cfg(target_os = "macos")]
mod native {
    #[cfg(feature = "editor")]
    use crate::editor::{self, Action, Editor, OptionKey};
    use luma_engine::input::Input;
    use luma_engine::{Engine, script::Script};
    use std::{
        path::{Path, PathBuf},
        sync::{Arc, mpsc},
        time::Instant,
    };
    use winit::{
        application::ApplicationHandler,
        dpi::PhysicalSize,
        event::{MouseButton, MouseScrollDelta, WindowEvent},
        event_loop::{ActiveEventLoop, EventLoop},
        keyboard::{KeyCode, PhysicalKey},
        window::{Window, WindowId},
    };

    type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
    const USAGE: &str = "luma-engine [--scene main|car|architecture|nature|studio|studio-blue|chrome|sky|sunset|hall|atelier|atelier-detail|ridge|lake|river|sea|ocean|valley|physics|flight|input|walk|loft|loft-detail|listening|listening-detail|night|night-desk|night-window|night-plan|night-tour] [--ssgi] [--ssr] [--static-sky] [--sky-time seconds] [--no-wind] [--no-water] [--no-lod] [--no-static-lod] [--no-stream] [--no-static-build] [--no-impostors] [--no-occlusion] [--simple-fog] [--dof] [--no-glass] [--frame-gen] [--model] [--capture image.png] [--bench|--bench-frames|--bench-sun|--bench-load|--bench-load-detail] [--profile|--profile-detail]";
    const TITLE: &str = "Luma · Metal";

    // The interpolation submission also draws a 3D frame. The next
    // submission displays that held frame without drawing the scene again.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Presentation {
        Direct,
        Interpolated,
        Held,
    }

    #[derive(Default)]
    struct FrameCounts {
        total: u32,
        rendered: u32,
        generated: u32,
    }

    impl FrameCounts {
        fn add(&mut self, kind: Presentation) {
            self.total += 1;
            self.rendered += u32::from(kind != Presentation::Held);
            self.generated += u32::from(kind == Presentation::Interpolated);
        }
    }
    #[test]
    fn submission_does_not_always_mean_a_new_render() {
        use Presentation::*;
        let mut counts = FrameCounts::default();
        for kind in [Direct, Direct, Interpolated, Held, Interpolated] {
            counts.add(kind);
        }
        assert_eq!((counts.total, counts.rendered, counts.generated), (5, 4, 2));
    }

    pub(crate) const SCENES: [&str; 31] = [
        "main",
        "car",
        "architecture",
        "nature",
        "studio",
        "studio-blue",
        "chrome",
        "sky",
        "sunset",
        "hall",
        "atelier",
        "atelier-detail",
        "ridge",
        "lake",
        "river",
        "sea",
        "ocean",
        "valley",
        "physics",
        "flight",
        "input",
        "walk",
        "loft",
        "loft-detail",
        "listening",
        "listening-detail",
        "night",
        "night-desk",
        "night-window",
        "night-plan",
        "night-tour",
    ];
    // During a switch the old packet is still live. Reserve WASD before
    // the new game's first movement command can reach the viewer.
    fn starts_with_movement(slot: u8) -> bool {
        let name = SCENES[slot as usize];
        matches!(name, "input" | "walk") || name.starts_with("night")
    }
    #[derive(Default)]
    struct Options {
        #[cfg(luma_presented)]
        boot: f64,
        ssgi: bool,
        ssr: bool,
        static_sky: bool,
        sky_time: f32,
        no_wind: bool,
        no_water: bool,
        no_lod: bool,
        no_static_lod: bool,
        no_stream: bool,
        no_static_build: bool,
        no_impostors: bool,
        no_occlusion: bool,
        simple_fog: bool,
        dof: bool,
        no_glass: bool,
        frame_gen: bool,
        model: bool,
        scene: u8,
        capture: Option<PathBuf>,
        bench: bool,
        bench_frames: bool,
        bench_load: bool,
        load_detail: bool,
        moving_sun: bool,
        profile: bool,
        profile_detail: bool,
        #[cfg(feature = "editor")]
        panel: bool,
        #[cfg(feature = "editor")]
        projects: bool,
        #[cfg(feature = "editor")]
        document: Option<(PathBuf, String)>,
    }

    impl Options {
        fn apply(&self, engine: &mut Engine) {
            engine.set_probe_gi(!self.ssgi);
            engine.set_local_reflections(!self.ssr);
            engine.set_dynamic_sky(!self.static_sky);
            engine.set_wind(!self.no_wind);
            engine.set_water(!self.no_water);
            engine.set_vegetation_lod(!self.no_lod);
            engine.set_streaming(!self.no_stream);
            engine.set_static_lod(!self.no_lod && !self.no_static_lod);
            engine.set_static_build(!self.no_static_build);
            engine.set_tree_impostors(!self.no_impostors);
            engine.set_occlusion(!self.no_occlusion);
            engine.set_sky_time(self.sky_time);
            engine.set_volumetric_fog(!self.simple_fog);
            engine.set_depth_of_field(self.dof);
            engine.set_transmission(!self.no_glass);
            if self.frame_gen {
                engine.set_frame_generation(true);
            }
            if self.model {
                engine.set_model(true);
            }
        }

        fn start_profile(&self, engine: &mut Engine) {
            if engine.gpu_profiling_supported() {
                engine.set_gpu_profiling(true);
                engine.set_gpu_profile_detail(self.profile_detail);
            }
        }
    }

    pub fn run() -> Result<()> {
        #[cfg(luma_presented)]
        let boot = crate::live::now();
        let mut options = Options::default();
        #[cfg(feature = "editor")]
        {
            options.projects = std::env::args_os().len() == 1;
        }
        let mut args = std::env::args_os().skip(1);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--scene") => {
                    let name = args.next().ok_or(USAGE)?;
                    options.scene = SCENES.iter().position(|&s| name == s).ok_or(USAGE)? as u8;
                }
                Some("--ssr") => options.ssr = true,
                Some("--ssgi") => options.ssgi = true,
                Some("--static-sky") => options.static_sky = true,
                Some("--no-wind") => options.no_wind = true,
                Some("--no-water") => options.no_water = true,
                Some("--no-lod") => options.no_lod = true,
                Some("--no-stream") => options.no_stream = true,
                Some("--no-static-lod") => options.no_static_lod = true,
                Some("--no-static-build") => options.no_static_build = true,
                Some("--no-impostors") => options.no_impostors = true,
                Some("--no-occlusion") => options.no_occlusion = true,
                Some("--simple-fog") => options.simple_fog = true,
                Some("--dof") => options.dof = true,
                Some("--no-glass") => options.no_glass = true,
                Some("--frame-gen") => options.frame_gen = true,
                Some("--sky-time") => {
                    options.sky_time = args
                        .next()
                        .and_then(|value| value.to_str()?.parse::<f32>().ok())
                        .filter(|t| t.is_finite() && *t >= 0.)
                        .ok_or(
                            "Expected a finite, nonnegative number of seconds after --sky-time",
                        )?;
                }
                Some("--model") => options.model = true,
                Some("--profile") => options.profile = true,
                #[cfg(feature = "editor")]
                Some("--panel") => options.panel = true,
                #[cfg(feature = "editor")]
                Some("--projects") => options.projects = true,
                #[cfg(feature = "editor")]
                Some("--document") => {
                    let path = std::path::absolute(PathBuf::from(args.next().ok_or(USAGE)?))?;
                    let key = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .and_then(|s| s.strip_suffix(".luma.scene.json"))
                        .ok_or("Expected scenes/<name>.luma.scene.json")?;
                    let dir = path
                        .parent()
                        .filter(|p| p.ends_with("scenes"))
                        .ok_or("Expected scenes/")?;
                    options.document =
                        Some((dir.parent().ok_or(USAGE)?.canonicalize()?, key.to_string()));
                }
                Some("--profile-detail") => {
                    options.profile = true;
                    options.profile_detail = true;
                }
                Some("--bench-load") => options.bench_load = true,
                Some("--bench-load-detail") => {
                    options.bench_load = true;
                    options.load_detail = true;
                }
                Some("--bench") => options.bench = true,
                Some("--bench-frames") => {
                    options.bench = true;
                    options.bench_frames = true;
                }
                Some("--bench-sun") => {
                    options.moving_sun = true;
                    options.bench = true;
                }
                Some("--capture") => {
                    let path = PathBuf::from(args.next().ok_or(USAGE)?);
                    if path
                        .extension()
                        .is_none_or(|ext| !ext.eq_ignore_ascii_case("png"))
                    {
                        return Err("Expected a .png path after --capture".into());
                    }
                    options.capture = Some(std::path::absolute(path)?);
                }
                Some("--help" | "-h") => {
                    println!("{USAGE}");
                    #[cfg(feature = "editor")]
                    println!(
                        "Project Center opens by default. --scene opens the workspace directly. --document PROJECT/scenes/main.luma.scene.json opens a project scene. --projects --capture PATH captures the center. U toggles the workspace, K resets the camera. --panel adds the Retina workspace to --capture or --bench. Use --bench --panel --profile for separate panel timestamps."
                    );
                    println!(
                        "--bench-frames prints the measured orbit in nanoseconds, in frame order, after timing ends."
                    );
                    println!(
                        "--bench-load measures startup and fixed-camera frames. --bench-load-detail also drains uploads and waits for tree atlases separately."
                    );
                    println!(
                        "H toggles live GPU timing. Add --profile to --bench or --bench-sun for per-pass timings."
                    );
                    println!(
                        "--profile-detail splits the G-buffer to isolate draws and may add overhead."
                    );
                    return Ok(());
                }
                _ => return Err(format!("Unknown argument {arg:?}. Usage: {USAGE}").into()),
            }
        }
        // Finder starts applications outside the source tree. Only a packaged
        // executable should resolve relative asset paths from its own bundle.
        let exe = std::env::current_exe()?;
        if let Some(dir) = exe.parent()
            && dir.ends_with("Contents/MacOS")
            && let Some(contents) = dir.parent()
        {
            std::env::set_current_dir(contents.join("Resources"))?;
        }
        #[cfg(feature = "editor")]
        if options.document.is_some() {
            if options.bench || options.bench_load || options.model || options.projects {
                return Err(
                    "--document cannot be combined with benchmarks, --model or --projects".into(),
                );
            }
            if options.capture.is_some() {
                options.panel = true;
            }
        }
        #[cfg(feature = "editor")]
        if options.projects {
            if options.bench || options.bench_load {
                return Err("Use --scene for 3D benchmarks".into());
            }
            if options.capture.is_some() {
                options.panel = true;
            }
        }
        #[cfg(feature = "editor")]
        if options.panel && (options.bench_load || (!options.bench && options.capture.is_none())) {
            return Err("--panel requires --capture or --bench".into());
        }
        if options.frame_gen
            && (options.capture.is_some()
                || options.bench
                || options.bench_load
                || cfg!(luma_presented))
        {
            return Err("--frame-gen needs an interactive window. Use the H14 player for presentation timings.".into());
        }
        if options.moving_sun && options.model {
            return Err("--bench-sun needs a TypeScript scene, not the built-in model".into());
        }
        if options.bench_load && (options.capture.is_some() || options.bench || options.profile) {
            return Err("Run the load benchmark separately from captures, GPU profiling and orbit benchmarks".into());
        }
        if options.capture.is_some() || options.bench || options.bench_load {
            return headless(options);
        }
        #[cfg(luma_presented)]
        {
            options.boot = boot;
        }
        let mut app = App {
            options,
            state: None,
            error: None,
        };
        EventLoop::new()?.run_app(&mut app)?;
        app.error.map_or(Ok(()), Err)
    }

    fn instance() -> wgpu::Instance {
        wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::METAL,
            ..Default::default()
        })
    }

    struct App {
        options: Options,
        state: Option<Live>,
        error: Option<Box<dyn std::error::Error>>,
    }

    impl ApplicationHandler for App {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            if self.state.is_some() {
                return;
            }
            match Live::new(events, &self.options) {
                Ok(state) => self.state = Some(state),
                Err(error) => {
                    self.error = Some(error);
                    events.exit();
                }
            }
        }

        #[cfg(feature = "editor")]
        fn about_to_wait(&mut self, events: &ActiveEventLoop) {
            #[cfg(luma_editor_check)]
            if self.state.is_some()
                && let Some(command) = Editor::next_check_command()
            {
                self.check_command(events, &command);
            }
            if let Some(live) = self.state.as_mut() {
                let before = live.editor.viewport(&live.window);
                if let Some(action) = live.editor.native_action(&live.window, &live.engine) {
                    live.action(action);
                }
                let next = live.editor.viewport(&live.window);
                if before != next {
                    live.input.reset_pointer();
                    live.input.leave();
                    live.engine.set_editor_viewport(next);
                }
                live.editor.schedule(
                    &live.window,
                    events,
                    live.drawable && !live.hidden,
                    live.previous,
                );
                if live.editor.resting() && live.drawable && !live.hidden {
                    live.editor
                        .schedule_standby(&live.window, events, &live.script, &live.engine);
                }
                if live.editor.quit {
                    events.exit();
                }
            }
        }

        fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let Some(live) = self.state.as_mut() else {
                return;
            };
            #[cfg(feature = "editor")]
            if live
                .editor
                .event(&live.window, &event, live.input.pointer_down())
            {
                match event {
                    WindowEvent::CursorMoved { .. } => live.input.leave(),
                    WindowEvent::MouseInput {
                        button: MouseButton::Left,
                        state,
                        ..
                    } if state.is_pressed() => live.input.reset_pointer(),
                    _ => {}
                }
                return;
            }
            match event {
                WindowEvent::CloseRequested => {
                    #[cfg(feature = "editor")]
                    {
                        live.action(Action::Quit);
                    }
                    #[cfg(not(feature = "editor"))]
                    events.exit()
                }
                WindowEvent::Resized(size) => live.resize(size),
                WindowEvent::Occluded(hidden) => {
                    live.hidden = hidden;
                    live.engine.reset_frame_history();
                    if hidden {
                        live.input = Input::default();
                        live.engine.clear_actions();
                    }
                    #[cfg(feature = "editor")]
                    let muted = hidden
                        || live.editor.projects()
                        || live.editor.paused()
                        || live.editor.editing();
                    #[cfg(not(feature = "editor"))]
                    let muted = hidden;
                    live.engine.pause_audio(muted);
                    if !hidden {
                        live.window.request_redraw()
                    }
                }
                WindowEvent::Focused(false) => {
                    live.input = Input::default();
                    live.engine.clear_actions();
                }
                WindowEvent::ModifiersChanged(mods) => live.input.modifiers = mods.state(),
                WindowEvent::KeyboardInput {
                    event,
                    is_synthetic,
                    ..
                } => {
                    let down = event.state.is_pressed();
                    if let PhysicalKey::Code(code) = event.physical_key {
                        #[cfg(feature = "editor")]
                        if live.editor.is_document()
                            && !live.editor.editing()
                            && code != KeyCode::Escape
                        {
                            if down && (is_synthetic || event.repeat) {
                                return;
                            }
                            let mods = live.input.modifiers;
                            if !down || !(mods.super_key() || mods.control_key() || mods.alt_key())
                            {
                                live.engine.action_code(code, down);
                            }
                            live.input.key(code, down, true);
                            return;
                        }
                        if (down && (is_synthetic || event.repeat))
                            || live.input.key(
                                code,
                                down,
                                live.movement && !live.engine.showing_model(),
                            )
                        {
                            return;
                        }
                        match code {
                            #[cfg(feature = "editor")]
                            KeyCode::Escape if !live.editor.editing() => live.action(Action::Play),
                            #[cfg(feature = "editor")]
                            KeyCode::Backspace | KeyCode::Delete if live.editor.editing() => {
                                live.action(Action::Delete)
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::Escape => events.exit(),
                            #[cfg(feature = "editor")]
                            KeyCode::KeyU => live.action(Action::Hide),
                            #[cfg(feature = "editor")]
                            KeyCode::KeyK => live.action(Action::Reset),
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyW => {
                                live.engine.set_wind(!live.engine.wind());
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyL => {
                                let enabled = !live.engine.vegetation_lod();
                                live.engine.set_vegetation_lod(enabled);
                                live.engine.set_static_lod(enabled);
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyI => {
                                live.engine
                                    .set_tree_impostors(!live.engine.tree_impostors());
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyO => {
                                live.engine.set_occlusion(!live.engine.occlusion());
                                live.update_title(None);
                            }
                            KeyCode::KeyH => {
                                if live.engine.gpu_profiling() {
                                    print_gpu_profile(&live.engine, live.profile_detail);
                                    live.engine.set_gpu_profiling(false);
                                } else {
                                    self.options.start_profile(&mut live.engine);
                                }
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyF => {
                                live.engine
                                    .set_volumetric_fog(!live.engine.volumetric_fog());
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyB => {
                                live.engine
                                    .set_depth_of_field(!live.engine.depth_of_field());
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyV => {
                                live.engine.set_transmission(!live.engine.transmission());
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyC => {
                                live.engine.set_dynamic_sky(!live.engine.dynamic_sky());
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyR => {
                                live.engine
                                    .set_local_reflections(!live.engine.local_reflections());
                                live.update_title(None);
                            }
                            #[cfg(not(feature = "editor"))]
                            KeyCode::KeyG => {
                                live.engine.set_probe_gi(!live.engine.probe_gi());
                                live.update_title(None);
                            }
                            _ => {}
                        }
                    }
                }
                WindowEvent::MouseInput {
                    button: MouseButton::Left,
                    state,
                    ..
                } => {
                    live.engine.action_key("MouseLeft", state.is_pressed());
                    live.input.button(state.is_pressed());
                }
                WindowEvent::MouseInput { button, state, .. } => {
                    if let Some(code) = match button {
                        MouseButton::Right => Some("MouseRight"),
                        MouseButton::Middle => Some("MouseMiddle"),
                        _ => None,
                    } {
                        live.engine.action_key(code, state.is_pressed());
                    }
                }
                WindowEvent::CursorLeft { .. } => live.input.leave(),
                WindowEvent::CursorMoved { position, .. } => {
                    #[cfg(feature = "editor")]
                    let position = {
                        let [x, y, _, _] = live.editor.viewport(&live.window);
                        winit::dpi::PhysicalPosition::new(
                            position.x - x as f64,
                            position.y - y as f64,
                        )
                    };
                    live.input.motion(position, live.window.scale_factor());
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    live.input.zoom -= match delta {
                        MouseScrollDelta::LineDelta(_, y) => y * 90.,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32,
                    };
                }
                WindowEvent::RedrawRequested if live.drawable && !live.hidden => {
                    if let Err(error) = live.draw() {
                        self.error = Some(error);
                        events.exit();
                    } else {
                        #[cfg(luma_presented)]
                        if live.trace.done {
                            if let Err(e) = live.trace.finish(&mut live.engine) {
                                self.error = Some(e);
                            }
                            events.exit();
                            return;
                        }
                        #[cfg(feature = "editor")]
                        if live.editor.projects()
                            || live
                                .editor
                                .can_hold(&live.engine, live.editor.viewport(&live.window))
                        {
                            return;
                        }
                        live.window.request_redraw();
                    }
                }
                _ => {}
            }
        }
    }

    #[cfg(luma_editor_check)]
    mod drive_trace {
        include!("editor/drive_trace.rs");
    }

    struct Live {
        #[cfg(luma_editor_check)]
        ride_trace: Option<drive_trace::Trace>,
        #[cfg(luma_presented)]
        trace: crate::live::Run,
        #[cfg(luma_presented)]
        trace_scene: u8,
        #[cfg(feature = "editor")]
        editor: Editor,
        #[cfg(feature = "editor")]
        first_packet: Option<Vec<f32>>,
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        engine: Engine,
        script: Script,
        input: Input,
        // A new scene may receive key events before its first TS frame.
        movement: bool,
        // A click must never resolve against the previous scene's model IDs.
        scene_presented: bool,
        drawable: bool,
        hidden: bool,
        start: Instant,
        #[cfg(feature = "editor")]
        previous: Instant,
        previous_3d: Instant,
        stats_start: Instant,
        frames: FrameCounts,
        script_error: Option<String>,
        profile_detail: bool,
    }

    impl Live {
        fn new(events: &ActiveEventLoop, options: &Options) -> Result<Self> {
            let script = Script::with_scene(options.scene)?;
            #[cfg(feature = "editor")]
            let first_packet = Some(script.editor_first_packet()?);
            #[cfg(not(feature = "editor"))]
            let attrs = Window::default_attributes()
                .with_title(TITLE)
                .with_inner_size(PhysicalSize::new(1440, 900));
            #[cfg(feature = "editor")]
            let attrs = Window::default_attributes()
                .with_title("Luma Editor")
                .with_theme(Some(winit::window::Theme::Dark))
                .with_inner_size(winit::dpi::LogicalSize::new(1280., 800.))
                .with_min_inner_size(winit::dpi::LogicalSize::new(640., 380.));
            #[cfg(luma_presented)]
            let attrs = attrs.with_inner_size(PhysicalSize::new(1920, 1080));
            let window = Arc::new(events.create_window(attrs)?);
            let instance = instance();
            let surface = instance.create_surface(window.clone())?;
            let size = window.inner_size();
            #[cfg(feature = "editor")]
            let layout = editor::Layout::load();
            #[cfg(feature = "editor")]
            let viewport = layout.physical(size.width, size.height, window.scale_factor());
            #[cfg(feature = "editor")]
            let (view_width, view_height) = (viewport[2], viewport[3]);
            #[cfg(not(feature = "editor"))]
            let (view_width, view_height) = (size.width.max(1), size.height.max(1));
            let mut engine = pollster::block_on(Engine::new(
                &instance,
                Some(&surface),
                view_width,
                view_height,
            ))?;
            #[cfg(feature = "editor")]
            engine.configure_editor(&surface, size.width, size.height, viewport);
            options.apply(&mut engine);
            engine.enable_audio();
            if options.profile {
                options.start_profile(&mut engine);
            }
            #[cfg(luma_presented)]
            if options.profile && !engine.start_gpu_trace() {
                return Err("GPU timestamp queries unavailable".into());
            }
            let start = Instant::now();
            window.request_redraw();
            #[allow(unused_mut)]
            let mut live = Self {
                #[cfg(luma_editor_check)]
                ride_trace: drive_trace::Trace::new(&mut engine, options.document.is_some())?,
                #[cfg(luma_presented)]
                trace: crate::live::Run::new(options.boot, options.profile)?,
                #[cfg(luma_presented)]
                trace_scene: options.scene,
                #[cfg(feature = "editor")]
                editor: Editor::new(&window, &engine, options.scene, layout)?,
                #[cfg(feature = "editor")]
                first_packet,
                window,
                surface,
                engine,
                script,
                input: Input::default(),
                movement: starts_with_movement(options.scene),
                scene_presented: false,
                drawable: size.width > 0 && size.height > 0,
                hidden: false,
                start,
                #[cfg(feature = "editor")]
                previous: start,
                previous_3d: start,
                stats_start: start,
                frames: FrameCounts::default(),
                script_error: None,
                profile_detail: options.profile_detail,
            };
            #[cfg(feature = "editor")]
            {
                live.engine.pause_audio(true);
                if let Some((root, key)) = &options.document {
                    live.editor.open_scene_file(&mut live.engine, root, key)?;
                    live.first_packet = None;
                }
                if options.projects {
                    live.editor.open_projects(false);
                }
            }
            live.update_title(None);
            Ok(live)
        }

        #[cfg(feature = "editor")]
        fn select_scene(&mut self, slot: u8) -> bool {
            let candidate = Script::with_scene(slot);
            #[cfg(feature = "editor")]
            let candidate = candidate.and_then(|script| {
                self.first_packet = Some(script.editor_first_packet()?);
                Ok(script)
            });
            match candidate {
                Ok(script) => {
                    self.script_error = None;
                    self.script = script;
                    self.engine.set_model(false);
                    self.input.reset();
                    self.movement = starts_with_movement(slot);
                    self.scene_presented = false;
                    self.start = Instant::now();
                    self.update_title(None);
                    #[cfg(feature = "editor")]
                    {
                        self.engine.editor_leave_document();
                        self.editor.selected(Some(slot));
                    }
                    true
                }
                Err(message) => {
                    eprintln!("Kept previous scene: {message}");
                    #[cfg(feature = "editor")]
                    self.editor.error(message);
                    false
                }
            }
        }

        #[cfg(feature = "editor")]
        fn action(&mut self, action: Action) {
            if self.editor.resting() {
                self.editor.wake();
                self.window.request_redraw();
            }
            let before = self.editor.viewport(&self.window);
            let from_hub = self.editor.projects();
            if from_hub && !matches!(action, Action::Projects) {
                if action == Action::Quit && self.editor.cancel_before_exit() {
                    self.window.request_redraw();
                    return;
                }
                self.editor.leave_projects();
                self.engine
                    .pause_audio(self.hidden || self.editor.paused() || self.editor.editing());
                self.engine.reset_frame_history();
                self.previous_3d = Instant::now();
                self.previous = self.previous_3d;
                self.window.request_redraw();
            }
            // A viewport-only change should not release a held throttle or
            // wait for an OS key repeat that the game intentionally ignores.
            if !matches!(action, Action::Reset | Action::Toggle(_) | Action::Hide) {
                self.engine.clear_actions();
            }
            if self.editor.guard(&self.window, action) {
                if before != self.editor.viewport(&self.window) {
                    self.resize(self.window.inner_size());
                }
                self.window.request_redraw();
                return;
            }
            match action {
                Action::Projects => {
                    if !self.editor.projects() {
                        self.editor.open_projects(true);
                    }
                    self.engine.pause_audio(true);
                    self.engine.reset_frame_history();
                    self.input = Input::default();
                    self.window.request_redraw();
                }
                Action::Workspace => (),
                Action::Code(_) | Action::Inputs => {
                    self.editor.open_source(action);
                    self.engine.pause_audio(true);
                    self.engine.reset_frame_history();
                    self.input = Input::default();
                    self.window.request_redraw();
                }
                Action::OpenDocument => {
                    if let Err(e) = self.editor.open_document(&mut self.engine) {
                        if from_hub {
                            self.editor.project_error(e);
                            self.engine.pause_audio(true);
                        } else {
                            self.editor.error(e);
                        }
                    } else {
                        self.first_packet = None;
                        self.script_error = None;
                        self.input.reset();
                        self.movement = false;
                        self.scene_presented = false;
                        self.engine.pause_audio(true);
                        self.resize(self.window.inner_size());
                    }
                    self.window.request_redraw();
                }
                Action::Quit => self.editor.quit = true,
                Action::Save
                | Action::Undo
                | Action::Redo
                | Action::Ground
                | Action::Revert
                | Action::AddBox
                | Action::AddSphere
                | Action::AddPointLight
                | Action::AddSpotLight
                | Action::Duplicate
                | Action::Delete => self.editor.edit_action(&mut self.engine, action),
                Action::Play if self.editor.is_document() => {
                    if let Err(e) = self.editor.play_document(&mut self.engine) {
                        self.editor.error(e);
                    }
                    self.engine
                        .pause_audio(self.hidden || self.editor.editing());
                    self.editor.record(action);
                    self.input.reset();
                }
                Action::Play => {
                    if self.engine.showing_model() {
                        self.engine.editor_reset_sample();
                        self.editor.selected(None);
                    } else if !self.select_scene(self.script.slot()) {
                        return;
                    }
                    self.editor.play();
                    self.engine
                        .pause_audio(self.hidden || self.editor.editing());
                    self.editor.record(action);
                    self.input.reset();
                }
                Action::Select(idx) if idx == SCENES.len() => {
                    self.engine.editor_leave_document();
                    self.input.reset();
                    self.engine.set_model(true);
                    self.engine.editor_reset_sample();
                    self.editor.selected(None);
                }
                Action::Select(idx) => {
                    self.select_scene(idx as u8);
                }
                Action::Toggle(k) => {
                    let e = &mut self.engine;
                    match k {
                        OptionKey::Wind => e.set_wind(!e.wind()),
                        OptionKey::Fog => e.set_volumetric_fog(!e.volumetric_fog()),
                        OptionKey::Clouds => e.set_dynamic_sky(!e.dynamic_sky()),
                        OptionKey::Focus => e.set_depth_of_field(!e.depth_of_field()),
                        OptionKey::Transmission => e.set_transmission(!e.transmission()),
                        OptionKey::Reflections => e.set_local_reflections(!e.local_reflections()),
                        OptionKey::Gi => e.set_probe_gi(!e.probe_gi()),
                        OptionKey::FrameGen => e.set_frame_generation(!e.frame_generation()),
                        OptionKey::Lod => {
                            let enable = !e.vegetation_lod();
                            e.set_static_lod(enable);
                            e.set_vegetation_lod(enable);
                        }
                        OptionKey::Occlusion => e.set_occlusion(!e.occlusion()),
                        OptionKey::Impostors => e.set_tree_impostors(!e.tree_impostors()),
                    }
                }
                Action::Pause => {
                    self.editor.set_paused(!self.editor.paused());
                    self.engine.pause_audio(self.hidden || self.editor.paused());
                    self.input.reset();
                    self.editor.record(action);
                }
                Action::Restart if self.editor.is_document() => {
                    if let Err(e) = self.editor.open_document(&mut self.engine) {
                        self.editor.error(e)
                    }
                    self.input.reset();
                }
                Action::Restart => {
                    self.editor.record(action);
                    if self.engine.showing_model() {
                        self.engine.editor_reset_sample();
                        self.editor.selected(None);
                    } else {
                        self.select_scene(self.script.slot());
                    }
                }
                Action::Reset => {
                    self.editor.record(action);
                    self.input.reset_pointer();
                    self.editor.reset_view(&mut self.engine);
                }
                Action::Hide => {
                    self.editor.toggle(&self.window);
                    self.resize(self.window.inner_size());
                }
            }
            self.update_title(None);
        }

        fn resize(&mut self, size: PhysicalSize<u32>) {
            #[cfg(feature = "editor")]
            self.editor.wake();
            self.input.reset_pointer();
            self.input.leave();
            self.drawable = size.width > 0 && size.height > 0;
            if self.drawable {
                #[cfg(feature = "editor")]
                self.engine.configure_editor(
                    &self.surface,
                    size.width,
                    size.height,
                    self.editor.viewport(&self.window),
                );
                #[cfg(not(feature = "editor"))]
                self.engine
                    .configure(&self.surface, size.width, size.height);
                self.window.request_redraw();
            }
        }

        fn submitted(&mut self, kind: Presentation) {
            self.frames.add(kind);
            let elapsed = self.stats_start.elapsed().as_secs_f32();
            if elapsed >= 1. {
                self.update_title(Some(elapsed));
                self.frames = FrameCounts::default();
                self.stats_start = Instant::now();
            }
        }

        fn update_title(&self, elapsed: Option<f32>) {
            #[cfg(feature = "editor")]
            if !self.editor.projects()
                && let Some(title) = self.editor.document_title()
            {
                self.window.set_title(&title);
                return;
            }
            let rate = elapsed.map(|seconds| {
                let total = self.frames.total as f32 / seconds;
                if self.engine.frame_generation() {
                    let real = self.frames.rendered as f32 / seconds;
                    let generated = self.frames.generated as f32 / seconds;
                    format!(" · {real:.1} 3B/sn · {generated:.1} ara/sn · {total:.1} sunum isteği/sn")
                } else {
                    format!(" · {total:.1} FPS")
                }
            }).unwrap_or_default();
            let width = f64::from(self.window.inner_size().width) / self.window.scale_factor();
            if self.engine.gpu_profiling() {
                use std::fmt::Write;
                let mode = if self.profile_detail {
                    "GPU ayrıntı"
                } else {
                    "GPU"
                };
                let mut title = format!("{TITLE}{rate}  |  H {mode}");
                if let Some(report) = self.engine.gpu_profile() {
                    let _ = write!(title, " {:.2} ms", report.span_ms);
                    let limit = if width >= 900. { 2 } else { 1 };
                    for row in report.rows.iter().take(limit) {
                        let _ = write!(title, "  |  {} {:.2} ms", row.label, row.mean_ms);
                    }
                } else {
                    title.push_str(" ölçülüyor…");
                }
                self.window.set_title(&title);
                return;
            }
            #[cfg(feature = "editor")]
            self.window.set_title(if self.editor.visible {
                "Luma Editor"
            } else if self.editor.lang() {
                "Luma Editor   ·   U   Show panels"
            } else {
                "Luma Editor   ·   U   Panelleri göster"
            });
            #[cfg(not(feature = "editor"))]
            if self.movement && !self.engine.showing_model() {
                let name = SCENES[self.script.slot() as usize];
                let controls = if name.starts_with("night") {
                    "WASD Yürü · Sürükle Bak · Tıkla Kullan"
                } else if name == "walk" {
                    "WASD Yürü · Sürükle Bak · Tekerlek Yaklaş"
                } else {
                    "WASD Hareket · Tıkla · Sürükle"
                };
                self.window
                    .set_title(&format!("{TITLE}{rate}  |  {controls}"));
                return;
            }
            #[cfg(not(feature = "editor"))]
            self.player_title(width, &rate);
        }
        #[cfg(not(feature = "editor"))]
        fn player_title(&self, _width: f64, rate: &str) {
            let scene = if self.engine.showing_model() {
                "lantern"
            } else {
                SCENES[self.script.slot() as usize]
            };
            let mode = if self.engine.probe_gi() {
                "Hibrit GI"
            } else {
                "SSGI"
            };
            let specular = if self.engine.local_reflections() {
                "Yerel"
            } else {
                "SSR"
            };
            let sky = if self.engine.dynamic_sky() {
                "Bulutlar"
            } else {
                "Panorama"
            };
            let wind = if self.engine.wind() {
                "Rüzgâr açık"
            } else {
                "Rüzgâr kapalı"
            };
            let lod = match (self.engine.vegetation_lod(), self.engine.tree_impostors()) {
                (false, _) => "LOD kapalı",
                (true, true) => "LOD açık  I Impostor açık",
                (true, false) => "LOD açık  I Impostor kapalı",
            };
            let occlusion = if self.engine.occlusion() {
                let [_, hidden] = self.engine.occlusion_counts();
                format!("{hidden} nesne elendi")
            } else {
                "Eleme kapalı".to_owned()
            };
            let fog = if self.engine.volumetric_fog() {
                "Hacimsel sis"
            } else {
                "Basit sis"
            };
            let lens = if self.engine.depth_of_field() {
                "Sığ odak"
            } else {
                "Tam netlik"
            };
            let glass = if self.engine.transmission() {
                "Saydam cam"
            } else {
                "Opak cam"
            };
            let profile = if self.engine.gpu_profiling_supported() {
                "H GPU ölçümü kapalı"
            } else {
                "GPU ölçümü desteklenmiyor"
            };
            let fg = if self.engine.frame_generation() {
                "  |  MetalFX FG"
            } else {
                ""
            };
            self.window.set_title(&format!(
                "{TITLE}{rate}{fg}  |  O {occlusion}  |  {profile}  |  {scene}  |  W {wind}  L {lod}  V {glass}  F {fog}  B {lens}  G {mode}  R {specular}  C {sky}"
            ));
        }

        fn draw(&mut self) -> Result<()> {
            #[cfg(luma_editor_check)]
            let draw_start = Instant::now();
            #[cfg(feature = "editor")]
            {
                let s = self.window.inner_size();
                self.engine.editor_copy_access(
                    &self.surface,
                    s.width,
                    s.height,
                    self.editor.share_images(),
                );
            }
            #[cfg(luma_presented)]
            let begin = crate::live::now();
            #[cfg(feature = "editor")]
            let wait = Instant::now();
            let frame = match self.surface.get_current_texture() {
                Ok(frame) => frame,
                Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                    self.resize(self.window.inner_size());
                    return Ok(());
                }
                Err(wgpu::SurfaceError::Timeout) => return Ok(()),
                Err(e) => return Err(e.into()),
            };
            #[cfg(luma_presented)]
            let acquired = crate::live::now();
            let now = Instant::now();
            #[cfg(feature = "editor")]
            let elapsed = now - std::mem::replace(&mut self.previous, now);
            #[cfg(feature = "editor")]
            if self.editor.projects() {
                // No 3D render or game update behind the project center.
                self.start = (self.start + elapsed).min(now);
                self.previous_3d = now;
                self.stats_start = now;
                self.frames = FrameCounts::default();
                let view = frame.texture.create_view(&Default::default());
                let action = self.editor.draw(&self.window, &mut self.engine, &view)?;
                self.window.pre_present_notify();
                frame.present();
                if let Some(action) = action {
                    self.action(action);
                }
                return Ok(());
            }
            let step = (now - self.previous_3d).as_secs_f32();
            if step > 0.25 {
                self.engine.reset_frame_history();
            }
            let dt = step.min(0.1);
            #[cfg(any(not(feature = "editor"), luma_presented))]
            let size = frame.texture.size();
            #[cfg(feature = "editor")]
            let viewport = self.editor.viewport(&self.window);
            #[cfg(feature = "editor")]
            let (width, height) = (viewport[2], viewport[3]);
            #[cfg(not(feature = "editor"))]
            let (width, height) = (size.width, size.height);
            #[cfg(feature = "editor")]
            let dt = if self.editor.paused() || self.editor.editing() {
                self.start = (self.start + elapsed).min(now);
                self.previous_3d = now;
                0.
            } else {
                dt
            };
            // MetalFX Frame Generation Phase B: present the already-rendered real
            // frame paired with the last interpolated frame, keeping egui crisp at
            // full output framerate without re-running the 3D pipeline or consuming
            // queued user inputs.
            #[cfg(not(luma_presented))]
            {
                #[cfg(feature = "editor")]
                let ready = self.first_packet.is_none();
                #[cfg(not(feature = "editor"))]
                let ready = true;
                if ready && self.engine.has_pending_generated_frame() {
                    let view = frame.texture.create_view(&Default::default());
                    if self.engine.present_pending_frame(&view)? {
                        #[cfg(feature = "editor")]
                        self.editor
                            .share_held(&self.engine, &frame.texture, viewport);
                        #[cfg(feature = "editor")]
                        let action = self.editor.draw(&self.window, &mut self.engine, &view)?;
                        self.window.pre_present_notify();
                        frame.present();
                        #[cfg(feature = "editor")]
                        self.editor.presented(wait, now, Presentation::Held);
                        #[cfg(feature = "editor")]
                        if let Some(action) = action {
                            self.action(action);
                        }
                        #[cfg(feature = "editor")]
                        {
                            let next = self.editor.viewport(&self.window);
                            if next != viewport {
                                self.input.reset_pointer();
                                self.input.leave();
                                self.engine.set_editor_viewport(next);
                            }
                        }
                        self.submitted(Presentation::Held);
                        return Ok(());
                    }
                }
            }
            self.previous_3d = now;
            #[cfg(feature = "editor")]
            let dt = if self.engine.frame_generation() {
                dt
            } else {
                self.editor.vehicle_step(dt)
            };
            #[cfg(luma_editor_check)]
            let input_sample = Instant::now();
            let (input, mut extra) = self.input.take(dt, PhysicalSize::new(width, height));
            #[cfg(luma_presented)]
            let input = {
                if input != [0.; 4] || extra[0] != 0. || extra[3] != 0. {
                    return Err("External input during the controlled route".into());
                }
                if (width, size.height) != (1920, 1080)
                    || self.script.slot() != self.trace_scene
                    || !matches!(SCENES[self.trace_scene as usize], "walk" | "car")
                    || self.engine.showing_model()
                {
                    return Err("Live route requires a fixed 1920x1080 walk or car scene".into());
                }
                let (camera, movement) = self.trace.sample(acquired);
                extra = movement;
                camera
            };
            let mut camera = input;
            let mut game = input;
            #[cfg(feature = "editor")]
            if self.editor.editing() {
                self.editor.tune_camera(&mut camera);
                if extra[3] as u8 & 1 != 0
                    && (self.scene_presented || self.engine.showing_model())
                    && self.editor.visible
                {
                    self.editor.pick(&self.engine, extra[1], extra[2]);
                }
                game = [0.; 4];
                extra = [0., -1., -1., 0.];
            }
            // A foreground lantern takes all viewer input. Otherwise arrows
            // control the lead bird without moving the tracking camera.
            if self.engine.showing_model() {
                game = [0.; 4];
                extra = [0., -1., -1., 0.];
            } else if SCENES[self.script.slot() as usize] == "flight" {
                camera[3] = 0.;
            }
            let hit = if extra[3] as u8 & 1 != 0
                && self.scene_presented
                && !self.engine.showing_model()
            {
                self.engine.pick(extra[1], extra[2])
            } else {
                None
            };
            #[cfg(feature = "editor")]
            let freeze = (self.editor.paused() || self.editor.editing())
                && (self.scene_presented || self.engine.showing_model());
            #[cfg(not(feature = "editor"))]
            let freeze = false;
            #[cfg(feature = "editor")]
            let first = self.first_packet.take();
            #[cfg(not(feature = "editor"))]
            let first: Option<Vec<f32>> = None;
            #[cfg(feature = "editor")]
            let document = self.editor.is_document();
            #[cfg(not(feature = "editor"))]
            let document = false;
            #[cfg(feature = "editor")]
            if document && !freeze && !self.editor.editing() {
                self.engine.controller_input(self.window.has_focus());
                self.editor
                    .document_drive(&mut self.engine, extra, game, dt)?;
            }
            let packet = if document {
                Vec::new()
            } else if let Some(packet) = first {
                packet
            } else if freeze {
                #[cfg(feature = "editor")]
                if self.editor.editing() && !self.editor.dirty() && !self.engine.showing_model() {
                    self.script.editor_refresh().unwrap_or_else(|e| {
                        self.editor.error(e);
                        Vec::new()
                    })
                } else {
                    Vec::new()
                }
                #[cfg(not(feature = "editor"))]
                Vec::new()
            } else {
                match self.script.frame_with_feedback(
                    dt,
                    (now - self.start).as_secs_f32(),
                    game,
                    extra,
                    [
                        hit.as_deref(),
                        None,
                        self.engine.character_frame().as_deref(),
                    ],
                ) {
                    Ok(packet) => {
                        self.script_error = None;
                        packet
                    }
                    Err(message) => {
                        // Keep presenting the last valid scene so a saved script can recover.
                        if self.script_error.as_ref() != Some(&message) {
                            eprintln!("Game error: {message}");
                            #[cfg(feature = "editor")]
                            self.editor.error(message.clone());
                            self.script_error = Some(message);
                        }
                        Vec::new()
                    }
                }
            };
            #[cfg(luma_presented)]
            let scripted = crate::live::now();
            #[cfg(luma_editor_check)]
            let cpu_start = Instant::now();
            let view = frame.texture.create_view(&Default::default());
            #[cfg(feature = "editor")]
            if self.editor.resting() {
                self.stats_start = now;
                self.frames = FrameCounts::default();
                if camera == [0.; 4]
                    && packet.is_empty()
                    && self.editor.can_hold(&self.engine, viewport)
                    && self.engine.editor_redisplay(&view)?
                {
                    let action = self.editor.draw(&self.window, &mut self.engine, &view)?;
                    self.window.pre_present_notify();
                    frame.present();
                    if let Some(a) = action {
                        self.action(a);
                    }
                    let next = self.editor.viewport(&self.window);
                    if next != viewport {
                        self.editor.wake();
                        self.input.reset_pointer();
                        self.input.leave();
                        self.engine.set_editor_viewport(next);
                    }
                    return Ok(());
                }
                self.editor.wake();
            }
            #[cfg(feature = "editor")]
            let stable = packet.is_empty() && camera == [0.; 4] && self.engine.editor_settled();
            #[cfg(luma_editor_check)]
            let stable = stable && self.ride_trace.is_none();
            #[cfg(feature = "editor")]
            self.engine
                .editor_render(&view, &packet, camera, dt, |engine| {
                    self.editor.bind(engine, &self.script.editor_revision)
                })?;
            #[cfg(not(feature = "editor"))]
            self.engine.render(&view, &packet, camera, dt)?;
            self.scene_presented = self.script_error.is_none() && !self.engine.showing_model();
            if self.scene_presented && self.movement != self.engine.wants_movement() {
                self.movement = self.engine.wants_movement();
                self.input.reset();
                self.update_title(None);
            }
            let kind = if self.engine.has_pending_generated_frame() {
                Presentation::Interpolated
            } else {
                Presentation::Direct
            };
            #[cfg(feature = "editor")]
            self.editor.share_render(
                &frame.texture,
                editor::Rendered {
                    engine: &self.engine,
                    script: &self.script,
                    error: self.script_error.as_deref(),
                    viewport,
                    update_interval: step,
                    cpu_ms: now.elapsed().as_secs_f64() * 1000.,
                    kind,
                },
            );
            #[cfg(feature = "editor")]
            self.editor.rendered(&self.engine, viewport, stable);
            #[cfg(luma_editor_check)]
            let draw_done = Instant::now();
            #[cfg(feature = "editor")]
            let action = self.editor.draw(&self.window, &mut self.engine, &view)?;
            #[cfg(luma_editor_check)]
            let panel_done = Instant::now();
            #[cfg(luma_presented)]
            let rendered = crate::live::now();
            self.window.pre_present_notify();
            frame.present();
            #[cfg(feature = "editor")]
            self.editor.presented(wait, now, kind);
            #[cfg(luma_editor_check)]
            if self.trace_drive(
                wait,
                now,
                input_sample,
                dt,
                [
                    draw_start,
                    now,
                    cpu_start,
                    draw_done,
                    panel_done,
                    Instant::now(),
                ],
            )? {
                self.editor.quit = true;
            }
            #[cfg(luma_presented)]
            self.trace.record(
                [begin, acquired, scripted, rendered, crate::live::now()],
                self.engine.probe_events(),
                dt,
                extra[0],
                input[0],
            )?;
            #[cfg(feature = "editor")]
            if let Some(action) = action {
                self.action(action);
            }
            #[cfg(feature = "editor")]
            {
                let next = self.editor.viewport(&self.window);
                if next != viewport {
                    self.input.reset_pointer();
                    self.input.leave();
                    self.engine.set_editor_viewport(next);
                }
            }
            self.submitted(kind);
            Ok(())
        }
    }

    fn headless(options: Options) -> Result<()> {
        const DT: f32 = 1. / 60.;
        const WARMUP: usize = 32;
        const SAMPLES: usize = 180;
        let start = Instant::now();
        let mut script = Script::with_scene(options.scene)?;
        let size = wgpu::Extent3d {
            width: 1920,
            height: 1080,
            depth_or_array_layers: 1,
        };
        let mut engine =
            pollster::block_on(Engine::new(&instance(), None, size.width, size.height))?;
        options.apply(&mut engine);
        #[cfg(feature = "editor")]
        let mut preview = options
            .panel
            .then(|| {
                editor::Preview::new(&engine, options.scene, options.profile, options.projects)
            })
            .transpose()?;
        #[cfg(feature = "editor")]
        let size = wgpu::Extent3d {
            width: size.width
                + if options.panel {
                    editor::EXTRA_WIDTH
                } else {
                    0
                },
            height: size.height
                + if options.panel {
                    editor::EXTRA_HEIGHT
                } else {
                    0
                },
            ..size
        };
        #[cfg(feature = "editor")]
        if options.panel {
            engine.set_editor_viewport([0, editor::VIEW_Y, 1920, 1080]);
        }
        #[cfg(feature = "editor")]
        if let Some((root, key)) = &options.document
            && let Some(panel) = &mut preview
        {
            panel.document(&mut engine, root, key)?;
        }
        let output = engine.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Offscreen RGBA"),
            size,
            dimension: wgpu::TextureDimension::D2,
            format: engine.format,
            mip_level_count: 1,
            sample_count: 1,
            view_formats: &[],
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        });
        let view = output.create_view(&Default::default());
        if options.bench_load {
            return bench_load(&options, &mut script, &mut engine, &view, start);
        }
        #[cfg(feature = "audio-check")]
        if options.bench && !options.model && SCENES[options.scene as usize] == "flight" {
            engine.enable_audio_check();
        }
        for i in 0..WARMUP {
            // A standalone capture profiles the saved frame, without
            // advancing the simulation beyond the usual capture point.
            if options.profile && !options.bench && i + 1 == WARMUP {
                options.start_profile(&mut engine);
            }
            #[cfg(feature = "editor")]
            let document = options.document.is_some();
            #[cfg(not(feature = "editor"))]
            let document = false;
            if document {
                engine.render(&view, &[], [0.; 4], 0.)?;
            } else {
                let packet = script.frame(DT, i as f32 * DT, [0.; 4])?;
                engine.render(&view, &packet, [0.; 4], DT)?;
            }
            #[cfg(feature = "editor")]
            if let Some(panel) = &mut preview {
                panel.paint(&engine, &view, false)?;
                // Give the offscreen rate meter completed frames, not just
                // command submission speed. The live loop never waits here.
                engine.device.poll(wgpu::PollType::Wait)?;
            }
        }
        engine.device.poll(wgpu::PollType::Wait)?;
        if let Some(path) = &options.capture {
            save_png(&engine, &output, path)?;
            println!("Saved {}×{} to {}", size.width, size.height, path.display());
        }
        if options.bench {
            if options.profile {
                options.start_profile(&mut engine);
            }
            let scene = if options.model {
                "lantern"
            } else {
                SCENES[options.scene as usize]
            };
            // Complete one orbit at a fixed simulation rate. Wait after every frame
            // to measure serialized CPU + GPU latency without a display refresh cap.
            // Flight has its own camera path. Injecting right-arrow input
            // would also pin the lead bird to a single clip.
            let input = if scene == "flight" {
                [0.; 4]
            } else {
                [0., 0., 0., std::f32::consts::TAU / SAMPLES as f32]
            };
            let mut samples = [0_f64; SAMPLES];
            let mut plants = [(0u64, 0u64); 2];
            let mut impostors = [0u64; 2];
            let mut occlusion = [0u64; 2];
            let mut plant_work = [0u64; 4];
            let mut terrain_work = [0u64; 3];
            let mut static_work = [0u64; 15];
            for (i, ms) in samples.iter_mut().enumerate() {
                let start = Instant::now();
                let mut packet = script.frame(DT, (WARMUP + i) as f32 * DT, input)?;
                // A separate stress test, keeping the regular capture and
                // orbit identical while forcing real light and shadow updates.
                if options.moving_sun {
                    let angle = -0.66 + 0.8 * (i + 1) as f32 / SAMPLES as f32;
                    let mut sun = [0.; 16];
                    sun[0] = 4.;
                    sun[2..5].copy_from_slice(&[angle.sin(), 0.72, angle.cos()]);
                    sun[14] = 1.;
                    packet.extend_from_slice(&sun);
                }
                engine.render(&view, &packet, input, DT)?;
                #[cfg(feature = "audio-check")]
                if scene == "flight" && engine.playing_sources() < 2 {
                    return Err("The two audio beds are not running".into());
                }
                #[cfg(feature = "editor")]
                let ui_cpu = preview
                    .as_mut()
                    .map(|p| p.paint(&engine, &view, true))
                    .transpose()?;
                engine.device.poll(wgpu::PollType::Wait)?;
                *ms = start.elapsed().as_secs_f64() * 1000.;
                #[cfg(feature = "editor")]
                if let (Some(panel), Some(cpu)) = (&mut preview, ui_cpu) {
                    panel.sample(&engine, cpu)?;
                }
                for ((drawn, full), (n, original)) in
                    plants.iter_mut().zip(engine.vegetation_triangles())
                {
                    *drawn += n;
                    *full += original;
                }
                for (total, count) in static_work.iter_mut().zip(engine.static_lod_work()) {
                    *total += count;
                }
                for (total, count) in plant_work.iter_mut().zip(engine.plant_work()) {
                    *total += count;
                }
                if scene == "valley" {
                    for (total, count) in terrain_work.iter_mut().zip(engine.terrain_work()) {
                        *total += count;
                    }
                }
                for (total, count) in impostors.iter_mut().zip(engine.impostor_counts()) {
                    *total += u64::from(count);
                }
                for (total, count) in occlusion.iter_mut().zip(engine.occlusion_counts()) {
                    *total += u64::from(count);
                }
            }
            if options.bench_frames {
                // Output only after the last GPU fence. The paired Mac report
                // uses the original orbit order, before the percentile sort.
                let ns = samples.map(|ms| ((ms * 1e6).round() as u64).to_string());
                println!("frames_ns\t{}", ns.join(","));
            }
            #[cfg(feature = "editor")]
            if let Some(panel) = &preview {
                println!("Editor workspace · 2560×1708 · 2x");
                panel.report();
            }
            samples.sort_unstable_by(f64::total_cmp);
            let mean = samples.iter().sum::<f64>() / SAMPLES as f64;
            let p95 = samples[(95 * SAMPLES).div_ceil(100) - 1];
            let specular = if options.ssr { "SSR" } else { "Local + SSR" };
            let mode = if options.ssgi { "SSGI" } else { "DDGI + SSGI" };
            let sky = if options.static_sky {
                "static sky"
            } else {
                "dynamic sky"
            };
            let light = if options.moving_sun {
                "moving sun"
            } else {
                "scene sun"
            };
            let fog = if options.simple_fog {
                "simple fog"
            } else {
                "volumetric fog"
            };
            let lens = if options.dof { "DoF on" } else { "DoF off" };
            let wind = if options.no_wind {
                "wind off"
            } else {
                "wind on"
            };
            let lod = match (options.no_lod, options.no_impostors) {
                (true, _) => "LOD off",
                (false, true) => "LOD on · impostors off",
                (false, false) => "LOD on · impostors on",
            };
            let glass = if options.no_glass {
                "transmission off"
            } else {
                "transmission on"
            };
            let culling = if options.no_occlusion {
                "occlusion off"
            } else {
                "occlusion on"
            };
            let water = match (scene, options.no_water) {
                ("lake" | "river" | "sea" | "ocean" | "valley", true) => " · water off",
                ("lake" | "river" | "sea" | "ocean" | "valley", false) => " · water on",
                _ => "",
            };
            println!(
                "Metal 1920×1080 · {scene} · {mode} · {specular} · {sky} · {light} · {wind}{water} · {lod} · {culling} · {fog} · {lens} · {glass} · {SAMPLES} frames · CPU + GPU (serialized)"
            );
            println!(
                "mean {mean:.2} ms · p95 {p95:.2} ms · {:.1} FPS",
                1000. / mean
            );
            if scene == "valley" {
                let [triangles, before, draws] = terrain_work;
                let [
                    held,
                    pending,
                    near,
                    missing,
                    requests,
                    loaded,
                    evicted,
                    failed,
                    bytes,
                    gpu,
                    _,
                    peak,
                ] = engine.stream_stats();
                println!(
                    "Valley · {held} resident · {pending}/{peak} pending/peak · {missing}/{near} missing/near · {requests} requests · {loaded} loaded · {evicted} evicted · {failed} failed · {bytes} bytes read · {gpu} GPU bytes"
                );
                println!(
                    "Terrain · {SAMPLES}-frame totals · {triangles} triangles · {before} before culling · {draws} draws"
                );
            }
            if static_work != [0; 15] {
                for (pass, [drawn, full, draws, instances, reduced]) in ["camera", "sun", "mirror"]
                    .into_iter()
                    .zip(static_work.as_chunks::<5>().0)
                {
                    println!(
                        "Static LOD · {pass} · {drawn} triangles · {full} full · {draws} draws · {instances} instances · {reduced} reduced"
                    );
                }
            }
            for (pass, (drawn, full)) in ["camera", "sun"].into_iter().zip(plants) {
                if full > 0 {
                    let saved = 100. * (full as f64 - drawn as f64) / full as f64;
                    println!("Plant triangles · {pass} · {drawn}/{full} · {saved:.2}% saved");
                }
            }
            if plant_work != [0; 4] {
                let [parts, triangles, eye, sun] = plant_work;
                println!(
                    "Trunk occlusion · {SAMPLES}-frame totals · {parts} hidden parts · {triangles} hidden triangles"
                );
                println!("Indexed plant draws · {SAMPLES}-frame totals · {eye} camera · {sun} sun");
            }
            if impostors != [0, 0] {
                let [replaced, transitioning] = impostors;
                println!(
                    "Tree impostors · {SAMPLES}-frame totals · {replaced} replaced · {transitioning} transitioning"
                );
            }
            if !options.no_occlusion {
                let [tested, hidden] = occlusion;
                println!(
                    "Camera occlusion · {SAMPLES}-frame totals · {tested} tested · {hidden} hidden"
                );
            }
        }
        if options.profile {
            // The last frame has completed, but there is no next render
            // to collect its asynchronous readback.
            if engine.gpu_profiling() {
                engine.finish_gpu_profile()?;
            }
            print_gpu_profile(&engine, options.profile_detail);
        }
        Ok(())
    }

    // One fresh process per scene. Include the TS packet and GPU completion
    // in frame latency. Keep frame numbers identical to --capture.
    fn bench_load(
        options: &Options,
        script: &mut Script,
        engine: &mut Engine,
        view: &wgpu::TextureView,
        start: Instant,
    ) -> Result<()> {
        use std::time::Duration;
        const DT: f32 = 1. / 60.;
        const SETTLE: usize = 32;
        const SAMPLES: usize = 60;
        let ms = |d: Duration| d.as_secs_f64() * 1000.;
        if options.load_detail {
            engine.device.poll(wgpu::PollType::Wait)?;
        }
        let setup = start.elapsed();
        let mut samples = [0.; SAMPLES];
        let mut cold = Duration::ZERO;
        let mut warmup = Duration::ZERO;
        let mut later = [0; 3];
        let mut report = luma_engine::load::Report::default();
        for i in 0..SETTLE + SAMPLES {
            let frame_start = Instant::now();
            let mut frame = || -> Result<()> {
                let packet = script.frame(DT, i as f32 * DT, [0.; 4])?;
                engine.render(view, &packet, [0.; 4], DT)?;
                engine.device.poll(wgpu::PollType::Wait)?;
                Ok(())
            };
            if options.load_detail {
                let (result, r) = luma_engine::load::trace(frame);
                result?;
                if i == 0 {
                    report = r;
                } else {
                    later[0] += r.models;
                    later[1] += r.files;
                    later[2] += r.atlases;
                }
            } else {
                frame()?;
            }
            let elapsed = frame_start.elapsed();
            if i == 0 {
                cold = elapsed;
            } else if i < SETTLE {
                warmup += elapsed;
            } else {
                samples[i - SETTLE] = ms(elapsed);
            }
        }
        samples.sort_by(f64::total_cmp);
        let scene = if options.model {
            "lantern"
        } else {
            SCENES[options.scene as usize]
        };
        println!(
            "load scene={scene} detail={} ms setup={:.3} first={:.3} total={:.3} settle_mean={:.3} fixed_mean={:.3} fixed_p95={:.3}",
            options.load_detail,
            ms(setup),
            ms(cold),
            ms(setup + cold),
            ms(warmup) / (SETTLE - 1) as f64,
            samples.iter().sum::<f64>() / SAMPLES as f64,
            samples[(SAMPLES * 95).div_ceil(100) - 1]
        );
        if options.load_detail {
            let r = report;
            println!(
                "cold models={} files={} images={} atlases={} ms assets={:.3} read={:.3} decode={:.3} lod={:.3} linear={:.3} srgb={:.3} coverage={:.3} writes={:.3} drain={:.3} bake={:.3}",
                r.models,
                r.files,
                r.images,
                r.atlases,
                ms(r.assets),
                ms(r.read),
                ms(r.decode),
                ms(r.lod),
                ms(r.linear),
                ms(r.srgb),
                ms(r.coverage),
                ms(r.writes),
                ms(r.drain),
                ms(r.bake)
            );
            println!(
                "later models={} files={} atlases={}",
                later[0], later[1], later[2]
            );
        }
        Ok(())
    }

    fn print_gpu_profile(engine: &Engine, detail: bool) {
        if !engine.gpu_profiling_supported() {
            println!("Bu aygıt GPU zaman ölçümünü desteklemiyor.");
            return;
        }
        let Some(report) = engine.gpu_profile() else {
            println!("GPU zaman ölçümü için geçerli örnek alınamadı.");
            return;
        };
        println!(
            "GPU aralığı · {} kare ölçüldü · {} atlandı · ortalama {:.3} ms · p95 {:.3} ms",
            report.frames, report.skipped, report.span_ms, report.p95_ms
        );
        if detail {
            println!(
                "Ayrıntılı ölçümde G-buffer bölünür. Ek çizim geçişleri süreleri etkileyebilir."
            );
        }
        let width = report
            .rows
            .iter()
            .map(|r| r.label.chars().count())
            .max()
            .unwrap_or(0)
            .max(16);
        println!(
            "{:<width$} {:>11} {:>11} {:>11} {:>11} {:>12}",
            "GPU aşaması", "Ort. ms", "Etkin ms", "p95 ms", "Ham ms", "Etkin kare"
        );
        for row in report.rows {
            println!(
                "{:<width$} {:>11.3} {:>11.3} {:>11.3} {:>11.3} {:>12}",
                row.label, row.mean_ms, row.active_ms, row.p95_ms, row.window_ms, row.active
            );
        }
        println!(
            "Ham ms başlangıç ve bitiş arasındaki ortalama süredir. Tahminler, önceki görüntüyü beklerken geçen süreyi düşer."
        );
        println!(
            "Ort. ve p95 tüm ölçülen kareleri kapsar. Etkin ms, aşamanın çalıştığı karelerin ortalamasıdır."
        );
        println!(
            "GPU aralığı ilk aşamanın başlangıcından son bitişe kadar geçen süredir. Aşamalar örtüşebilir."
        );
    }

    fn save_png(engine: &Engine, output: &wgpu::Texture, path: &Path) -> Result<()> {
        let extent = output.size();
        let stride = extent.width * 4;
        // At 1920 pixels, RGBA8 rows already satisfy WebGPU's alignment.
        assert!(stride.is_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
        let staging = engine.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("PNG readback"),
            size: u64::from(stride) * u64::from(extent.height),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            extent,
        );
        engine.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        let slice = staging.slice(..);
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        engine.device.poll(wgpu::PollType::Wait)?;
        rx.recv()??;
        image::save_buffer_with_format(
            path,
            &slice.get_mapped_range(),
            extent.width,
            extent.height,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        )?;
        staging.unmap();
        Ok(())
    }
}
