//! Optional GPU timestamps at pass boundaries, shared by Metal and WebGPU.
//! A full readback ring loses a sample instead of stalling the render thread.
use std::{
    collections::{BTreeMap, VecDeque},
    fmt::Write,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
};
use wgpu::*;

const HISTORY: usize = 180;
const HUD_SLOTS: usize = 4;
const TRACE_SLOTS: usize = if cfg!(target_arch = "wasm32") {
    16
} else {
    HUD_SLOTS
};
const PASSES: usize = 64;
const CAPACITY: u32 = (PASSES * 2) as u32;
const BYTES: u64 = CAPACITY as u64 * QUERY_SIZE as u64;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Stage {
    Skin,
    Ocean,
    Surf,
    Clouds,
    Atmosphere,
    NearShadow,
    MidShadow,
    FarShadow,
    Overhead,
    LocalShadow,
    Fog,
    GiCapture,
    GiRelight,
    GiTrace,
    ReflectionCache,
    ReflectionFaces,
    ReflectionFilter,
    LakeGeometry,
    LakeLight,
    Geometry,
    Opaque,
    Cutouts,
    Trees,
    Lighting,
    Indirect,
    LakeSurface,
    Transparency,
    Taa,
    Exposure,
    Focus,
    Bloom,
    Display,
}

impl Stage {
    // On tile GPUs, vertices of several fullscreen triangles may run long
    // before the image they sample exists. Estimate the remaining interval
    // after the producer finishes. Independent work (e.g. shadows and the
    // G-buffer) keeps its whole window. Keep the raw measurement as well.
    fn input_ready(self, ends: &BTreeMap<Stage, u64>) -> u64 {
        use Stage::*;
        let end = |key| ends.get(&key).copied().unwrap_or_default();
        match self {
            Surf => end(Ocean),
            Cutouts => end(Opaque),
            Trees => end(Opaque).max(end(Cutouts)),
            Lighting => ends.values().copied().max().unwrap_or_default(),
            Indirect => end(Lighting),
            LakeLight => end(LakeGeometry),
            LakeSurface => end(Indirect),
            Transparency => end(Indirect).max(end(LakeSurface)),
            Taa => end(Indirect).max(end(LakeSurface)).max(end(Transparency)),
            Exposure | Focus => end(Taa),
            Bloom => end(Exposure).max(end(Focus)).max(end(Taa)),
            Display => end(Bloom),
            _ => 0,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Skin => "İskelet pozu",
            Self::Ocean => "Okyanus FFT",
            Self::Surf => "Deniz kıyı akışı",
            Self::Clouds => "Bulutlar",
            Self::Atmosphere => "Atmosfer",
            Self::NearShadow => "Yakın gölge",
            Self::MidShadow => "Orta gölge",
            Self::FarShadow => "Uzak gölge",
            Self::Overhead => "Üstten AO",
            Self::LocalShadow => "Yerel gölgeler",
            Self::Fog => "Hacimsel sis",
            Self::GiCapture => "GI yüzey kaydı",
            Self::GiRelight => "GI yeniden aydınlatma",
            Self::GiTrace => "GI ışınları",
            Self::ReflectionCache => "Yansıma yüzeyleri",
            Self::ReflectionFaces => "Yerel yansımalar",
            Self::ReflectionFilter => "Yansıma filtresi",
            Self::LakeGeometry => "Su yansıma geometrisi",
            Self::LakeLight => "Su yansıma ışığı",
            Self::LakeSurface => "Su yüzeyi",
            Self::Geometry => "Geometri (G-buffer)",
            Self::Opaque => "Opak yüzeyler",
            Self::Cutouts => "Yapraklar ve maskeler",
            Self::Trees => "Uzak ağaç ve geçiş",
            Self::Lighting => "Aydınlatma",
            Self::Indirect => "SSGI + AO + SSR",
            Self::Transparency => "Cam ve saydamlık",
            Self::Taa => "TAA",
            Self::Exposure => "Otomatik pozlama",
            Self::Focus => "Alan derinliği",
            Self::Bloom => "Bloom",
            Self::Display => "AgX ve çıkış",
        }
    }
}

/// Recent completed frames. Intervals of different stages can overlap.
pub struct Report {
    pub frames: usize,
    /// Busy slots, failed maps and invalid timestamps since the last reset.
    pub skipped: usize,
    /// Mean time from the earliest pass start to the latest pass end.
    pub span_ms: f64,
    pub p95_ms: f64,
    pub rows: Vec<Row>,
}

pub struct Row {
    pub label: &'static str,
    /// Raw mean of pass windows including any wait for inputs.
    pub window_ms: f64,
    /// Time remaining after upstream images are ready, an estimate, not
    /// exclusive GPU utilization. Cached frames count as zero for mean/p95.
    pub mean_ms: f64,
    pub p95_ms: f64,
    pub active: usize,
    pub active_ms: f64,
}

#[derive(Clone)]
struct Sample {
    span_ms: f64,
    stages: Vec<(Stage, f64, f64)>,
}

// A live trace is opt-in even with the HUD enabled. Keep the frame id on
// the query slot, not the readback callback: slots can complete out of order.
#[derive(Default)]
struct Trace {
    frames: usize,
    skipped: usize,
    pending: [Option<usize>; TRACE_SLOTS],
    ready: Vec<(usize, Sample)>,
}

impl Trace {
    // Bound memory if a diagnostic stops draining. The normal HUD history
    // has a separate rolling window and is never truncated by a trace read.
    const LIMIT: usize = 8192;

    fn begin(&mut self, slot: Option<usize>) {
        let frame = self.frames;
        self.frames += 1;
        if let Some(index) = slot {
            debug_assert!(self.pending[index].is_none());
            self.pending[index] = Some(frame);
        } else {
            self.skipped += 1;
        }
    }

    fn complete(&mut self, index: usize, sample: Option<&Sample>) {
        // A draw submitted before the trace started belongs only to the HUD.
        let Some(frame) = self.pending[index].take() else {
            return;
        };
        if let Some(sample) = sample
            && self.ready.len() < Self::LIMIT
        {
            self.ready.push((frame, sample.clone()));
        } else {
            self.skipped += 1;
        }
    }

    fn invalidate_pending(&mut self) {
        for id in &mut self.pending {
            self.skipped += usize::from(id.take().is_some());
        }
    }

    fn take(&mut self) -> String {
        let pending = self.pending.iter().flatten().count();
        let mut text = format!("{}\t{}\t{pending}", self.frames, self.skipped);
        self.ready.sort_unstable_by_key(|(id, _)| *id);
        for (frame, sample) in self.ready.drain(..) {
            for (stage, estimate, window) in sample.stages {
                write!(
                    text,
                    "\n{frame}\t{:.6}\t{}\t{window:.6}\t{estimate:.6}",
                    sample.span_ms,
                    stage.label()
                )
                .unwrap();
            }
        }
        text
    }
}

impl Sample {
    fn decode(stages: &[Stage], bytes: &[u8], period: f64) -> Option<Self> {
        if stages.is_empty()
            || bytes.len() != stages.len() * 16
            || !(period.is_finite() && period > 0.)
        {
            return None;
        }
        let (mut first, mut last) = (u64::MAX, 0);
        let mut intervals = Vec::with_capacity(stages.len());
        for (&stage, pair) in stages.iter().zip(bytes.chunks_exact(16)) {
            let a = u64::from_le_bytes(pair[..8].try_into().unwrap());
            let b = u64::from_le_bytes(pair[8..].try_into().unwrap());
            // WebGPU may quantize a short pass to the same tick at both ends.
            if b < a || b == u64::MAX {
                return None;
            }
            first = first.min(a);
            last = last.max(b);
            intervals.push((stage, a, b));
        }
        if first == last {
            return None;
        }
        // Keep absolute ticks as integers. Adjacent render passes can overlap
        // on Metal. Count a cubemap's six faces or a bloom chain only once
        // during each covered interval, excluding gaps between their passes.
        intervals.sort_unstable();
        let ms = |ticks: u64| ticks as f64 * period * 1e-6;
        // Stage variants are ordered by producer before consumer.
        let mut ends = BTreeMap::new();
        let mut stages = Vec::with_capacity(intervals.len());
        for group in intervals.chunk_by(|a, b| a.0 == b.0) {
            let stage = group[0].0;
            let ready = stage.input_ready(&ends);
            let mut window = 0;
            let mut ticks = 0;
            let mut until = 0;
            for &(_, a, b) in group {
                let start = a.max(until);
                window += b.saturating_sub(start);
                ticks += b.saturating_sub(start.max(ready));
                until = until.max(b);
            }
            ends.insert(stage, until);
            stages.push((stage, ms(ticks), ms(window)));
        }
        Some(Self {
            span_ms: ms(last - first),
            stages,
        })
    }
}

#[derive(Default)]
struct History {
    samples: VecDeque<Sample>,
    skipped: usize,
}

fn summary(values: &mut [f64]) -> (f64, f64) {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let rank = (values.len() * 95).div_ceil(100) - 1;
    let p95 = *values.select_nth_unstable_by(rank, f64::total_cmp).1;
    (mean, p95)
}

impl History {
    fn add(&mut self, sample: Option<Sample>) {
        if let Some(sample) = sample {
            if self.samples.len() == HISTORY {
                self.samples.pop_front();
            }
            self.samples.push_back(sample);
        } else {
            self.skipped += 1;
        }
    }

    fn report(&self) -> Option<Report> {
        let frames = self.samples.len();
        if frames == 0 {
            return None;
        }
        let mut spans = Vec::with_capacity(frames);
        let mut times = BTreeMap::new();
        for sample in &self.samples {
            spans.push(sample.span_ms);
            for &(stage, ms, window) in &sample.stages {
                let (values, sum) = times
                    .entry(stage)
                    .or_insert_with(|| (Vec::with_capacity(frames), 0.));
                values.push(ms);
                *sum += window;
            }
        }
        let (span_ms, p95_ms) = summary(&mut spans);
        let mut rows: Vec<_> = times
            .into_iter()
            .map(|(stage, (mut times, window))| {
                let active = times.len();
                times.resize(frames, 0.);
                let (mean_ms, p95_ms) = summary(&mut times);
                Row {
                    label: stage.label(),
                    window_ms: window / frames as f64,
                    mean_ms,
                    p95_ms,
                    active,
                    active_ms: mean_ms * frames as f64 / active as f64,
                }
            })
            .collect();
        rows.sort_by(|a, b| b.mean_ms.total_cmp(&a.mean_ms));
        Some(Report {
            frames,
            skipped: self.skipped,
            span_ms,
            p95_ms,
            rows,
        })
    }
}

const IDLE: u8 = 0;
const DRAWING: u8 = 1;
const DRAWN: u8 = 2;
const COPYING: u8 = 3;
const READY: u8 = 4;
const FAILED: u8 = 5;

struct Slot {
    queries: QuerySet,
    resolve: Buffer,
    readback: Buffer,
    state: Arc<AtomicU8>,
    stages: Vec<Stage>,
    stale: bool,
    overflow: bool,
}

impl Slot {
    fn new(device: &Device) -> Self {
        let buffer = |label, usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some(label),
                size: BYTES,
                usage,
                mapped_at_creation: false,
            })
        };
        Self {
            queries: device.create_query_set(&QuerySetDescriptor {
                label: Some("GPU pass boundaries"),
                ty: QueryType::Timestamp,
                count: CAPACITY,
            }),
            resolve: buffer(
                "GPU timestamps",
                BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC,
            ),
            readback: buffer(
                "GPU timing readback",
                BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            ),
            state: Arc::new(AtomicU8::new(IDLE)),
            stages: Vec::with_capacity(PASSES),
            stale: false,
            overflow: false,
        }
    }

    fn resolve(&self, encoder: &mut CommandEncoder) {
        encoder.resolve_query_set(
            &self.queries,
            0..self.stages.len() as u32 * 2,
            &self.resolve,
            0,
        );
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.readback, 0, self.size());
    }

    fn map(&self) {
        let state = Arc::clone(&self.state);
        state.store(COPYING, Ordering::Release);
        self.readback
            .map_async(MapMode::Read, ..self.size(), move |result| {
                state.store(
                    if result.is_ok() { READY } else { FAILED },
                    Ordering::Release,
                );
            });
    }

    fn size(&self) -> u64 {
        self.stages.len() as u64 * 2 * u64::from(QUERY_SIZE)
    }
}

pub(crate) struct Profiler {
    slots: Vec<Slot>,
    period: f64,
    history: History,
    trace: Option<Box<Trace>>,
    pub detail: bool,
}

impl Profiler {
    pub fn new(device: &Device, queue: &Queue, detail: bool) -> Self {
        Self {
            slots: (0..HUD_SLOTS).map(|_| Slot::new(device)).collect(),
            period: f64::from(queue.get_timestamp_period()),
            history: History::default(),
            trace: None,
            detail,
        }
    }

    pub fn reset(&mut self) {
        self.history = History::default();
        if let Some(trace) = &mut self.trace {
            // Asset arrivals and camera resets must not renumber later frames.
            trace.invalidate_pending();
        }
        for slot in &mut self.slots {
            // Results from the old scene may still arrive on the event loop.
            slot.stale = true;
        }
    }

    pub fn start_trace(&mut self, device: &Device) {
        // WebGPU callbacks may take several event-loop turns. Only a live
        // diagnostic needs the extra slots. Keep pending HUD draws intact.
        self.slots.resize_with(TRACE_SLOTS, || Slot::new(device));
        self.trace = Some(Box::default());
    }

    pub fn take_trace(&mut self, device: &Device, queue: &Queue) -> Option<String> {
        self.trace.as_ref()?;
        self.collect(device, queue);
        Some(self.trace.as_mut()?.take())
    }

    pub fn collect(&mut self, device: &Device, queue: &Queue) {
        // On the browser the event loop runs the callbacks between frames.
        #[cfg(not(target_arch = "wasm32"))]
        let _ = device.poll(PollType::Poll);
        // The Metal counter resolve blit can run ahead of the last fragment
        // timestamp, even in another submission. Wait for the completion
        // signal, never the CPU, then batch all available readbacks.
        let mut copies = None;
        let mut copying = [false; TRACE_SLOTS];
        for (index, slot) in self.slots.iter_mut().enumerate() {
            let sample = match slot.state.load(Ordering::Acquire) {
                DRAWN if !slot.stale && !slot.overflow => {
                    let encoder = copies
                        .get_or_insert_with(|| device.create_command_encoder(&Default::default()));
                    slot.resolve(encoder);
                    copying[index] = true;
                    continue;
                }
                DRAWN => None,
                READY => {
                    let sample = Sample::decode(
                        &slot.stages,
                        &slot.readback.get_mapped_range(..slot.size()),
                        self.period,
                    );
                    slot.readback.unmap();
                    sample
                }
                FAILED => None,
                _ => continue,
            };
            if !slot.stale {
                if let Some(trace) = &mut self.trace {
                    trace.complete(index, sample.as_ref());
                }
                self.history.add(sample);
            }
            slot.state.store(IDLE, Ordering::Release);
        }
        if let Some(encoder) = copies {
            queue.submit([encoder.finish()]);
            for (slot, map) in self.slots.iter().zip(copying) {
                if map {
                    slot.map();
                }
            }
        }
    }

    pub fn report(&self) -> Option<Report> {
        self.history.report()
    }

    fn acquire(&mut self, device: &Device, queue: &Queue) -> Option<&mut Slot> {
        self.collect(device, queue);
        let available = self
            .slots
            .iter()
            .position(|s| s.state.load(Ordering::Acquire) == IDLE);
        if let Some(trace) = &mut self.trace {
            trace.begin(available);
        }
        let Some(index) = available else {
            self.history.skipped += 1;
            return None;
        };
        let slot = &mut self.slots[index];
        slot.stages.clear();
        slot.stale = false;
        slot.overflow = false;
        Some(slot)
    }
}

/// An empty recorder never changes the pass descriptors or the draw order.
pub(crate) struct Timings<'a> {
    slot: Option<&'a mut Slot>,
    pub detail: bool,
}

impl<'a> Timings<'a> {
    pub fn begin(profiler: Option<&'a mut Profiler>, device: &Device, queue: &Queue) -> Self {
        let detail = profiler.as_ref().is_some_and(|p| p.detail);
        Self {
            slot: profiler.and_then(|p| p.acquire(device, queue)),
            detail,
        }
    }

    fn pair(&mut self, stage: Stage) -> Option<(&QuerySet, u32)> {
        let slot = self.slot.as_deref_mut()?;
        if slot.stages.len() >= PASSES {
            // Do not resolve a truncated set as if it covered the whole frame.
            slot.overflow = true;
            return None;
        }
        let start = slot.stages.len() as u32 * 2;
        slot.stages.push(stage);
        Some((&slot.queries, start))
    }

    // A clear-only Metal render pass may not run a fragment stage, so
    // no end timestamp is written. Keep the clear, omit the query pair.
    pub fn render_if(
        &mut self,
        stage: Stage,
        draws: bool,
    ) -> Option<RenderPassTimestampWrites<'_>> {
        if draws { self.render(stage) } else { None }
    }

    pub fn render(&mut self, stage: Stage) -> Option<RenderPassTimestampWrites<'_>> {
        let (query_set, i) = self.pair(stage)?;
        Some(RenderPassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: Some(i),
            end_of_pass_write_index: Some(i + 1),
        })
    }

    pub fn compute(&mut self, stage: Stage) -> Option<ComputePassTimestampWrites<'_>> {
        let (query_set, i) = self.pair(stage)?;
        Some(ComputePassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: Some(i),
            end_of_pass_write_index: Some(i + 1),
        })
    }

    pub fn after_submit(self, queue: &Queue) {
        if let Some(slot) = self.slot {
            if slot.stages.is_empty() {
                slot.state.store(FAILED, Ordering::Release);
                return;
            }
            let state = Arc::clone(&slot.state);
            state.store(DRAWING, Ordering::Release);
            queue.on_submitted_work_done(move || state.store(DRAWN, Ordering::Release));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Stage::*;

    fn sample(pairs: &[(Stage, u64, u64)]) -> Option<Sample> {
        let stages: Vec<_> = pairs.iter().map(|p| p.0).collect();
        let bytes: Vec<_> = pairs
            .iter()
            .flat_map(|&(_, a, b)| [a, b])
            .flat_map(u64::to_le_bytes)
            .collect();
        Sample::decode(&stages, &bytes, 1e6)
    }

    #[test]
    fn overlapping_passes_preserve_precision_and_exclude_gaps() {
        let n = 1_u64 << 58;
        let frame = sample(&[
            (ReflectionFaces, n + 7, n + 10),
            (ReflectionFaces, n + 2, n + 8),
            (ReflectionFaces, n + 12, n + 13),
            (Geometry, n, n + 8),
            (Exposure, n + 13, n + 13),
        ])
        .unwrap();
        assert_eq!(frame.span_ms, 13.);
        assert_eq!(
            frame.stages,
            [
                (ReflectionFaces, 9., 9.),
                (Geometry, 8., 8.),
                (Exposure, 0., 0.)
            ]
        );
    }

    #[test]
    fn dependent_estimates_preserve_independent_work_and_raw_windows() {
        let frame = sample(&[
            (NearShadow, 0, 6),
            (Opaque, 1, 5),
            (Cutouts, 3, 7),
            (Trees, 5, 8),
            (Lighting, 5, 10),
            (Indirect, 5, 14),
            (Taa, 6, 16),
            (Exposure, 16, 17),
            (Focus, 7, 18),
            (Bloom, 7, 19),
            (Bloom, 8, 20),
            (Display, 7, 21),
        ])
        .unwrap();
        assert_eq!(frame.span_ms, 21.);
        assert_eq!(
            frame.stages,
            [
                (NearShadow, 6., 6.),
                (Opaque, 4., 4.),
                (Cutouts, 2., 4.),
                (Trees, 1., 3.),
                (Lighting, 2., 5.),
                (Indirect, 4., 9.),
                (Taa, 2., 10.),
                (Exposure, 1., 1.),
                (Focus, 2., 11.),
                (Bloom, 2., 13.),
                (Display, 1., 14.)
            ]
        );
    }

    #[test]
    fn malformed_or_stale_counters_do_not_create_samples() {
        assert!(sample(&[]).is_none());
        assert!(sample(&[(Geometry, 4, 4)]).is_none());
        assert!(sample(&[(Geometry, 1, 3), (Display, 2, 0)]).is_none());
        assert!(sample(&[(Geometry, 1, u64::MAX)]).is_none());
        assert!(Sample::decode(&[Geometry], &[0; 12], 1.).is_none());
        assert!(Sample::decode(&[Geometry], &[0; 16], f64::NAN).is_none());
    }

    #[test]
    fn trace_matches_draw_ids_despite_missing_slots_and_out_of_order_readback() {
        let mut trace = Trace::default();
        let frame = sample(&[(Geometry, 10, 14), (Lighting, 12, 17)]);
        trace.complete(3, frame.as_ref()); // in flight before start
        trace.begin(Some(0));
        trace.begin(None);
        trace.begin(Some(1));
        trace.complete(1, frame.as_ref());
        assert_eq!(
            trace.take(),
            "3\t1\t1\n2\t7.000000\tGeometri (G-buffer)\t4.000000\t4.000000\n2\t7.000000\tAydınlatma\t5.000000\t3.000000"
        );
        assert_eq!(trace.take(), "3\t1\t1");
        trace.begin(Some(1));
        trace.complete(1, None); // failed map
        trace.complete(0, frame.as_ref());
        assert!(trace.take().starts_with("4\t2\t0\n0\t7.000000\t"));
        assert_eq!(trace.take(), "4\t2\t0");
    }

    #[test]
    fn trace_reset_discards_only_in_flight_draws_and_keeps_the_timeline() {
        let mut trace = Trace::default();
        let frame = sample(&[(Geometry, 1, 4)]);
        trace.begin(Some(1));
        trace.begin(Some(2));
        trace.complete(1, frame.as_ref());
        trace.invalidate_pending();
        trace.invalidate_pending();
        trace.complete(2, frame.as_ref());
        trace.begin(Some(0));
        trace.complete(0, frame.as_ref());
        let text = trace.take();
        let ids: Vec<_> = text
            .lines()
            .skip(1)
            .map(|line| line.split_once('\t').unwrap().0)
            .collect();
        assert_eq!(ids, ["0", "2"]);
        assert_eq!(trace.take(), "3\t1\t0");
    }

    #[test]
    fn trace_outlives_the_hud_window_but_does_not_grow_without_bound() {
        let mut trace = Trace::default();
        let frame = sample(&[(Geometry, 1, 4)]);
        for _ in 0..=Trace::LIMIT {
            trace.begin(Some(0));
            trace.complete(0, frame.as_ref());
        }
        let text = trace.take();
        assert_eq!(text.lines().count(), Trace::LIMIT + 1);
        assert_eq!(trace.take(), format!("{}\t1\t0", Trace::LIMIT + 1));
        trace.begin(Some(0));
        trace.complete(0, frame.as_ref());
        assert_eq!(trace.take().lines().count(), 2);
    }

    #[test]
    fn cached_and_skipped_frames_have_different_denominators() {
        let mut history = History::default();
        history.add(None);
        assert!(history.report().is_none());
        history.add(sample(&[(Clouds, 0, 500)]));
        for i in 1..=HISTORY as u64 {
            let mut stages = vec![(Geometry, 0, i)];
            if i % 20 == 0 {
                stages.push((GiTrace, 2, 12));
            }
            history.add(sample(&stages));
        }
        let report = history.report().unwrap();
        assert_eq!((report.frames, report.skipped), (180, 1));
        assert_eq!((report.span_ms, report.p95_ms), (90.5, 171.));
        assert_eq!(report.rows.len(), 2);
        let gi = &report.rows[1];
        assert_eq!(gi.label, GiTrace.label());
        assert_eq!((gi.active, gi.active_ms), (9, 10.));
        assert_eq!((gi.mean_ms, gi.p95_ms), (0.5, 0.));
    }
}
