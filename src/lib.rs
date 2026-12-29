//! Luma — one raster renderer for Metal and WebGPU.
pub mod actions;
mod assets;
#[cfg(all(target_os = "macos", feature = "editor"))]
pub mod editor_scene;
mod model_check;
#[cfg(not(target_arch = "wasm32"))]
pub use assets::check_model;
mod audio;
#[cfg(feature = "audio-check")]
pub use audio::sound_trace;
#[cfg(target_os = "macos")]
mod checkpoint;
mod clouds;
#[cfg(any(feature = "diagnostics", all(feature = "editor", target_os = "macos")))]
mod diagnostics;
pub mod document;
mod environment;
mod fog;
mod follow;
pub mod game;
#[cfg(target_os = "macos")]
mod game_native;
pub mod ui;
pub mod vehicle;
#[cfg(all(target_os = "macos", feature = "diagnostics"))]
#[doc(hidden)]
pub use game_native::ProjectPlayer;
#[cfg(target_os = "macos")]
pub use game_native::{run, run_frames, run_typescript};
#[doc(hidden)]
#[cfg(target_os = "macos")]
pub mod input;
#[cfg(target_os = "macos")]
pub mod load;
mod lod;
mod mesh;
#[cfg(target_os = "macos")]
mod metalfx;
mod mips;
mod physics;
mod picking;
#[cfg(feature = "physics-check")]
pub use physics::{physics_trace, vehicle_trace, vehicle_trial};
mod pipeline;
mod play;
pub use play::Player;
mod probes;
pub mod profile;
mod reflections;
mod renderer;
mod scene;
mod screen;
#[cfg(target_os = "macos")]
pub mod script;
mod skin;
mod stream;
mod vertices;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::{WebEngine, create_game};
mod wind;

use renderer::Renderer;
use scene::Scene;
use wgpu::*;

pub struct Engine {
    pub device: Device,
    pub queue: Queue,
    pub format: TextureFormat,
    size: (u32, u32),
    renderer: Renderer,
    environment: environment::Environment,
    assets: assets::Assets,
    audio: audio::Output,
    game: Scene,
    actions: actions::Map,
    ui: ui::Runtime,
    sample: Scene,
    show_sample: bool,
    probe_gi: bool,
    #[cfg(all(feature = "editor", target_os = "macos"))]
    editor_can_copy: bool,
    #[cfg(all(feature = "editor", target_os = "macos"))]
    editor_copy: bool,
}
impl Engine {
    /// Snapshot of the last resolved capsule in absolute world metres.
    #[doc(hidden)]
    pub fn character_frame(&self) -> Option<String> {
        let physics = self.game.physics.as_ref()?;
        let character = physics
            .character()
            .map(|p| (p.feet.x, p.feet.y, p.feet.z, p.distance, p.grounded));
        if physics.telemetry().next().is_none() {
            return serde_json::to_string(&character?).ok();
        }
        #[derive(serde::Serialize)]
        struct Feedback<'a> {
            character: Option<(f64, f64, f64, f64, bool)>,
            vehicles: std::collections::BTreeMap<u32, &'a vehicle::Telemetry>,
        }
        serde_json::to_string(&Feedback {
            character,
            vehicles: physics.telemetry().collect(),
        })
        .ok()
    }

    /// Yükleyici ilk girişimi tamamlayınca sürümlü raporu döndürür.
    /// İşlem devam ediyorsa veya dosya hiç istenmediyse None.
    pub fn model_report(&self, path: &str) -> Option<String> {
        self.assets.reports.get(path).map(ToString::to_string)
    }

    pub async fn new(
        instance: &Instance,
        surface: Option<&Surface<'_>>,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let options = RequestAdapterOptions {
            compatible_surface: surface,
            power_preference: PowerPreference::HighPerformance,
            force_fallback_adapter: false,
        };
        let mut adapter = instance
            .request_adapter(&options)
            .await
            .map_err(|e| format!("GPU unavailable: {e}"))?;
        // Request only portable pass-boundary timing when advertised. An
        // optional counter must never prevent the ordinary renderer starting.
        let timestamps = adapter.features() & Features::TIMESTAMP_QUERY;
        let descriptor = |required_features| DeviceDescriptor {
            label: Some("Luma"),
            required_features,
            ..Default::default()
        };
        let (device, queue) = match adapter.request_device(&descriptor(timestamps)).await {
            Err(_) if !timestamps.is_empty() => {
                // WebGPU adapters allow only one device request.
                adapter = instance
                    .request_adapter(&options)
                    .await
                    .map_err(|e| e.to_string())?;
                adapter.request_device(&descriptor(Features::empty())).await
            }
            result => result,
        }
        .map_err(|e| e.to_string())?;
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!(
            "Luma | {:?} | {} | {width}×{height}",
            adapter.get_info().backend,
            adapter.get_info().name
        );
        let format = if let Some(s) = surface {
            let formats = s.get_capabilities(&adapter).formats;
            formats
                .iter()
                .find(|f| f.is_srgb())
                .or(formats.first())
                .copied()
                .ok_or("No compatible surface format")?
        } else {
            TextureFormat::Rgba8UnormSrgb
        };
        let environment = environment::Environment::new(&device, &queue)?;
        let mut renderer = Renderer::new(&device, width, height, format, &environment, None);
        renderer.strict_assets = surface.is_none();
        let mut engine = Self {
            device,
            queue,
            format,
            size: (width, height),
            renderer,
            environment,
            assets: Default::default(),
            audio: Default::default(),
            game: Scene::default(),
            actions: Default::default(),
            ui: ui::Runtime::default(),
            sample: Scene::sample(),
            show_sample: false,
            probe_gi: true,
            #[cfg(all(feature = "editor", target_os = "macos"))]
            editor_can_copy: surface.is_some_and(|s| {
                s.get_capabilities(&adapter)
                    .usages
                    .contains(TextureUsages::COPY_SRC)
            }),
            #[cfg(all(feature = "editor", target_os = "macos"))]
            editor_copy: false,
        };
        if let Some(s) = surface {
            engine.configure(s, width, height);
        }
        Ok(engine)
    }
    pub fn configure(&mut self, surface: &Surface<'_>, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.configure_surface(surface, width, height);
        self.resize(width, height);
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub fn configure_editor(
        &mut self,
        surface: &Surface<'_>,
        width: u32,
        height: u32,
        viewport: [u32; 4],
    ) {
        if width == 0 || height == 0 {
            return;
        }
        self.configure_surface(surface, width, height);
        let [x, y, w, h] = viewport;
        let (x, y) = (x.min(width - 1), y.min(height - 1));
        self.set_editor_viewport([x, y, w.clamp(1, width - x), h.clamp(1, height - y)]);
    }

    /// Fiziksel piksel cinsinden [x, y, en, boy]. Panel hareketi pencere
    /// yüzeyini, yalnız konum değişikliği de 3B kaynaklarını yeniden kurmaz.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub fn set_editor_viewport(&mut self, [x, y, width, height]: [u32; 4]) {
        self.resize(width.max(1), height.max(1));
        self.renderer.editor_origin = [x, y];
    }

    /// Only the editor can request a readable surface, and only while an image
    /// grant is active. Reconfigure between drawables, never during a frame.
    #[cfg(all(feature = "editor", target_os = "macos"))]
    pub fn editor_copy_access(
        &mut self,
        surface: &Surface<'_>,
        width: u32,
        height: u32,
        enable: bool,
    ) {
        let enable = enable && self.editor_can_copy;
        if enable != self.editor_copy && width > 0 && height > 0 {
            self.editor_copy = enable;
            self.configure_surface(surface, width, height);
        }
    }

    fn configure_surface(&self, surface: &Surface<'_>, width: u32, height: u32) {
        let config = SurfaceConfiguration {
            width,
            height,
            format: self.format,
            usage: {
                let usage = TextureUsages::RENDER_ATTACHMENT;
                #[cfg(all(feature = "editor", target_os = "macos"))]
                let usage = if self.editor_copy {
                    usage | TextureUsages::COPY_SRC
                } else {
                    usage
                };
                usage
            },
            present_mode: PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: CompositeAlphaMode::Auto,
            // Chrome yüzeyi UNORM ister. 3B geçiş mevcut kodlamayı kullanır.
            // Arayüzde saydam renkleri Metal ile aynı doğrusal uzayda karıştır.
            view_formats: if cfg!(target_arch = "wasm32") && !self.format.is_srgb() {
                vec![self.format.add_srgb_suffix()]
            } else {
                vec![]
            },
        };
        surface.configure(&self.device, &config);
    }
    fn resize(&mut self, width: u32, height: u32) {
        if self.size != (width, height) {
            let reflections = self.renderer.local_reflections;
            let sky = self.dynamic_sky();
            let fog = self.volumetric_fog();
            let focus = self.depth_of_field();
            let transmission = self.transmission();
            let wind = self.wind();
            let water = self.renderer.water;
            let lake_culling = self.renderer.lake_culling;
            let plant_culling = self.renderer.plant_culling;
            let tree_batching = self.renderer.tree_batching;
            let vegetation_lod = self.vegetation_lod();
            let static_lod = self.renderer.static_lod;
            let tree_impostors = self.tree_impostors();
            let occlusion = self.occlusion();
            let frame_gen = self.frame_generation();
            let time = self.renderer.clouds.seconds;
            let profiler = self.renderer.profiler.take();
            self.renderer = Renderer::new(
                &self.device,
                width,
                height,
                self.format,
                &self.environment,
                Some(&mut self.renderer),
            );
            self.renderer.profiler = profiler;
            self.reset_gpu_profile();
            self.renderer.probe_gi = self.probe_gi;
            self.renderer.local_reflections = reflections;
            self.renderer.clouds.active = sky;
            self.renderer.fog.active = fog;
            self.renderer.depth_of_field = focus;
            self.renderer.transmission = transmission;
            self.renderer.wind = wind;
            self.renderer.water = water;
            self.renderer.lake_culling = lake_culling;
            self.renderer.plant_culling = plant_culling;
            self.renderer.tree_batching = tree_batching;
            self.renderer.vegetation_lod = vegetation_lod;
            self.renderer.static_lod = static_lod;
            self.renderer.tree_impostors = tree_impostors;
            self.renderer.occlusion = occlusion;
            #[cfg(target_os = "macos")]
            {
                self.renderer.frame_gen = frame_gen && self.renderer.frame_gen_supported;
            }
            #[cfg(not(target_os = "macos"))]
            let _ = frame_gen;
            self.renderer.clouds.seconds = time;
            self.size = (width, height);
        }
    }
    pub fn gpu_profiling_supported(&self) -> bool {
        self.device.features().contains(Features::TIMESTAMP_QUERY)
    }

    pub fn gpu_profiling(&self) -> bool {
        self.renderer.profiler.is_some()
    }

    /// Opt in to asynchronous timestamp collection. The disabled renderer
    /// has no timing buffers, extra submissions, readbacks or GPU waits.
    pub fn set_gpu_profiling(&mut self, enabled: bool) {
        if !enabled {
            self.renderer.profiler = None;
        } else if self.gpu_profiling_supported() && !self.gpu_profiling() {
            self.renderer.profiler = Some(profile::Profiler::new(&self.device, &self.queue, false));
        }
    }

    /// Diagnostic only. Extra pass boundaries isolate masked geometry and
    /// impostors but can change the cost on a tile-based GPU.
    pub fn set_gpu_profile_detail(&mut self, detail: bool) {
        if let Some(p) = &mut self.renderer.profiler
            && p.detail != detail
        {
            p.detail = detail;
            p.reset();
        }
    }

    pub fn gpu_profile(&self) -> Option<profile::Report> {
        self.renderer.profiler.as_ref()?.report()
    }

    /// Start a fresh diagnostic after enabling GPU profiling. Frame zero is
    /// the next render, irrespective of earlier loading or warmup frames.
    pub fn start_gpu_trace(&mut self) -> bool {
        let Some(profiler) = self.renderer.profiler.as_mut() else {
            return false;
        };
        profiler.start_trace(&self.device);
        true
    }

    /// Poll once without waiting or drawing. TSV header values are cumulative
    /// attempted frames, skipped frames and current pending count. Subsequent
    /// lines contain frame, span_ms, stage, window_ms, estimate_ms. Join by
    /// frame id across reads. Each completed stage is emitted only once.
    /// Drain at least every 8192 frames, then poll until pending is zero
    /// before turning off profiling. Returns None outside an active trace.
    pub fn take_gpu_trace(&mut self) -> Option<String> {
        self.renderer
            .profiler
            .as_mut()?
            .take_trace(&self.device, &self.queue)
    }

    /// Drain outstanding draws, then their query copies. Only for offscreen
    /// tests and benchmarks. Interactive rendering polls without waiting.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn finish_gpu_profile(&mut self) -> Result<(), PollError> {
        if let Some(p) = &mut self.renderer.profiler {
            for _ in 0..2 {
                self.device.poll(PollType::Wait)?;
                p.collect(&self.device, &self.queue);
            }
        }
        Ok(())
    }

    fn reset_gpu_profile(&mut self) {
        if let Some(p) = &mut self.renderer.profiler {
            p.reset();
        }
    }

    /// A/B control. Reset history so the two lighting modes never blend.
    pub fn set_probe_gi(&mut self, enabled: bool) {
        if self.probe_gi != enabled {
            self.probe_gi = enabled;
            self.renderer.probe_gi = enabled;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    pub fn probe_gi(&self) -> bool {
        self.probe_gi
    }
    /// Compare the same GI and camera with and without local specular capture.
    pub fn set_local_reflections(&mut self, enabled: bool) {
        if self.renderer.local_reflections != enabled {
            self.renderer.local_reflections = enabled;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    pub fn local_reflections(&self) -> bool {
        self.renderer.local_reflections
    }
    pub fn volumetric_fog(&self) -> bool {
        self.renderer.fog.active
    }
    pub fn set_volumetric_fog(&mut self, enabled: bool) {
        if enabled != self.volumetric_fog() {
            self.renderer.fog.active = enabled;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    pub fn transmission(&self) -> bool {
        self.renderer.transmission
    }
    /// Isolate light transmitted through a surface, keeping its other lobes intact.
    pub fn set_transmission(&mut self, enabled: bool) {
        if enabled != self.transmission() {
            self.renderer.transmission = enabled;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    pub fn depth_of_field(&self) -> bool {
        self.renderer.depth_of_field
    }
    pub fn set_depth_of_field(&mut self, enabled: bool) {
        if self.renderer.depth_of_field != enabled {
            self.renderer.depth_of_field = enabled;
            self.reset_gpu_profile();
        }
    }
    pub fn dynamic_sky(&self) -> bool {
        self.renderer.clouds.active
    }
    pub fn set_dynamic_sky(&mut self, enabled: bool) {
        if self.dynamic_sky() != enabled {
            self.renderer.clouds.active = enabled;
            self.renderer.clouds.invalid = true;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    pub fn wind(&self) -> bool {
        self.renderer.wind
    }
    pub fn set_wind(&mut self, enabled: bool) {
        if self.wind() != enabled {
            self.renderer.wind = enabled;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    /// Measure the same scene and camera with and without the lake surface.
    pub fn set_water(&mut self, enabled: bool) {
        if self.renderer.water != enabled {
            self.renderer.water = enabled;
            self.game.reset = true;
            self.sample.reset = true;
            self.reset_gpu_profile();
        }
    }
    /// Compare the mirror optimizations with the original full frame pass.
    pub fn set_lake_culling(&mut self, enabled: bool) {
        self.renderer.lake_culling = enabled;
    }

    /// Last mirror submission: triangles, plant triangles, tree roots (first
    /// part), light pixels, indexed draws and submitted part instances.
    pub fn lake_work(&self) -> [u64; 6] {
        self.renderer.lake_work
    }

    /// Cube face masks in +X,-X,+Y,-Y,+Z,-Z order: current radiance (including empty sky),
    /// redrawn surfaces, cold,
    /// moved, posed now, posed last capture, changed static input, fallback.
    /// Then input, clipped and submitted triangle counts, and refresh request.
    pub fn reflection_work(&self) -> [u64; 12] {
        self.renderer.reflection_work
    }

    /// H09 measurement builds only. Receipt status is sampled after submission.
    #[cfg(feature = "live-check")]
    pub fn probe_events(&self) -> [u32; 14] {
        let [serial, status] = self.renderer.probes.receipt();
        let [grid, changed, fixed, live, record, reuse, samples, bytes] =
            self.gi_work().map(|x| x as u32);
        let [_, faces, _, moved, ..] = self.reflection_work();
        [
            grid,
            changed,
            fixed,
            live,
            record,
            reuse,
            samples,
            bytes,
            serial,
            status,
            faces as u32,
            moved as u32,
            self.renderer.patch_work[0],
            self.renderer.patch_work[1],
        ]
    }

    /// Last probe capture: grid moved, static inputs invalidated, static and
    /// live triangles, recording, reuse, confirmed sample count and list bytes.
    pub fn gi_work(&self) -> [u64; 8] {
        self.renderer.gi_work
    }

    /// Compare the current camera and sunlight culling with the previous path.
    pub fn set_plant_culling(&mut self, enabled: bool) {
        self.renderer.plant_culling = enabled;
    }

    /// Diagnostic switch for comparing tree draws with identical visibility.
    pub fn set_tree_batching(&mut self, enabled: bool) {
        self.renderer.tree_batching = enabled;
    }

    /// Camera parts and triangles hidden behind opaque bark, then indexed
    /// vegetation draws for the eye and sunlight (excluding impostor draws).
    pub fn plant_work(&self) -> [u64; 4] {
        self.renderer.plant_work
    }

    /// Last main view's terrain triangles submitted, triangles before
    /// culling, and indexed draws. Excludes sun, reflection and GI views.
    pub fn terrain_work(&self) -> [u64; 3] {
        self.renderer.terrain_work
    }
    /// Select the resident source or the streamed form before loading the valley.
    pub fn set_streaming(&mut self, enabled: bool) {
        if self.assets.full_valley == enabled {
            self.assets.full_valley = !enabled;
            self.assets.unload_valley();
            self.game.reset = true;
        }
    }
    /// Resident, pending, near, missing, requested, uploaded, evicted, failed,
    /// asset bytes, GPU geometry bytes, wanted and peak pending.
    pub fn stream_stats(&self) -> [u32; 12] {
        self.assets.stream_stats()
    }

    /// Live instances, joint matrices, then allocated influence, palette and
    /// posed stream bytes. Excludes the base model shared with rigid rendering.
    pub fn skin_stats(&self) -> [u64; 5] {
        self.renderer.poses.stats(&self.assets)
    }

    /// Last frame's (submitted, full detail) plant triangle counts for the
    /// eye and for the three sun maps combined. Excludes cached views.
    pub fn vegetation_triangles(&self) -> [(u64, u64); 2] {
        self.renderer.vegetation_triangles
    }
    /// Comparison switch for opaque rigid parts, independent of wind and trees.
    pub fn set_static_lod(&mut self, enabled: bool) {
        if self.renderer.static_lod != enabled {
            self.renderer.static_lod = enabled;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    /// Affects only subsequent uploads. Used to isolate first-use costs.
    pub fn set_static_build(&mut self, enabled: bool) {
        self.assets.skip_static_lod = !enabled;
    }
    /// Eye, sun and mirror: submitted and original triangles, draw calls,
    /// material instances and simplified instances per view.
    pub fn static_lod_work(&self) -> [u64; 15] {
        self.renderer.static_lod_work
    }
    pub fn vegetation_lod(&self) -> bool {
        self.renderer.vegetation_lod
    }
    /// Disable to compare distant plants with the original full-detail meshes.
    pub fn set_vegetation_lod(&mut self, enabled: bool) {
        if self.vegetation_lod() != enabled {
            self.renderer.vegetation_lod = enabled;
            self.game.reset = true;
            self.sample.reset = true;
        }
    }
    /// Last camera frame's [fully replaced, transitioning] tree counts.
    pub fn impostor_counts(&self) -> [u32; 2] {
        self.renderer.impostor_counts
    }
    /// Preference retained while vegetation LOD is disabled.
    pub fn tree_impostors(&self) -> bool {
        self.renderer.tree_impostors
    }
    pub fn set_tree_impostors(&mut self, enabled: bool) {
        if self.tree_impostors() != enabled {
            self.renderer.tree_impostors = enabled;
            if self.vegetation_lod() {
                self.game.reset = true;
                self.sample.reset = true;
            }
        }
    }
    /// Last camera frame's [tested, hidden] object counts after frustum culling.
    pub fn occlusion_counts(&self) -> [u32; 2] {
        self.renderer.occlusion_counts
    }
    pub fn occlusion(&self) -> bool {
        self.renderer.occlusion
    }
    /// Occlusion only removes fully hidden draws, so toggling it keeps history.
    pub fn set_occlusion(&mut self, enabled: bool) {
        if self.renderer.occlusion != enabled {
            self.renderer.occlusion = enabled;
            self.reset_gpu_profile();
        }
    }
    /// Whether this device and OS support macOS MetalFX Frame Interpolation.
    pub fn frame_generation_supported(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.renderer.frame_gen_supported
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }
    /// Whether macOS MetalFX Frame Interpolation is currently enabled.
    pub fn frame_generation(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.renderer.frame_gen
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }
    /// Toggle macOS MetalFX Frame Interpolation (off by default).
    /// Disabling immediately releases MetalFX buffers and interpolator state.
    pub fn set_frame_generation(&mut self, enabled: bool) {
        #[cfg(target_os = "macos")]
        {
            let next = enabled && self.renderer.frame_gen_supported;
            if self.renderer.frame_gen != next {
                self.renderer.frame_gen = next;
                if !next {
                    self.renderer.clear_frame_gen();
                } else {
                    self.renderer.reset_frame_gen();
                }
                self.reset_gpu_profile();
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = enabled;
    }
    /// Drop an unpresented pair and its motion history after a pause or a cut.
    #[doc(hidden)]
    pub fn reset_frame_history(&mut self) {
        #[cfg(target_os = "macos")]
        self.renderer.reset_frame_gen();
    }
    /// True after a MetalFX interpolated frame was presented and the paired
    /// real frame is ready to be presented on the next display tick.
    pub fn has_pending_generated_frame(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            let scene = if self.show_sample {
                &self.sample
            } else {
                &self.game
            };
            !scene.reset && !scene.dirty && self.renderer.has_pending_generated_frame()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }
    /// Present the held real frame paired with the last MetalFX interpolated
    /// frame without re-running the 3D pipeline. Draws active game UI on top.
    pub fn present_pending_frame(&mut self, output: &TextureView) -> Result<bool, String> {
        #[cfg(target_os = "macos")]
        {
            if !self.has_pending_generated_frame()
                || !self
                    .renderer
                    .present_pending_frame(&self.device, &self.queue, output)
            {
                return Ok(false);
            }
            let scene = if self.show_sample {
                &mut self.sample
            } else {
                &mut self.game
            };
            self.ui.draw(
                &self.device,
                &self.queue,
                self.format,
                output,
                self.size,
                scene,
            )?;
            Ok(true)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = output;
            Ok(false)
        }
    }
    /// Shared weather clock for repeatable captures. Resizing keeps wind phase.
    pub fn set_sky_time(&mut self, seconds: f32) {
        if seconds.is_finite() && seconds >= 0. {
            self.renderer.clouds.seconds = f64::from(seconds);
            self.renderer.clouds.invalid = true;
        }
    }
    /// Only the foreground game may take the viewer's unmodified WASD keys.
    pub fn wants_movement(&self) -> bool {
        !self.show_sample && self.game.wants_movement
    }

    /// Pick against the last presented game view, before consuming a new
    /// packet or moving the camera. No per-object crossings of the JS bridge.
    pub fn pick(&self, x: f32, y: f32) -> Option<String> {
        if self.show_sample || self.game.reset {
            return None;
        }
        let aspect = self.size.0 as f32 / self.size.1 as f32;
        let hit = picking::cpu(&self.game, &self.assets, aspect, [x, y])?;
        hit.resolve(&self.game, &self.assets)
    }

    /// Shared CPU picking storage, main-view model batches and triangles.
    /// The latter two counts include transparent parts, once per batch.
    pub fn pick_stats(&self) -> [u64; 3] {
        let bytes = self
            .assets
            .meshes
            .values()
            .flatten()
            .filter_map(|mesh| mesh.pick.as_ref())
            .map(|surface| surface.bytes() as u64)
            .sum();
        let [draws, triangles] = self.renderer.pick_work;
        [bytes, draws, triangles]
    }
    pub fn toggle_model(&mut self) {
        self.set_model(!self.show_sample);
    }
    #[cfg(target_os = "macos")]
    pub fn showing_model(&self) -> bool {
        self.show_sample
    }
    /// Undo viewer orbit and zoom on the visible scene without restarting the game.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub fn reset_camera(&mut self) {
        if self.show_sample {
            self.sample.reset_camera();
        } else {
            self.game.reset_camera();
        }
        self.renderer.reset_frame_gen();
    }
    /// Interactive hosts opt in. Offscreen rendering never opens a device.
    pub fn enable_audio(&mut self) {
        self.audio.enable();
    }
    pub fn pause_audio(&mut self, paused: bool) {
        self.audio.pause(paused);
    }
    #[cfg(all(target_os = "macos", feature = "audio-check"))]
    pub fn enable_audio_check(&mut self) {
        self.audio.silent_master = true;
        self.enable_audio();
    }
    #[cfg(all(target_os = "macos", feature = "audio-check"))]
    pub fn playing_sources(&self) -> usize {
        self.audio.playing_sources()
    }
    pub fn set_model(&mut self, show: bool) {
        self.show_sample = show;
        self.game.reset = true;
        self.sample.reset = true;
    }
    pub fn render(
        &mut self,
        output: &TextureView,
        packet: &[f32],
        input: [f32; 4],
        dt: f32,
    ) -> Result<(), String> {
        self.game.apply(packet)?;
        self.render_applied(output, input, dt)
    }

    fn render_applied(
        &mut self,
        output: &TextureView,
        input: [f32; 4],
        dt: f32,
    ) -> Result<(), String> {
        #[cfg(target_arch = "wasm32")]
        let has_ui = self.ui_active();
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        let paused = scene.ui.paused;
        let dt = if paused { 0. } else { dt };
        if !paused {
            scene.update_view(input, dt);
        }
        self.renderer.render(
            &self.device,
            &self.queue,
            output,
            scene,
            &mut self.assets,
            dt,
        )?;
        #[cfg(target_arch = "wasm32")]
        let ui_view = (!self.format.is_srgb() && has_ui).then(|| {
            output.texture().create_view(&TextureViewDescriptor {
                format: Some(self.format.add_srgb_suffix()),
                ..Default::default()
            })
        });
        #[cfg(target_arch = "wasm32")]
        let (output, format) = ui_view.as_ref().map_or((output, self.format), |v| {
            (v, self.format.add_srgb_suffix())
        });
        #[cfg(not(target_arch = "wasm32"))]
        let format = self.format;
        self.ui
            .draw(&self.device, &self.queue, format, output, self.size, scene)?;
        self.audio
            .update(&mut self.game, self.show_sample || paused, dt);
        Ok(())
    }
}
