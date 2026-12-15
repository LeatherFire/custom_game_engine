//! Retain projection hits only on dense, stationary geometry. The raster pass
//! still lights every hit. A tiny asynchronous receipt lets us reuse a list
//! only after the GPU has confirmed that it contains every candidate.
use super::Patch;
use crate::pipeline::{bind, layout};
use std::sync::{Arc, OnceLock};
use wgpu::*;

// The 4-byte hole index is independent of the 40-byte sample. Both fit
// in the original allocation. No second list or CPU copy of the samples.
const HEADER: u64 = 16;
const STRIDE: u64 = 44;
const MIN_TRIANGLES: u64 = 250_000;
const MAX_SAMPLES: u32 = ((64 * 1024 * 1024 - HEADER) / STRIDE) as u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Extent {
    // The live count can shrink while holes remain below the dispatch limit.
    pub count: u32,
    pub end: u32,
}

type Answer = Arc<OnceLock<Option<Extent>>>;

#[derive(Default)]
enum State {
    #[default]
    Empty,
    Tracking {
        reply: Answer,
        // While the appended strip is unconfirmed only the already validated
        // intersection is safe to reuse. Never chain two unconfirmed patches.
        prior: Option<(Extent, Patch)>,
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

    pub fn begin_frame(
        &mut self,
        device: &Device,
        changed: bool,
        patch: Option<Patch>,
    ) -> Option<Receipt> {
        if let State::Tracking { reply, .. } = &self.state {
            if reply.get().is_none() && (!changed || patch.is_some()) {
                let _ = device.poll(PollType::Poll);
            }
            if let Some(result) = reply.get().copied() {
                if let (Some(extent), Some(patch)) = (result, patch) {
                    return Some(self.start(device, Some((extent, patch))));
                }
                if result.is_none() {
                    self.storage = None;
                    self.state = State::Bypass;
                }
            }
        }
        if changed {
            self.state = State::Empty;
            self.stable_frames = 0;
        } else {
            self.stable_frames = self.stable_frames.saturating_add(1);
        }
        None
    }

    pub fn ready(&self) -> Option<(Extent, Option<Patch>)> {
        let State::Tracking { reply, prior } = &self.state else {
            return None;
        };
        match reply.get() {
            Some(result) => result.map(|extent| (extent, None)),
            None => prior.map(|(old, patch)| (old, Some(patch))),
        }
    }

    pub fn group(&self) -> &BindGroup {
        &self.storage.as_ref().expect("retained GI buffer").1
    }

    #[cfg(feature = "live-check")]
    pub fn receipt(&self) -> [u32; 2] {
        let status = match &self.state {
            State::Empty => 0,
            State::Tracking { reply, .. } => match reply.get() {
                None => 1,
                Some(Some(_)) => 2,
                Some(None) => 3,
            },
            State::Bypass => 3,
        };
        [self.generation, status]
    }

    // Keep the in-place GPU writes, but replay one frame before the host
    // callback. The test owns the exact receipt and can release it later.
    #[cfg(test)]
    pub fn delay_patch(&mut self) -> impl FnOnce() + use<> {
        let State::Tracking {
            reply,
            prior: Some(_),
        } = &mut self.state
        else {
            panic!("expected a patch");
        };
        let result = *reply.get().expect("test already waited for submission");
        assert!(result.is_some());
        *reply = Arc::default();
        let pending = reply.clone();
        move || pending.set(result).unwrap()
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
        // This is the full-record fallback. Only the allocation can survive.
        // A validated neighbor takes the separate in-place path in begin_frame.
        let capacity = capacity(triangles, live);
        if self.bytes() < HEADER + STRIDE * u64::from(capacity) {
            self.storage = Some(storage(device, &self.layout, capacity));
        }
        Some(self.start(device, None))
    }

    fn start(&mut self, device: &Device, prior: Option<(Extent, Patch)>) -> Receipt {
        let (source, group) = self.storage.as_ref().expect("allocated GI list").clone();
        #[cfg(feature = "live-check")]
        {
            self.generation = self.generation.wrapping_add(1);
        }
        let reply = Arc::new(OnceLock::new());
        self.state = State::Tracking {
            reply: reply.clone(),
            prior,
        };
        let staging = device.create_buffer(&BufferDescriptor {
            label: Some("GI sample count and overflow"),
            size: HEADER,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Receipt {
            group,
            source,
            staging,
            reply,
            previous: prior.map_or(0, |(extent, _)| extent.end),
        }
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
    reply: Answer,
    previous: u32,
}

// Every discarded slot, including a hole from an earlier slide, is counted
// exactly once. New hits fill these slots before growing the high-water mark.
fn validated([added, overflow, free, _]: [u32; 4], previous: u32, capacity: u32) -> Option<Extent> {
    if overflow != 0 || free > previous || previous > capacity || capacity > MAX_SAMPLES {
        return None;
    }
    let count = (previous - free).checked_add(added)?;
    (count > 0 && count <= capacity).then_some(Extent {
        count,
        end: previous.max(count),
    })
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
        let reply = self.reply;
        let previous = self.previous;
        self.staging
            .slice(..)
            .map_async(MapMode::Read, move |result| {
                let n = if result.is_ok() {
                    let bytes = staging.slice(..).get_mapped_range();
                    let header: [u32; 4] = bytemuck::pod_read_unaligned(&bytes);
                    validated(header, previous, capacity)
                } else {
                    None
                };
                let _ = reply.set(n);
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
        assert_eq!(
            validated([24, 0, 0, 0], 0, 24),
            Some(Extent { count: 24, end: 24 })
        );
        for header in [
            [25, 0, 0, 0],
            [12, 1, 0, 0],
            [u32::MAX, 0, 0, 0],
            [0, 0, 0, 0],
            [7, 0, 1, 0],
        ] {
            assert!(validated(header, 0, 24).is_none());
        }
    }

    #[test]
    fn holes_are_refilled_before_the_dispatch_limit_grows() {
        assert_eq!(
            validated([3, 0, 5, 0], 23, 24),
            Some(Extent { count: 21, end: 23 })
        );
        assert_eq!(
            validated([6, 0, 5, 0], 23, 24),
            Some(Extent { count: 24, end: 24 })
        );
        for header in [
            [7, 0, 5, 0],
            [3, 1, 5, 0],
            [0, 0, 24, 0],
            [u32::MAX, 0, 0, 0],
        ] {
            assert!(validated(header, 23, 24).is_none());
        }
    }

    #[test]
    fn every_hole_order_reuses_exactly_one_slot_per_new_hit() {
        const LIMIT: u32 = 8;
        for mask in 0..(1 << LIMIT) {
            let holes = (0..LIMIT)
                .rev()
                .filter(|j| mask & (1 << j) != 0)
                .collect::<Vec<_>>();
            let free = holes.len() as u32;
            for added in 0..=LIMIT + 2 {
                let mut occupied = (0..LIMIT)
                    .filter(|j| !holes.contains(j))
                    .collect::<Vec<_>>();
                for rank in 0..added {
                    let slot = if rank < free {
                        holes[rank as usize]
                    } else {
                        LIMIT + (rank - free)
                    };
                    assert!(!occupied.contains(&slot));
                    occupied.push(slot);
                }
                let result = validated([added, 0, free, 0], LIMIT, LIMIT + 1);
                if occupied.is_empty() || occupied.len() > LIMIT as usize + 1 {
                    assert!(result.is_none());
                } else {
                    let extent = result.unwrap();
                    assert_eq!(extent.count, occupied.len() as u32);
                    assert!(occupied.iter().all(|i| *i < extent.end));
                }
            }
        }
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
            assert_eq!(u64::from(members[4].offset), HEADER);
            let naga::TypeInner::Array { stride, .. } = module.types[members[4].ty].inner else {
                panic!()
            };
            assert_eq!(u64::from(stride), STRIDE);
        }
    }
}
