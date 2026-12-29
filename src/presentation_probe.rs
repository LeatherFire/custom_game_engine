//! Only test binaries built with scripts/live/build-metal.mjs link this callback.
use std::sync::Mutex;

pub(crate) static TIMES: Mutex<Vec<Option<f64>>> = Mutex::new(Vec::new());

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
