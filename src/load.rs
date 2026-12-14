//! Opt-in native, synchronous load diagnostics. Record elapsed time on
//! the calling thread, including time waiting on a group of image decoders.
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Default, Debug)]
pub struct Report {
    pub models: usize,
    pub files: usize,
    pub images: usize,
    pub atlases: usize,
    pub assets: Duration,
    pub read: Duration,
    pub decode: Duration,
    pub lod: Duration,
    pub linear: Duration,
    pub srgb: Duration,
    pub coverage: Duration,
    pub writes: Duration,
    pub drain: Duration,
    pub bake: Duration,
}

thread_local! {
    static CURRENT: Cell<Option<Report>> = const { Cell::new(None) };
}

/// Collect one synchronous frame. Reset on errors and unwinding, too.
pub fn trace<T>(frame: impl FnOnce() -> T) -> (T, Report) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            CURRENT.set(None);
        }
    }
    assert!(CURRENT.get().is_none(), "nested load trace");
    let _reset = Reset;
    CURRENT.set(Some(Report::default()));
    (frame(), CURRENT.take().unwrap())
}

pub(crate) struct Span {
    start: Instant,
    record: fn(&mut Report, Duration),
}

pub(crate) fn span(record: fn(&mut Report, Duration)) -> Option<Span> {
    CURRENT.get().map(|_| Span {
        start: Instant::now(),
        record,
    })
}

pub(crate) fn decode(images: usize) -> Option<Span> {
    if let Some(mut report) = CURRENT.get() {
        report.images += images;
        CURRENT.set(Some(report));
    }
    span(|r, d| r.decode += d)
}

impl Drop for Span {
    fn drop(&mut self) {
        if let Some(mut report) = CURRENT.get() {
            (self.record)(&mut report, self.start.elapsed());
            CURRENT.set(Some(report));
        }
    }
}

// Write the pending model data before timing the first tree capture. Only
// the detailed benchmark serializes these submissions, never a live frame.
pub(crate) fn flush_assets(device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
    if CURRENT.get().is_some_and(|r| !r.assets.is_zero()) {
        let _drain = span(|r, d| r.drain += d);
        queue.submit([]);
        wait(device)?;
    }
    Ok(())
}

pub(crate) fn finish_atlases(device: &wgpu::Device) -> Result<(), String> {
    if CURRENT.get().is_some_and(|r| r.atlases > 0) {
        let _wait = span(|r, d| r.bake += d);
        wait(device)?;
    }
    Ok(())
}

fn wait(device: &wgpu::Device) -> Result<(), String> {
    device
        .poll(wgpu::PollType::Wait)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_is_scoped_to_one_frame() {
        assert!(span(|_, _| {}).is_none());
        let (_, report) = trace(|| {
            let _asset = span(|r, _| r.models += 1);
            let _image = span(|r, _| r.images += 1);
        });
        assert_eq!((report.models, report.images), (1, 1));
        assert_eq!(trace(|| ()).1.models, 0);
        assert!(span(|_, _| {}).is_none());
    }
}
