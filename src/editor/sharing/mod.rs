//! AI03. The browser, player and command-line diagnostic worker do not link this module.
mod channel;
mod dialog;
#[cfg(luma_editor_check)]
mod live_check;
use super::{Editor, panel::Panel};
use crate::native::Presentation;
use channel::{ReadRequest, Session};
use image::{ImageEncoder, RgbaImage};
use luma_engine::{Engine, editor_scene::revision, script::Script};
use serde_json::{Value, json};

#[derive(Default)]
pub(super) struct Share {
    pub open: bool,
    session: Option<Session>,
    allow_images: bool,
    note: Option<String>,
    held: Option<(ReadRequest, Frame)>,
}
impl Share {
    pub fn active(&self) -> bool {
        self.session.is_some()
    }
    pub fn stop(&mut self) {
        self.session = None;
        self.held = None;
        self.note = None;
        self.allow_images = false;
    }
}

pub(crate) struct Rendered<'a> {
    pub engine: &'a Engine,
    pub script: &'a Script,
    pub error: Option<&'a str>,
    pub viewport: [u32; 4],
    pub update_interval: f32,
    pub cpu_ms: f64,
    pub kind: Presentation,
}
impl Editor {
    pub fn share_images(&self) -> bool {
        self.gui
            .panel
            .share
            .session
            .as_ref()
            .is_some_and(|s| s.images)
    }
    pub fn share_render(&mut self, output: &wgpu::Texture, render: Rendered<'_>) {
        self.gui.panel.share_frame(output, render, self.paused());
    }
    pub fn share_held(&mut self, engine: &Engine, output: &wgpu::Texture, viewport: [u32; 4]) {
        if let Some((request, frame)) = self.gui.panel.share.held.take()
            && frame.viewport == viewport
        {
            frame.finish(request, engine, output)
        }
    }
}

struct Frame {
    sequence: u64,
    viewport: [u32; 4],
    inventory: Value,
    selection: Value,
    source: String,
    rejected: Option<(String, String)>,
    error: Option<String>,
    cpu_ms: f64,
    interval: f32,
    editing: bool,
    paused: bool,
    dirty: bool,
    pixels: Option<RgbaImage>,
}
impl Panel {
    fn share_frame(&mut self, output: &wgpu::Texture, r: Rendered<'_>, paused: bool) {
        if self
            .level
            .as_deref()
            .is_some_and(|l| l.distributing() || l.isolated() || l.filter_counts().0 != 0)
        {
            return;
        }
        let Some(session) = &self.share.session else {
            return;
        };
        let scene = if self.level.is_some() {
            "project"
        } else if r.engine.showing_model() {
            "lantern"
        } else {
            crate::native::SCENES[r.script.slot() as usize]
        };
        if session.scene != scene {
            self.share.stop();
            return;
        }
        // A resize may discard a pending real frame. Never pair its inventory
        // with the next surface texture.
        self.share.held = None;
        let Some((sequence, request)) = session.next_frame() else {
            return;
        };
        let (inventory, selection) = self.inspector.shared_view(r.engine);
        let frame = Frame {
            sequence,
            viewport: r.viewport,
            inventory,
            selection,
            source: self
                .level
                .as_ref()
                .map_or_else(|| r.script.editor_revision.clone(), |l| l.revision.clone()),
            rejected: if self.level.is_some() {
                None
            } else {
                r.script.editor_rejected.clone()
            },
            error: r.error.map(str::to_string),
            cpu_ms: r.cpu_ms,
            interval: r.update_interval,
            editing: self.tools.editing,
            paused,
            dirty: self
                .level
                .as_ref()
                .map_or_else(|| self.tools.doc.dirty(), |s| s.dirty()),
            pixels: None,
        };
        // With MetalFX, the interpolated drawable is not the real frame.
        if r.kind == Presentation::Interpolated && request.image {
            self.share.held = Some((request, frame));
        } else {
            frame.finish(request, r.engine, output);
        }
    }
}

impl Frame {
    fn finish(mut self, request: ReadRequest, engine: &Engine, output: &wgpu::Texture) {
        if request.image {
            self.pixels = read_view(engine, output, self.viewport);
            if self.pixels.is_none() {
                request.send(None);
                return;
            }
        }
        request.send(Some(self));
    }

    /// Validation summaries, SHA-256 and PNG encoding run off the render thread.
    fn encode(self, data: &mut Value, session: &str) -> Option<Vec<u8>> {
        let mut issues = vec![];
        if let Some((_, error)) = &self.rejected {
            issues.push(json!({"severity":"error","code":"RELOAD","message":error}));
        }
        if let Some(error) = &self.error {
            issues.push(json!({"severity":"error","code":"SCRIPT","message":error}));
        }
        let stale = !issues.is_empty();
        for model in self.inventory["models"].as_array()? {
            if let Some(list) = model["report"]["issues"].as_array() {
                for issue in list {
                    let mut value = issue.clone();
                    value["path"] = model["path"].clone();
                    value["objectIds"] = model["objectIds"].clone();
                    issues.push(value);
                }
            }
            if model["loaded"] == false && model["report"]["status"] != "error" {
                issues.push(json!({"severity":"error","code":"MODEL_PENDING","path":model["path"],"objectIds":model["objectIds"]}));
            }
        }
        for obj in self.inventory["objects"].as_array()? {
            if let Some(error) = obj["animationError"].as_str() {
                issues.push(json!({"severity":"error","code":"ANIMATION_CLIP","message":error,"objectIds":[obj["id"]]}));
            }
        }
        if let Some(lights) = self.inventory["lights"].as_array() {
            let excluded: Vec<_> = lights
                .iter()
                .filter(|l| {
                    l["active"] == false && l["intensity"].as_f64().unwrap_or_default() > 0.
                })
                .map(|l| &l["id"])
                .collect();
            if !excluded.is_empty() {
                issues.push(
                    json!({"severity":"warning","code":"LOCAL_LIGHT_LIMIT","lightIds":excluded}),
                )
            }
            let missing: Vec<_> = lights
                .iter()
                .filter(|l| l["active"] == true && l["shadow"] == true && l["shadowFaces"] == 0)
                .map(|l| &l["id"])
                .collect();
            if !missing.is_empty() {
                issues.push(
                    json!({"severity":"warning","code":"LOCAL_SHADOW_LIMIT","lightIds":missing}),
                )
            }
        }
        let status = if stale {
            "error"
        } else if issues.iter().any(|i| i["severity"] == "error") {
            "partial"
        } else if issues.is_empty() {
            "ok"
        } else {
            "warning"
        };
        let id = format!("{session}/metal/{}", self.sequence);
        let hash =
            revision(&serde_json::to_vec(&(&self.source, &data["scene"], &self.inventory)).ok()?);
        let attempted = self
            .rejected
            .map(|item| item.0)
            .unwrap_or_else(|| self.source.clone());
        data["sequence"] = self.sequence.into();
        data["typeHash"] = revision(include_bytes!("../../../ts/engine.ts")).into();
        data["issues"] = issues.into();
        data["status"] = status.into();
        data["stale"] = stale.into();
        data["attempt"] = json!({"sourceSha256":attempted,"frameId":(!stale).then_some(&id)});
        data["frame"] = json!({"id":id,"revision":hash,"sourceSha256":self.source,
            "frameMs":self.cpu_ms,"measurement":"CPU from surface acquisition to real scene submission, excluding panel, MCP and GPU completion",
            "updateIntervalMs":self.interval as f64*1000.,"selection":self.selection,
            "editing":self.editing,"paused":self.paused,"dirty":self.dirty,
            "viewport":[self.viewport[2],self.viewport[3]]});
        data["frame"]["inventory"] = self.inventory;
        let mut bytes = Vec::new();
        if let Some(pixels) = self.pixels {
            let image = if pixels.width() > 1440 || pixels.height() > 1080 {
                image::DynamicImage::ImageRgba8(pixels)
                    .thumbnail(1440, 1080)
                    .into_rgba8()
            } else {
                pixels
            };
            image::codecs::png::PngEncoder::new(&mut bytes)
                .write_image(
                    image.as_raw(),
                    image.width(),
                    image.height(),
                    image::ExtendedColorType::Rgba8,
                )
                .ok()?;
            data["frame"]["sha256"] = revision(&bytes).into();
        }
        Some(bytes)
    }
}

// Read the scene rectangle before egui. No panel, system window or desktop pixels.
fn read_view(engine: &Engine, output: &wgpu::Texture, [x, y, w, h]: [u32; 4]) -> Option<RgbaImage> {
    use wgpu::*;
    if w == 0
        || h == 0
        || x.checked_add(w)? > output.width()
        || y.checked_add(h)? > output.height()
        || u64::from(w) * u64::from(h) > 16_777_216
        || !output.usage().contains(TextureUsages::COPY_SRC)
    {
        return None;
    }
    let bgra = match output.format() {
        TextureFormat::Bgra8UnormSrgb | TextureFormat::Bgra8Unorm => true,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm => false,
        _ => return None,
    };
    let stride = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = engine.device.create_buffer(&BufferDescriptor {
        label: Some("Luma viewport capture"),
        size: stride as u64 * h as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = engine.device.create_command_encoder(&Default::default());
    let mut src = output.as_image_copy();
    src.origin = Origin3d { x, y, z: 0 };
    encoder.copy_texture_to_buffer(
        src,
        TexelCopyBufferInfo {
            buffer: &buffer,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    let index = engine.queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    let slice = buffer.slice(..);
    slice.map_async(MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    engine
        .device
        .poll(PollType::WaitForSubmissionIndex(index))
        .ok()?;
    rx.recv().ok()?.ok()?;
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for row in slice.get_mapped_range().chunks_exact(stride as usize) {
        pixels.extend_from_slice(&row[..(w * 4) as usize]);
    }
    buffer.unmap();
    if bgra {
        for p in pixels.chunks_exact_mut(4) {
            p.swap(0, 2)
        }
    }
    RgbaImage::from_raw(w, h, pixels)
}
