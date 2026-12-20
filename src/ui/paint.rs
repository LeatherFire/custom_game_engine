//! Oyun arayüzünü son 3B renk üzerine çizer. Taffy ve egui aynı mantıksal
//! ölçüleri kullanır. Piksele dönüşüm yalnız yazı atlası ve GPU geçişinde yapılır.
mod controls;
mod layout;
#[cfg(test)]
mod tests;

use super::{Area, State};
use egui::{ClippedPrimitive, Context, Pos2, RawInput, Rect, vec2};
use egui_wgpu_backend::{RenderPass, ScreenDescriptor};
use std::collections::HashMap;
use wgpu::{Device, Queue, TextureFormat, TextureView};

struct Frame<'a> {
    size: (u32, u32),
    scale: f32,
    state: &'a State,
    focus: Option<&'a str>,
    hover: Option<&'a str>,
    scroll: &'a HashMap<String, f32>,
}

impl Frame<'_> {
    fn input(&self) -> RawInput {
        let scale = self.scale;
        let points = vec2(self.size.0 as f32, self.size.1 as f32) / scale;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, points)),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(scale);
        input
    }
}

// Sabit bir ekranda Taffy, font ölçümü, üçgenleme ve GPU tamponu yazımı yok.
struct Cache {
    size: (u32, u32),
    scale: f32,
    revision: u64,
    focus: Option<String>,
    hover: Option<String>,
    scroll: HashMap<String, f32>,
    jobs: Vec<ClippedPrimitive>,
}

impl Cache {
    fn matches(&self, frame: &Frame<'_>) -> bool {
        self.size == frame.size
            && self.scale == frame.scale
            && self.revision == frame.state.revision
            && self.focus.as_deref() == frame.focus
            && self.hover.as_deref() == frame.hover
            && &self.scroll == frame.scroll
    }
}

pub(super) struct Painter {
    context: Context,
    pass: RenderPass,
    cache: Option<Cache>,
}

impl Painter {
    pub(super) fn new(device: &Device, format: TextureFormat) -> Self {
        Self {
            context: Context::default(),
            pass: RenderPass::new(device, format, 1),
            cache: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(
        &mut self,
        device: &Device,
        queue: &Queue,
        output: &TextureView,
        size: (u32, u32),
        scale: f32,
        state: &State,
        focus: Option<&str>,
        hover: Option<&str>,
        scroll: &HashMap<String, f32>,
    ) -> Result<Option<Vec<Area>>, String> {
        let frame = Frame {
            size,
            scale,
            state,
            focus,
            hover,
            scroll,
        };
        let screen = ScreenDescriptor {
            physical_width: size.0,
            physical_height: size.1,
            scale_factor: scale,
        };
        let mut free = None;
        let mut changed = None;
        if !self
            .cache
            .as_ref()
            .is_some_and(|cache| cache.matches(&frame))
        {
            let mut areas = Ok(Vec::new());
            let ui = self.context.run(frame.input(), |ctx| {
                areas = layout::paint(ctx, &frame);
            });
            changed = Some(areas.map_err(|e| e.to_string())?);
            let jobs = self.context.tessellate(ui.shapes, ui.pixels_per_point);
            self.pass
                .add_textures(device, queue, &ui.textures_delta)
                .map_err(|e| e.to_string())?;
            self.pass.update_buffers(device, queue, &jobs, &screen);
            if !ui.textures_delta.free.is_empty() {
                free = Some(ui.textures_delta);
            }
            self.cache = Some(Cache {
                size,
                scale,
                revision: state.revision,
                focus: focus.map(str::to_owned),
                hover: hover.map(str::to_owned),
                scroll: scroll.clone(),
                jobs,
            });
        }

        let cache = self.cache.as_ref().unwrap();
        if !cache.jobs.is_empty() {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Luma oyun arayüzü"),
            });
            {
                #[cfg(all(test, target_os = "macos"))]
                let timer = super::measure::timer();
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Luma oyun arayüzü"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: output,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    #[cfg(all(test, target_os = "macos"))]
                    timestamp_writes: timer.as_ref().map(|query_set| {
                        wgpu::RenderPassTimestampWrites {
                            query_set,
                            beginning_of_pass_write_index: Some(0),
                            end_of_pass_write_index: Some(1),
                        }
                    }),
                    ..Default::default()
                });
                self.pass
                    .execute_with_renderpass(&mut pass, &cache.jobs, &screen)
                    .map_err(|e| e.to_string())?;
            }
            queue.submit([encoder.finish()]);
        }
        if let Some(delta) = free {
            self.cache = None;
            self.pass
                .remove_textures(delta)
                .map_err(|e| e.to_string())?;
        }
        Ok(changed)
    }
}
