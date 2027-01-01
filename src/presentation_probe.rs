//! Only test binaries built with scripts/live/build-metal.mjs link this callback.
use std::sync::Mutex;

pub(crate) static TIMES: Mutex<Vec<Option<f64>>> = Mutex::new(Vec::new());

// Scene and UI commands can overlap, so expose the first start and last
// completion, not a sum of durations or an estimate of GPU utilization.
#[cfg(luma_editor_check)]
#[derive(Clone, Copy, Default)]
pub(crate) struct GpuSpan {
    pub submitted: usize,
    pub completed: usize,
    pub valid: usize,
    pub first: f64,
    pub last: f64,
}
#[cfg(luma_editor_check)]
pub(crate) static GPU: Mutex<Vec<GpuSpan>> = Mutex::new(Vec::new());

#[cfg(luma_editor_check)]
#[unsafe(no_mangle)]
pub extern "C" fn luma_gpu_pending(id: usize) -> bool {
    if let Ok(mut gpu) = GPU.lock()
        && let Some(span) = gpu.get_mut(id)
    {
        span.submitted += 1;
        return true;
    }
    false
}

#[cfg(luma_editor_check)]
#[unsafe(no_mangle)]
pub extern "C" fn luma_gpu_done(id: usize, start: f64, end: f64) {
    if let Ok(mut gpu) = GPU.lock()
        && let Some(span) = gpu.get_mut(id)
    {
        span.completed += 1;
        if start > 0. && end >= start && end.is_finite() {
            span.first = if span.valid == 0 {
                start
            } else {
                start.min(span.first)
            };
            span.last = end.max(span.last);
            span.valid += 1;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn luma_presented(id: usize, seconds: f64) {
    if let Ok(mut times) = TIMES.lock()
        && let Some(slot) = times.get_mut(id)
    {
        *slot = Some(seconds);
    }
}

#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {
    fn CACurrentMediaTime() -> f64;
}
pub fn now() -> f64 {
    // SAFETY: QuartzCore's monotonic clock takes no arguments and is also
    // the clock domain of MTLDrawable.presentedTime.
    unsafe { CACurrentMediaTime() * 1000. }
}
