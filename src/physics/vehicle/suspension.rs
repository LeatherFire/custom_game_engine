//! One vertical degree of freedom per wheel, in chassis coordinates.
//! A cast limits compression from below. It cannot pull a wheel down to
//! falling terrain. Forces on the chassis still come from the contact patch.
use super::{MAX_WHEELS, STEP, Support, VehicleSpec, Wheel, WheelState};

#[derive(Clone, Copy, Default)]
pub(super) struct Suspension {
    velocity: f64,
}

// Missing corners and normalized damper loss for this step.
type Condition<'a> = (u16, &'a [f64; MAX_WHEELS]);

fn damping(w: &Wheel, speed: f64, loss: f64) -> f64 {
    let rate = if speed > 0. {
        w.compression_damping
    } else {
        w.rebound_damping
    };
    // Residual friction in a blown shock. Keep static preload and the
    // spring unchanged so oscillation comes from wheel travel.
    rate * (1. - 0.88 * loss)
}

impl Suspension {
    /// Backward Euler for a preloaded spring, with a stiffer bump stop at
    /// 85% travel. Solve each linear branch exactly. At liftoff the wheel
    /// retains its velocity, even if the cast no longer sees a surface.
    fn free(&self, w: &Wheel, x: f64, preload: f64, bar_rate: f64, loss: f64) -> f64 {
        let advance = |spring: f64, offset: f64| {
            let k = spring + bar_rate;
            let momentum = w.mass * self.velocity - STEP * (preload + offset + k * x);
            x + STEP * momentum / (w.mass + STEP * (damping(w, momentum, loss) + STEP * k))
        };
        let stop = 0.85 * w.raise;
        let mut next = advance(w.spring, 0.);
        if next > stop {
            next = advance(4. * w.spring, -3. * w.spring * stop);
        }
        next
    }

    fn step(
        &mut self,
        w: &Wheel,
        old: f64,
        preload: f64,
        rate: f64,
        floor: Option<f64>,
        loss: f64,
    ) -> f64 {
        let free = self.free(w, old, preload, rate, loss);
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
    (detached, shocks): Condition<'_>,
) -> [f64; MAX_WHEELS] {
    let mut travel = [0.; MAX_WHEELS];
    for (i, wheel) in spec.wheels.iter().enumerate() {
        if detached & (1 << i) != 0 {
            contacts[i] = None;
            suspension[i] = Suspension::default();
            continue;
        }
        // Use the last complete step for the opposite ends. Never reference
        // a fictitious fully extended wheel just because its cast missed.
        let (mut sum, mut count) = (0., 0);
        for (j, other) in spec.wheels.iter().enumerate() {
            if i != j && other.axle == wheel.axle && detached & (1 << j) == 0 {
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
                shocks[i],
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
    (detached, shocks): Condition<'_>,
) -> f64 {
    if detached & (1 << i) != 0 {
        return 0.;
    }
    let w = &spec.wheels[i];
    let x = travel[i];
    let (mut bar, mut peers) = (0., 0);
    for (j, other) in spec.wheels.iter().enumerate() {
        if j != i && other.axle == w.axle && detached & (1 << j) == 0 {
            bar += x - travel[j];
            peers += 1;
        }
    }
    let speed = -hit.velocity.dot(hit.normal);
    let spring = w.spring * (x + 3. * (x - 0.85 * w.raise).max(0.));
    let normal = preload
        + spring
        + bar * spec.anti_roll / peers.max(1) as f64
        + damping(w, speed, shocks[i]) * speed;
    normal.clamp(0., spec.mass * 9.81 * 12. / spec.wheels.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::super::{ColliderHandle, DVec3};
    use super::*;

    fn support() -> Support {
        Support {
            point: DVec3::ZERO,
            normal: DVec3::Y,
            velocity: DVec3::ZERO,
            compression: 0.,
            grip: 1.,
            surface: ColliderHandle::invalid(),
            other: None,
        }
    }

    #[test]
    fn damage_releases_both_ends_of_anti_roll_bar() {
        let spec = VehicleSpec::default();
        let mut wheels = [WheelState::default(); 4];
        wheels[0].compression = -0.1;
        let mut suspension = [Suspension::default(); MAX_WHEELS];
        let mut contacts = [None; MAX_WHEELS];
        contacts[0] = Some(support());
        let preload = [3500.; MAX_WHEELS];
        let broken = (1, &[0.; MAX_WHEELS]);
        let travel = solve(
            &spec,
            &preload,
            &wheels,
            &mut suspension,
            &mut contacts,
            true,
            broken,
        );
        assert!(contacts[0].is_none());
        assert_eq!(travel[0], 0.);
        assert_eq!(
            travel[1],
            Suspension::default().free(&spec.wheels[1], 0., preload[1], 0., 0.)
        );
        let mut travel = [0.; MAX_WHEELS];
        travel[0] = -0.1;
        assert_eq!(load(&spec, 0, &travel, 3500., support(), broken), 0.);
        assert_eq!(load(&spec, 1, &travel, 3500., support(), broken), 3500.);
        // A connected wheel at full droop still loads its peer.
        assert!(load(&spec, 1, &travel, 3500., support(), (0, broken.1)) > 3500.);
    }

    #[test]
    fn damage_failed_shock_changes_only_local_damping_and_rebound() {
        let spec = VehicleSpec::default();
        let travel = [0.; MAX_WHEELS];
        let mut shocks = [0.; MAX_WHEELS];
        shocks[0] = 1.;
        let on_road = |i, speed: f64| {
            let mut hit = support();
            hit.velocity.y = -speed;
            load(&spec, i, &travel, 3500., hit, (0, &shocks))
        };
        assert_eq!(on_road(0, 0.), on_road(1, 0.));
        assert!(on_road(0, 0.5) < on_road(1, 0.5));
        assert!(on_road(0, -0.5) > on_road(1, -0.5));
        // Release a compressed wheel with zero external preload, so a
        // rebound past equilibrium depends only on the damper.
        let bounce = |loss| {
            let mut damper = Suspension::default();
            let mut x = 0.06;
            let mut low = 0_f64;
            for _ in 0..48 {
                x = damper.step(&spec.wheels[0], x, 0., 0., None, loss);
                low = low.min(x);
            }
            low
        };
        println!(
            "rebound · healthy {:.5} m, broken {:.5} m",
            bounce(0.),
            bounce(1.)
        );
        assert!(bounce(1.) < bounce(0.) - 0.005);
    }
}
