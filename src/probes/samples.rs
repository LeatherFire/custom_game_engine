//! Retain projection hits only on dense, stationary geometry. The raster pass
//! still lights every hit. A tiny asynchronous receipt lets us reuse a list
//! only after the GPU has confirmed that it contains every candidate.
use crate::pipeline::{bind, layout};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};
use wgpu::*;

// 8-byte header, then 52 bytes per StoredSample (probe_lighting.wgsl).
const HEADER: u64 = 8;
const STRIDE: u64 = 52;
const MIN_TRIANGLES: u64 = 250_000;
const MAX_SAMPLES: u32 = ((64 * 1024 * 1024 - HEADER) / STRIDE) as u32;
const PENDING: u32 = u32::MAX;

#[derive(Default)]
enum State {
    #[default]
    Empty,
    Tracking {
        group: BindGroup,
        count: Arc<AtomicU32>,
    },
    Bypass,
}

pub(super) struct Samples {
    pub layout: BindGroupLayout,
    state: State,
    stable_frames: u32,
}

fn storage(device: &Device, layout: &BindGroupLayout, capacity: u32) -> (Buffer, BindGroup) {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("GI projection hits"),
        size: HEADER + STRIDE * u64::from(capacity),
        usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let group = bind(device, layout, &[buffer.as_entire_binding()]);
    (buffer, group)
}

impl Samples {
    pub fn new(device: &Device) -> Self {
        let layout = layout(
            device,
            "GI sample list",
            &[(
                ShaderStages::FRAGMENT | ShaderStages::COMPUTE,
                BindingType::Buffer {
                    ty: BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            )],
        );
        Self {
            layout,
            state: State::Empty,
            stable_frames: 0,
        }
    }

    pub fn begin_frame(&mut self, device: &Device, changed: bool) {
        if changed {
            // A delayed receipt owns the old counter and cannot validate a new list.
            self.state = State::Empty;
            self.stable_frames = 0;
            return;
        }
        self.stable_frames = self.stable_frames.saturating_add(1);
        if let State::Tracking { count, .. } = &self.state {
            if count.load(Ordering::Relaxed) == PENDING {
                // Non-blocking on native. Browser callbacks run on the event loop.
                let _ = device.poll(PollType::Poll);
            }
            if count.load(Ordering::Relaxed) == 0 {
                self.state = State::Bypass;
            }
        }
    }

    pub fn ready(&self) -> Option<(&BindGroup, u32)> {
        let State::Tracking { group, count } = &self.state else {
            return None;
        };
        let n = count.load(Ordering::Relaxed);
        (1..=MAX_SAMPLES).contains(&n).then_some((group, n))
    }

    pub fn record(&mut self, device: &Device, triangles: u64) -> Option<Receipt> {
        // Don't allocate an expensive one-use list during animation or loading.
        if !matches!(self.state, State::Empty)
            || self.stable_frames < super::STRIDE
            || triangles < MIN_TRIANGLES
        {
            return None;
        }
        // Budget one entry per triangle up to the cap. Large projections
        // may exceed this budget and fall back to normal rasterization.
        let capacity = triangles.min(u64::from(MAX_SAMPLES)) as u32;
        let (source, group) = storage(device, &self.layout, capacity);
        let count = Arc::new(AtomicU32::new(PENDING));
        self.state = State::Tracking {
            group: group.clone(),
            count: count.clone(),
        };
        let staging = device.create_buffer(&BufferDescriptor {
            label: Some("GI sample count and overflow"),
            size: HEADER,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Some(Receipt {
            group,
            source,
            staging,
            count,
        })
    }
}

pub(crate) struct Receipt {
    pub(super) group: BindGroup,
    source: Buffer,
    staging: Buffer,
    count: Arc<AtomicU32>,
}

fn validated(count: u32, overflow: u32, capacity: u32) -> u32 {
    if overflow == 0 && count <= capacity {
        count
    } else {
        0
    }
}

impl Receipt {
    pub fn copy(&self, encoder: &mut CommandEncoder) {
        encoder.copy_buffer_to_buffer(&self.source, 0, &self.staging, 0, HEADER);
    }

    pub fn after_submit(self) {
        let capacity = ((self.source.size() - HEADER) / STRIDE) as u32;
        let staging = self.staging.clone();
        let count = self.count;
        self.staging
            .slice(..)
            .map_async(MapMode::Read, move |result| {
                let n = if result.is_ok() {
                    let bytes = staging.slice(..).get_mapped_range();
                    let header: [u32; 2] = bytemuck::pod_read_unaligned(&bytes);
                    validated(header[0], header[1], capacity)
                } else {
                    0
                };
                count.store(n, Ordering::Relaxed);
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_lists_never_become_visible() {
        assert_eq!(validated(24, 0, 24), 24);
        assert_eq!(validated(25, 0, 24), 0);
        assert_eq!(validated(12, 1, 24), 0);
        assert_eq!(validated(PENDING, 0, MAX_SAMPLES), 0);
        assert_eq!(validated(0, 0, MAX_SAMPLES), 0);
    }

    #[test]
    fn projection_and_relight_agree_on_storage_layout() {
        for source in [super::super::SURFACES, super::super::RELIGHT] {
            let module = naga::front::wgsl::parse_str(source).unwrap();
            let (_, binding) = module
                .global_variables
                .iter()
                .find(|(_, v)| v.name.as_deref() == Some("recorded"))
                .unwrap();
            let naga::TypeInner::Struct { members, .. } = &module.types[binding.ty].inner else {
                panic!()
            };
            assert_eq!(members[0].offset, 0);
            assert_eq!(members[1].offset, 4);
            assert_eq!(u64::from(members[2].offset), HEADER);
            let naga::TypeInner::Array { stride, .. } = module.types[members[2].ty].inner else {
                panic!()
            };
            assert_eq!(u64::from(stride), STRIDE);
        }
    }
}
