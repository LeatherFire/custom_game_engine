//! Luma — one raster renderer for Metal and WebGPU.
mod assets;
mod clouds;
mod environment;
mod fog;
mod lod;
mod mesh;
mod mips;
mod pipeline;
mod probes;
mod reflections;
mod renderer;
mod scene;
mod screen;
#[cfg(target_os = "macos")]
pub mod script;
mod vertices;
#[cfg(target_arch = "wasm32")]
mod web;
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
    game: Scene,
    sample: Scene,
    show_sample: bool,
    probe_gi: bool,
}
impl Engine {
    pub async fn new(
        instance: &Instance,
        surface: Option<&Surface<'_>>,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: surface,
                power_preference: PowerPreference::HighPerformance,
                force_fallback_adapter: false,
            })
            .await
            .map_err(|e| format!("GPU unavailable: {e}"))?;
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!(
            "Luma | {:?} | {} | {width}×{height}",
            adapter.get_info().backend,
            adapter.get_info().name
        );
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("Luma"),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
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
        let mut renderer = Renderer::new(&device, width, height, format, &environment);
        renderer.strict_assets = surface.is_none();
        let mut engine = Self {
            device,
            queue,
            format,
            size: (width, height),
            renderer,
            environment,
            assets: Default::default(),
            game: Scene::default(),
            sample: Scene::sample(),
            show_sample: false,
            probe_gi: true,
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
        let config = SurfaceConfiguration {
            width,
            height,
            format: self.format,
            usage: TextureUsages::RENDER_ATTACHMENT,
            present_mode: PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: CompositeAlphaMode::Auto,
            view_formats: vec![],
        };
        surface.configure(&self.device, &config);
        if self.size != (width, height) {
            let reflections = self.renderer.local_reflections;
            let sky = self.dynamic_sky();
            let fog = self.volumetric_fog();
            let focus = self.depth_of_field();
            let transmission = self.transmission();
            let wind = self.wind();
            let vegetation_lod = self.vegetation_lod();
            let tree_impostors = self.tree_impostors();
            let occlusion = self.occlusion();
            let time = self.renderer.clouds.seconds;
            self.renderer =
                Renderer::new(&self.device, width, height, self.format, &self.environment);
            self.renderer.probe_gi = self.probe_gi;
            self.renderer.local_reflections = reflections;
            self.renderer.clouds.active = sky;
            self.renderer.fog.active = fog;
            self.renderer.depth_of_field = focus;
            self.renderer.transmission = transmission;
            self.renderer.wind = wind;
            self.renderer.vegetation_lod = vegetation_lod;
            self.renderer.tree_impostors = tree_impostors;
            self.renderer.occlusion = occlusion;
            self.renderer.clouds.seconds = time;
            self.size = (width, height);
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
        self.renderer.depth_of_field = enabled;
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
    /// Last frame's (submitted, full detail) plant triangle counts for the
    /// eye and for the three sun maps combined. Excludes cached views.
    pub fn vegetation_triangles(&self) -> [(u64, u64); 2] {
        self.renderer.vegetation_triangles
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
        self.renderer.occlusion = enabled;
    }
    /// Shared weather clock for repeatable captures. Resizing keeps wind phase.
    pub fn set_sky_time(&mut self, seconds: f32) {
        if seconds.is_finite() && seconds >= 0. {
            self.renderer.clouds.seconds = f64::from(seconds);
            self.renderer.clouds.invalid = true;
        }
    }
    pub fn toggle_model(&mut self) {
        self.set_model(!self.show_sample);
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
        let scene = if self.show_sample {
            &mut self.sample
        } else {
            &mut self.game
        };
        scene.camera.orbit(input);
        self.renderer.render(
            &self.device,
            &self.queue,
            output,
            scene,
            &mut self.assets,
            dt,
        )
    }
}
