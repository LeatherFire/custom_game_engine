//! Cache bounds for the retained fourth (ambient) depth layer. Validity is
//! tied to that layer, independent of the eye, the sun and screen history.
use crate::{
    pipeline::{MAP_SIZE, bind},
    profile::{Stage, Timings},
};
use wgpu::*;

const TILES: u32 = MAP_SIZE / 32;
const _: () = assert!(MAP_SIZE == 2048); // matches ambient_bounds.wgsl

pub(super) struct Bounds {
    pub ranges: Buffer,
    reduce: ComputePipeline,
    expand: ComputePipeline,
    cells: BindGroup,
    masks: BindGroup,
    ready: bool,
}

impl Bounds {
    pub fn new(device: &Device, depth: &TextureView) -> Self {
        let create = |stride, usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some("Ambient depth bounds"),
                size: u64::from(TILES * TILES) * stride,
                usage: BufferUsages::STORAGE | usage,
                mapped_at_creation: false,
            })
        };
        let tiles = create(8, BufferUsages::empty());
        let copies = if cfg!(test) {
            BufferUsages::COPY_SRC
        } else {
            BufferUsages::empty()
        };
        let ranges = create(16, BufferUsages::COPY_DST | copies);
        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Ambient depth bounds"),
            source: ShaderSource::Wgsl(include_str!("../shaders/ambient_bounds.wgsl").into()),
        });
        let pipeline = |entry| {
            device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some(entry),
                layout: None,
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let reduce = pipeline("reduce_depth");
        let expand = pipeline("expand_bounds");
        let cells = bind(
            device,
            &reduce.get_bind_group_layout(0),
            &[
                tiles.as_entire_binding(),
                BindingResource::TextureView(depth),
            ],
        );
        let masks = bind(
            device,
            &expand.get_bind_group_layout(0),
            &[tiles.as_entire_binding(), ranges.as_entire_binding()],
        );
        Self {
            reduce,
            expand,
            cells,
            masks,
            ranges,
            ready: false,
        }
    }

    pub fn update(&mut self, encoder: &mut CommandEncoder, timings: &mut Timings, retained: bool) {
        // An all-zero entry requests the original filter for every receiver.
        // Never build on first use or while geometry changes on every frame.
        if !retained {
            if self.ready {
                encoder.clear_buffer(&self.ranges, 0, None);
                self.ready = false;
            }
            return;
        }
        if self.ready {
            return;
        }
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Cache ambient coverage"),
            timestamp_writes: timings.compute(Stage::Overhead),
        });
        pass.set_pipeline(&self.reduce);
        pass.set_bind_group(0, &self.cells, &[]);
        pass.dispatch_workgroups(TILES, TILES, 1);
        pass.set_pipeline(&self.expand);
        pass.set_bind_group(0, &self.masks, &[]);
        pass.dispatch_workgroups(TILES / 8, TILES / 8, 1);
        self.ready = true;
    }
}
