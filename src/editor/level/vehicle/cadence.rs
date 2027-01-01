//! A drawable becoming available is not a display timestamp. A late one
//! followed by an early one can move the chassis twice as far in the
//! *shorter* displayed interval. Keep a small, bounded time reserve in
//! live document playback. The fixed-step solver and pose interpolation
//! still see a single timeline. No pose prediction, extra frames or sleeps.
#[derive(Default)]
pub(super) struct Cadence {
    interval: f64,
    held: f64,
}

impl Cadence {
    pub(super) fn step(&mut self, elapsed: f32) -> f32 {
        // A pause/cut starts a new timeline. Don't turn suspension into
        // catch-up. Long frames are real and must remain visible in stats.
        if elapsed <= 0. {
            *self = Self::default();
            return elapsed;
        }
        if elapsed >= 0.05 {
            // Don't charge a new reserve for every hitch, or let a
            // single outlier set the cadence of the following frames.
            self.interval = 0.;
            return elapsed;
        }
        let raw = f64::from(elapsed);
        if self.interval == 0. {
            self.interval = raw;
        }
        self.interval += (raw - self.interval) * 0.35;
        let available = raw + self.held;
        // Never get ahead of the input sample. Hold less than a single
        // physics tick. At high refresh rates avoid starving a short frame.
        let next = (available - self.interval)
            .clamp(0., 0.006)
            .min(self.held + raw * 0.5);
        self.held = next;
        (available - next) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_stalls_are_visible_and_never_erase_reserved_time() {
        let mut clock = Cadence::default();
        let mut debt = 0.;
        for raw in [0.008, 0.016, 0.08].into_iter().cycle().take(600) {
            let dt = clock.step(raw);
            if raw >= 0.05 {
                assert_eq!(dt, raw);
            }
            debt += f64::from(raw - dt);
            assert!((-0.000002..=0.006002).contains(&debt));
        }
        assert_eq!(clock.step(0.), 0.);
        assert_eq!(clock.held, 0.);
    }

    #[test]
    fn time_is_bounded_and_does_not_drift_across_rate_changes() {
        let mut clock = Cadence::default();
        let mut debt = 0.;
        for n in 0..1800 {
            let ms = match n / 600 {
                0 => [8.33, 16.66, 8.33][n % 3],
                1 => 33.33,
                _ => 8.33,
            };
            let raw = ms * 0.001;
            let dt = clock.step(raw);
            debt += f64::from(raw - dt);
            assert!((-0.000002..=0.006002).contains(&debt));
            assert!(dt >= raw * 0.5);
            if n == 599 {
                assert!(dt > 0.009 && dt < 0.014);
            }
        }
        assert!(debt.abs() < 0.000002);
        assert_eq!(clock.step(0.1), 0.1);
        assert_eq!(clock.step(1. / 60.), 1. / 60.);
        assert_eq!(clock.step(0.), 0.);
        assert_eq!(clock.step(1. / 120.), 1. / 120.);
    }
}
