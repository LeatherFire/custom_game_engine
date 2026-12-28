//! One vertical degree of freedom per wheel, in chassis coordinates.
//! A cast limits compression from below. It cannot pull a wheel down to
//! falling terrain. Forces on the chassis still come from the contact patch.
use super::{MAX_WHEELS, STEP, Support, VehicleSpec, Wheel, WheelState};

#[derive(Clone, Copy, Default)]
pub(super) struct Suspension {
    velocity: f64,
}

fn damping(w: &Wheel, speed: f64) -> f64 {
    if speed > 0. {
        w.compression_damping
    } else {
        w.rebound_damping
    }
}

impl Suspension {
    /// Backward Euler for a preloaded spring, with a stiffer bump stop at
    /// 85% travel. Solve each linear branch exactly. At liftoff the wheel
    /// retains its velocity, even if the cast no longer sees a surface.
    fn free(&self, w: &Wheel, x: f64, preload: f64, bar_rate: f64) -> f64 {
        let advance = |spring: f64, offset: f64| {
            let k = spring + bar_rate;
            let momentum = w.mass * self.velocity - STEP * (preload + offset + k * x);
            x + STEP * momentum / (w.mass + STEP * (damping(w, momentum) + STEP * k))
        };
        let stop = 0.85 * w.raise;
        let mut next = advance(w.spring, 0.);
        if next > stop {
            next = advance(4. * w.spring, -3. * w.spring * stop);
        }
        next
    }

    fn step(&mut self, w: &Wheel, old: f64, preload: f64, rate: f64, floor: Option<f64>) -> f64 {
        let free = self.free(w, old, preload, rate);
        let x = free.max(floor.unwrap_or(-w.drop)).clamp(-w.drop, w.raise);
        self.velocity = if x == -w.drop || x == w.raise {
            0.
        } else {
            (x - old) / STEP
        };
        x
    }
}

pub(super) fn solve(
    spec: &VehicleSpec,
    preload: &[f64; MAX_WHEELS],
    wheels: &[WheelState],
    suspension: &mut [Suspension; MAX_WHEELS],
    contacts: &mut [Option<Support>; MAX_WHEELS],
    advance: bool,
) -> [f64; MAX_WHEELS] {
    let mut travel = [0.; MAX_WHEELS];
    for (i, wheel) in spec.wheels.iter().enumerate() {
        // Use the last complete step for the opposite ends. Never reference
        // a fictitious fully extended wheel just because its cast missed.
        let (mut sum, mut count) = (0., 0);
        for (j, other) in spec.wheels.iter().enumerate() {
            if i != j && other.axle == wheel.axle {
                sum += wheels[j].compression;
                count += 1;
            }
        }
        let rate = if count == 0 { 0. } else { spec.anti_roll };
        let floor = contacts[i].map(|h| h.compression);
        let old = wheels[i].compression;
        travel[i] = if advance {
            suspension[i].step(
                wheel,
                old,
                preload[i] - rate * sum / count.max(1) as f64,
                rate,
                floor,
            )
        } else {
            // Spawning or replacing a collider does not consume a time step.
            old.max(floor.unwrap_or(-wheel.drop))
        };
        if contacts[i].is_some_and(|h| h.compression < travel[i]) {
            contacts[i] = None;
        }
    }
    travel
}

pub(super) fn load(
    spec: &VehicleSpec,
    i: usize,
    travel: &[f64; MAX_WHEELS],
    preload: f64,
    hit: Support,
) -> f64 {
    let w = &spec.wheels[i];
    let x = travel[i];
    let (mut bar, mut peers) = (0., 0);
    for (j, other) in spec.wheels.iter().enumerate() {
        if j != i && other.axle == w.axle {
            bar += x - travel[j];
            peers += 1;
        }
    }
    let speed = -hit.velocity.dot(hit.normal);
    let spring = w.spring * (x + 3. * (x - 0.85 * w.raise).max(0.));
    let normal =
        preload + spring + bar * spec.anti_roll / peers.max(1) as f64 + damping(w, speed) * speed;
    normal.clamp(0., spec.mass * 9.81 * 12. / spec.wheels.len() as f64)
}
