use crate::Engine;
use std::{collections::HashSet, fmt::Write};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::*;

#[wasm_bindgen]
pub fn validate_reload(packet: &[f32]) -> Result<(), JsValue> {
    crate::scene::Scene::validate_reload(packet).map_err(Into::into)
}

#[wasm_bindgen]
pub struct WebEngine {
    engine: Engine,
    player: Option<crate::Player>,
    canvas: HtmlCanvasElement,
    surface: Surface<'static>,
    pending: HashSet<String>,
}

/// Rust oyunu ve motor tek WASM modülünde kalır. Tarayıcı yalnız girdi,
/// yüzey, ses ve dosya yaşam döngüsünü yönetir.
pub async fn create_game(
    canvas: HtmlCanvasElement,
    game: impl crate::game::Game + 'static,
) -> Result<WebEngine, JsValue> {
    let mut host = create_engine(canvas).await?;
    host.player = Some(crate::Player::new(game));
    Ok(host)
}
#[wasm_bindgen]
pub async fn create_engine(canvas: HtmlCanvasElement) -> Result<WebEngine, JsValue> {
    console_error_panic_hook::set_once();
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::BROWSER_WEBGPU,
        ..Default::default()
    });
    let surface = instance
        .create_surface(SurfaceTarget::Canvas(canvas.clone()))
        .map_err(|e| e.to_string())?;
    let engine = Engine::new(&instance, Some(&surface), canvas.width(), canvas.height()).await?;
    Ok(WebEngine {
        engine,
        player: None,
        canvas,
        surface,
        pending: HashSet::new(),
    })
}
#[wasm_bindgen]
impl WebEngine {
    pub fn bind_input(&mut self, data: &str) -> Result<(), JsValue> {
        let bindings = serde_json::from_str(data).map_err(|e| e.to_string())?;
        self.engine.set_bindings(bindings)?;
        Ok(())
    }
    pub fn action_key(&mut self, code: &str, down: bool) -> bool {
        self.engine.action_key(code, down)
    }
    pub fn reset_actions(&mut self) {
        self.engine.clear_actions();
    }
    pub fn gamepad(&mut self, values: &[f32]) {
        self.engine.action_gamepad(values);
    }
    pub fn binding_update(&self) -> Option<String> {
        self.engine.actions.binding_update()
    }
    pub fn action_frame(&self) -> Option<String> {
        self.engine.actions.packet()
    }
    pub fn set_probe_gi(&mut self, enabled: bool) {
        self.engine.set_probe_gi(enabled);
    }
    pub fn set_local_reflections(&mut self, enabled: bool) {
        self.engine.set_local_reflections(enabled);
    }
    pub fn set_dynamic_sky(&mut self, enabled: bool) {
        self.engine.set_dynamic_sky(enabled);
    }
    pub fn wants_movement(&self) -> bool {
        self.engine.wants_movement()
    }
    pub fn character_frame(&self) -> Option<String> {
        self.engine.character_frame()
    }
    pub fn take_checkpoint(&mut self) -> Option<String> {
        self.engine.game.checkpoint.take()
    }
    pub fn ui_active(&self) -> bool {
        self.engine.ui_active()
    }
    pub fn ui_modal(&self) -> bool {
        self.engine.ui_modal()
    }
    pub fn ui_paused(&self) -> bool {
        self.engine.ui_paused()
    }
    pub fn ui_scale(&mut self, scale: f32) {
        self.engine.ui_scale(scale);
    }
    pub fn ui_pointer(&mut self, event: &str, x: f32, y: f32, delta: f32) -> bool {
        self.engine.ui_pointer(event, x, y, delta)
    }
    pub fn ui_key(&mut self, code: &str, shift: bool) -> bool {
        self.engine.ui_key(code, shift)
    }
    // Rust oyununda eylemler Player tarafından doğrudan alınır.
    pub fn ui_events(&mut self) -> Option<String> {
        if self.player.is_some() {
            return None;
        }
        self.engine.ui_events()
    }
    pub fn pick(&self, x: f32, y: f32) -> Option<String> {
        self.engine.pick(x, y)
    }
    pub fn set_wind(&mut self, enabled: bool) {
        self.engine.set_wind(enabled);
    }
    pub fn set_water(&mut self, enabled: bool) {
        self.engine.set_water(enabled);
    }
    pub fn set_static_lod(&mut self, enabled: bool) {
        self.engine.set_static_lod(enabled);
    }
    pub fn set_static_build(&mut self, enabled: bool) {
        self.engine.set_static_build(enabled);
    }
    pub fn static_lod_work(&self) -> Vec<f64> {
        self.engine
            .static_lod_work()
            .into_iter()
            .map(|n| n as f64)
            .collect()
    }
    pub fn set_vegetation_lod(&mut self, enabled: bool) {
        self.engine.set_vegetation_lod(enabled);
    }
    pub fn set_tree_impostors(&mut self, enabled: bool) {
        self.engine.set_tree_impostors(enabled);
    }
    pub fn set_occlusion(&mut self, enabled: bool) {
        self.engine.set_occlusion(enabled);
    }
    pub fn occluded_objects(&self) -> u32 {
        self.engine.occlusion_counts()[1]
    }
    pub fn set_gpu_profiling(&mut self, enabled: bool, detail: bool) -> bool {
        self.engine.set_gpu_profiling(enabled);
        if enabled {
            self.engine.set_gpu_profile_detail(detail);
        }
        self.engine.gpu_profiling_supported()
    }
    pub fn start_gpu_trace(&mut self) -> bool {
        self.engine.start_gpu_trace()
    }
    pub fn take_gpu_trace(&mut self) -> Option<String> {
        self.engine.take_gpu_trace()
    }

    // One read for the entire HUD. Labels come from the engine's fixed
    // stage names. The first line holds sample count and GPU span in ms.
    pub fn gpu_profile(&self) -> Option<String> {
        let report = self.engine.gpu_profile()?;
        let mut text = format!("{}\t{:.4}", report.frames, report.span_ms);
        for row in report.rows.iter().take(8) {
            write!(text, "\n{}\t{:.4}\t{}", row.label, row.mean_ms, row.active).ok()?;
        }
        Some(text)
    }

    // Offscreen diagnostics only. The browser waits for the queue between
    // calls, allowing the last timestamp copies to finish without injecting
    // extra frames into the orbit or affecting the live eight-row HUD.
    pub fn benchmark_profile(&mut self) -> Option<String> {
        let profiler = self.engine.renderer.profiler.as_mut()?;
        profiler.collect(&self.engine.device, &self.engine.queue);
        let report = profiler.report()?;
        let mut text = format!(
            "{}\t{}\t{:.6}\t{:.6}",
            report.frames, report.skipped, report.span_ms, report.p95_ms
        );
        for row in report.rows {
            write!(
                text,
                "\n{}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{}",
                row.label, row.mean_ms, row.active_ms, row.p95_ms, row.window_ms, row.active
            )
            .ok()?;
        }
        Some(text)
    }
    pub fn set_sky_time(&mut self, seconds: f32) {
        self.engine.set_sky_time(seconds);
    }
    pub fn set_volumetric_fog(&mut self, enabled: bool) {
        self.engine.set_volumetric_fog(enabled);
    }
    pub fn set_depth_of_field(&mut self, enabled: bool) {
        self.engine.set_depth_of_field(enabled);
    }
    pub fn set_transmission(&mut self, enabled: bool) {
        self.engine.set_transmission(enabled);
    }
    pub fn toggle_model(&mut self) {
        self.engine.toggle_model();
    }
    pub fn set_model(&mut self, show: bool) {
        self.engine.set_model(show);
    }
    pub fn set_streaming(&mut self, enabled: bool) {
        self.engine.set_streaming(enabled);
    }
    #[cfg(feature = "live-check")]
    pub fn probe_events(&self) -> Vec<u32> {
        self.engine.probe_events().to_vec()
    }
    pub fn stream_stats(&self) -> Vec<u32> {
        self.engine.stream_stats().to_vec()
    }
    pub fn skin_stats(&self) -> Vec<f64> {
        self.engine.skin_stats().map(|v| v as f64).to_vec()
    }
    pub fn next_region(&mut self) -> String {
        self.engine
            .assets
            .regions()
            .map_or_else(String::new, |s| s.next_region())
    }
    pub fn provide_region(&mut self, path: &str, bytes: Vec<u8>) {
        if let Some(regions) = self.engine.assets.regions() {
            regions.provide_region(path, bytes);
        }
    }
    pub fn enable_audio(&mut self) {
        self.engine.enable_audio();
    }
    pub fn pause_audio(&mut self, paused: bool) {
        self.engine.pause_audio(paused);
    }
    pub fn suspend_audio(&mut self) {
        self.engine.audio.suspend();
    }
    pub fn next_sound(&mut self) -> Option<String> {
        self.engine.audio.next()
    }
    pub fn sound_generation(&self) -> u64 {
        self.engine.game.audio_generation
    }
    pub fn provide_sound(&mut self, generation: u64, path: &str, bytes: &[u8]) {
        self.engine.audio.provide(generation, path, bytes);
    }
    pub fn model_report(&self, path: &str) -> Option<String> {
        self.engine.model_report(path)
    }
    #[cfg(feature = "diagnostics")]
    pub fn diagnostic_begin(&mut self) {
        self.pending.clear();
        self.engine.diagnostic_begin();
    }
    /// Apply a game packet once. Empty packets discover the next round of
    /// external files without advancing physics, animation or TAA.
    #[cfg(feature = "diagnostics")]
    pub fn diagnostic_stage(&mut self, packet: &[f32]) -> Result<(), JsValue> {
        if !packet.is_empty() {
            self.engine.game.apply(packet)?;
        }
        for (_, object) in self.engine.game.world.query_mut::<&crate::scene::Object>() {
            self.engine.assets.diagnostic_queue(&object.shape);
        }
        Ok(())
    }
    #[cfg(feature = "diagnostics")]
    pub fn diagnostic_inventory(&self) -> String {
        self.engine.diagnostic_inventory()
    }
    /// HTTP hatası boş ama başarılı bir dosyadan farklıdır.
    pub fn asset_failed(&mut self, path: String) {
        if path == crate::stream::BASE {
            self.provide_asset(path, Vec::new());
        } else if self.pending.remove(&path) {
            self.engine.assets.files.remove(&path);
            self.engine.assets.missing.insert(path);
        }
    }
    pub fn next_asset(&mut self) -> String {
        while let Some(path) = self.engine.assets.requests.pop() {
            if self.pending.insert(path.clone()) {
                return path;
            }
        }
        String::new()
    }
    /// Capture harness: supply the same assets as Metal before the first
    /// tick, without adding a hidden frame of simulation and TAA history.
    pub fn preload_asset(&mut self, path: String, bytes: Vec<u8>) {
        if path.starts_with("assets/") && !path.contains("..") {
            self.engine.assets.files.insert(path, bytes);
        }
    }
    pub fn provide_asset(&mut self, path: String, bytes: Vec<u8>) {
        self.pending.remove(&path);
        self.engine.assets.missing.remove(&path);
        // An earlier scene may still have a response in flight. Only retain
        // a nature model for a scene that still references it.
        if path == crate::stream::BASE && !self.engine.assets.valley_active {
            return;
        }
        if path.starts_with("assets/nature/") && path.ends_with(".glb") {
            let shape = crate::scene::Shape::Model(path.clone());
            if !self
                .engine
                .game
                .world
                .query_mut::<&crate::scene::Object>()
                .into_iter()
                .any(|(_, o)| o.shape == shape)
            {
                return;
            }
        }
        self.engine.assets.files.insert(path, bytes);
    }
    pub fn tick(
        &mut self,
        packet: &[f32],
        x: f32,
        y: f32,
        z: f32,
        key: f32,
        dt: f32,
    ) -> Result<(), JsValue> {
        if self.player.is_some() {
            return Err("Rust oyununda TypeScript paketi kabul edilmiyor".into());
        }
        let frame = self.acquire()?;
        self.engine.render(
            &frame.texture.create_view(&Default::default()),
            packet,
            [x, y, z, key],
            dt,
        )?;
        frame.present();
        Ok(())
    }

    pub fn register_scene(&mut self, name: &str, text: &str) -> Result<(), JsValue> {
        self.player
            .as_mut()
            .ok_or("Rust player required")?
            .register_scene(name, text)
            .map_err(Into::into)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick_rust(
        &mut self,
        dt: f32,
        x: f32,
        y: f32,
        zoom: f32,
        axis: f32,
        keys: f32,
        px: f32,
        py: f32,
        flags: f32,
    ) -> Result<(), JsValue> {
        let frame = self.acquire()?;
        let player = self.player.as_mut().ok_or("Rust oyunu bağlı değil")?;
        player.render(
            &mut self.engine,
            &frame.texture.create_view(&Default::default()),
            [x, y, zoom, axis],
            [keys, px, py, flags],
            dt,
        )?;
        frame.present();
        Ok(())
    }

    #[cfg(feature = "live-check")]
    pub fn game_snapshot(&self) -> Vec<f64> {
        let world = self.engine.world();
        let mut result = vec![world.sound_events() as f64];
        world.for_each(|id, p| result.extend([id.get() as f64, p[0], p[1], p[2]]));
        result
    }
}

impl WebEngine {
    fn acquire(&mut self) -> Result<SurfaceTexture, JsValue> {
        let (w, h) = (self.canvas.width(), self.canvas.height());
        if self.engine.size != (w, h) {
            self.engine.configure(&self.surface, w, h);
        }
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(SurfaceError::Outdated | SurfaceError::Lost) => {
                self.engine.configure(&self.surface, w, h);
                self.surface
                    .get_current_texture()
                    .map_err(|e| e.to_string())?
            }
            Err(e) => return Err(e.to_string().into()),
        };
        Ok(frame)
    }
}
