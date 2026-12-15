//! Retain projection hits only on dense, stationary geometry. The raster pass
//! still lights every hit. A tiny asynchronous receipt lets us reuse a list
//! only after the GPU has confirmed that it contains every candidate.
use crate::pipeline::{bind, layout};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};
use wgpu::*;

// 8-byte header, then 40 bytes per StoredSample (probe_lighting.wgsl).
const HEADER: u64 = 8;
const STRIDE: u64 = 40;
const MIN_TRIANGLES: u64 = 250_000;
const MAX_SAMPLES: u32 = ((64 * 1024 * 1024 - HEADER) / STRIDE) as u32;
const PENDING: u32 = u32::MAX;

#[derive(Default)]
enum State {
    #[default]
    Empty,
    Tracking {
        count: Arc<AtomicU32>,
    },
    Bypass,
}

pub(super) struct Samples {
    pub layout: BindGroupLayout,
    state: State,
    storage: Option<(Buffer, BindGroup)>,
    stable_frames: u32,
    #[cfg(feature = "live-check")]
    generation: u32,
}

fn storage(device: &Device, layout: &BindGroupLayout, capacity: u32) -> (Buffer, BindGroup) {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("GI projection hits"),
        size: HEADER + STRIDE * u64::from(capacity),
        usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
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
            storage: None,
            stable_frames: 0,
            #[cfg(feature = "live-check")]
            generation: 0,
        }
    }

    pub fn reset(&mut self) {
        self.storage = None;
        self.state = State::Empty;
        self.stable_frames = 0;
    }

    pub fn begin_frame(&mut self, device: &Device, changed: bool) {
        if changed {
            // A delayed receipt owns the old counter and cannot validate a new list.
            self.state = State::Empty;
            self.stable_frames = 0;
            return;
        }
        self.stable_frames = self.stable_frames.saturating_add(1);
        if let State::Tracking { count } = &self.state {
            if count.load(Ordering::Relaxed) == PENDING {
                // Non-blocking on native. Browser callbacks run on the event loop.
                let _ = device.poll(PollType::Poll);
            }
            if count.load(Ordering::Relaxed) == 0 {
                self.storage = None;
                self.state = State::Bypass;
            }
        }
    }

    pub fn ready(&self) -> Option<(&BindGroup, u32)> {
        let State::Tracking { count } = &self.state else {
            return None;
        };
        let (_, group) = self.storage.as_ref()?;
        let n = count.load(Ordering::Relaxed);
        (1..=MAX_SAMPLES).contains(&n).then_some((group, n))
    }

    // Observe the actual asynchronous receipt without polling or waiting.
    // This may already be ready at submission even if this draw could not use it.
    #[cfg(feature = "live-check")]
    pub fn receipt(&self) -> [u32; 2] {
        let status = match &self.state {
            State::Empty => 0,
            State::Tracking { count } => match count.load(Ordering::Relaxed) {
                PENDING => 1,
                0 => 3,
                _ => 2,
            },
            State::Bypass => 3,
        };
        [self.generation, status]
    }

    pub fn bytes(&self) -> u64 {
        self.storage.as_ref().map_or(0, |(buffer, _)| buffer.size())
    }

    pub fn record(&mut self, device: &Device, triangles: u64, live: bool) -> Option<Receipt> {
        if triangles < MIN_TRIANGLES {
            self.storage = None;
            return None;
        }
        // Live draws already require another capture. One repeated region
        // is enough to start recording. Quiet scenes keep the original delay.
        let delay = if live { 1 } else { super::STRIDE };
        if !matches!(self.state, State::Empty) || self.stable_frames < delay {
            return None;
        }
        // Budget up to three projections per triangle for mixed scenes.
        // A grid shift reuses only the allocation, never its previous header,
        // samples or receipt. Commands are ordered on the same queue.
        let capacity = capacity(triangles, live);
        if self.bytes() < HEADER + STRIDE * u64::from(capacity) {
            self.storage = Some(storage(device, &self.layout, capacity));
        }
        let (source, group) = self.storage.as_ref()?.clone();
        #[cfg(feature = "live-check")]
        {
            self.generation = self.generation.wrapping_add(1);
        }
        let count = Arc::new(AtomicU32::new(PENDING));
        self.state = State::Tracking {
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

fn capacity(triangles: u64, live: bool) -> u32 {
    triangles
        .saturating_mul(if live { 3 } else { 1 })
        .min(u64::from(MAX_SAMPLES)) as u32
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
    pub fn reset_header(&self, encoder: &mut CommandEncoder) {
        encoder.clear_buffer(&self.source, 0, Some(HEADER));
    }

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
    fn mixed_capacity_never_exceeds_the_original_budget() {
        assert_eq!(capacity(MIN_TRIANGLES, false), 250_000);
        assert_eq!(capacity(MIN_TRIANGLES, true), 750_000);
        assert_eq!(capacity(u64::MAX, true), MAX_SAMPLES);
        assert!(HEADER + STRIDE * u64::from(MAX_SAMPLES) <= 64 * 1024 * 1024);
    }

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
