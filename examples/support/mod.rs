//! Shared offscreen Metal target for the surface regression checks.
use luma_engine::Engine;
use std::sync::mpsc;
use wgpu::*;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub type Record = [f32; 16];

pub struct Capture {
    pub engine: Engine,
    output: Texture,
    pub(super) view: TextureView,
    staging: Buffer,
}
impl Capture {
    pub fn new(width: u32, height: u32) -> Result<Self> {
        assert!((4 * width).is_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT));
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::METAL,
            ..Default::default()
        });
        let engine = pollster::block_on(Engine::new(&instance, None, width, height))?;
        let output = engine.device.create_texture(&TextureDescriptor {
            label: Some("Regression"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            dimension: TextureDimension::D2,
            format: engine.format,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let staging = engine.device.create_buffer(&BufferDescriptor {
            label: Some("Regression readback"),
            size: u64::from(width * height * 4),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let view = output.create_view(&Default::default());

        Ok(Self {
            engine,
            output,
            view,
            staging,
        })
    }

    pub fn tick(&mut self, packet: &[f32]) -> Result<()> {
        self.tick_with_input(packet, [0.; 4])
    }

    pub fn tick_with_input(&mut self, packet: &[f32], input: [f32; 4]) -> Result<()> {
        self.engine.render(&self.view, packet, input, 1. / 60.)?;
        Ok(())
    }

    pub fn settle(&mut self, packet: &[f32]) -> Result<()> {
        self.tick(packet)?;
        for _ in 1..32 {
            self.tick(&[])?;
        }
        Ok(())
    }

    pub fn read(&self) -> Result<Vec<u8>> {
        let Self {
            engine,
            output,
            staging,
            ..
        } = self;
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: staging,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(output.width() * 4),
                    ..Default::default()
                },
            },
            output.size(),
        );
        engine.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        engine.device.poll(PollType::Wait)?;
        rx.recv()??;
        let pixels = slice.get_mapped_range().to_vec();
        staging.unmap();
        Ok(pixels)
    }
}
