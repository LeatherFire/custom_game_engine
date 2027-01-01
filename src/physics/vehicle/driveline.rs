//! The clutch transfers equal and opposite angular impulses. Wheel speeds
//! feed the crank even when the body has left the road.
use super::STEP;
use crate::vehicle::{Differential, Drive, MAX_WHEELS, VehicleSpec, WheelState};
use std::f64::consts::{PI, TAU};

const RPM: f64 = 60. / TAU;
const _: () = assert!(MAX_WHEELS <= u16::BITS as usize);
pub(super) struct Powertrain {
    omega: f64,
    gear: i8,
    pending: i8,
    remaining: f64,
    hold: f64,
    steering: f64,
    grounded_for: f64,
    shares: [f64; MAX_WHEELS],
    capacity: f64,
    pub(super) detached: u16,
    pub(super) output: f64,
    pub(super) gearbox_loss: f64,
}
pub(super) struct Output {
    pub load: f64,
    pub torque: [f64; MAX_WHEELS],
    pub brake: f64,
    pub steer: f64,
}
impl Powertrain {
    fn factory_split(spec: &VehicleSpec) -> [f64; MAX_WHEELS] {
        let mut shares = [0.; MAX_WHEELS];
        let front = spec
            .wheels
            .iter()
            .filter(|w| w.driven && w.axle == 0)
            .count();
        let rear = spec
            .wheels
            .iter()
            .filter(|w| w.driven && w.axle != 0)
            .count();
        let split = if front == 0 {
            0.
        } else if rear == 0 {
            1.
        } else {
            spec.transmission.front_split
        };
        for (i, w) in spec.wheels.iter().enumerate() {
            if w.driven {
                shares[i] = if w.axle == 0 {
                    split / front as f64
                } else {
                    (1. - split) / rear as f64
                };
            }
        }
        shares
    }
    pub fn new(spec: &VehicleSpec) -> Self {
        Self {
            omega: spec.engine.idle_rpm / RPM,
            gear: 1,
            pending: 1,
            remaining: 0.,
            hold: 0.,
            steering: 0.,
            grounded_for: 0.,
            shares: Self::factory_split(spec),
            capacity: 1.,
            detached: 0,
            output: 1.,
            gearbox_loss: 0.,
        }
    }
    /// Rebuild the torque path only on release. Debris and airborne wheels
    /// are distinct: an airborne wheel still has inertia and a half-shaft.
    pub(super) fn detach(&mut self, spec: &VehicleSpec, index: usize) {
        self.detached |= 1 << index;
        let factory = Self::factory_split(spec);
        if factory[index] == 0. {
            return;
        }
        self.grounded_for = 0.;
        let t = &spec.transmission;
        self.shares.fill(0.);
        for (i, w) in spec.wheels.iter().enumerate() {
            if factory[i] == 0. || self.detached & (1 << i) != 0 {
                continue;
            }
            let (mut ends, mut live) = (0, 0);
            for (j, other) in spec.wheels.iter().enumerate() {
                if other.axle == w.axle && factory[j] != 0. {
                    ends += 1;
                    if self.detached & (1 << j) == 0 {
                        live += 1;
                    }
                }
            }
            // A free output unloads an open axle. A limited slip clutch
            // can carry at most its configured fraction of axle torque.
            let retention = if ends == live {
                1.
            } else {
                match t.differential {
                    Differential::Open => 0.,
                    Differential::LimitedSlip => t.bias,
                    Differential::Locked => 1.,
                }
            };
            self.shares[i] = factory[i] * retention * ends as f64 / live as f64;
        }
        // Use normalized weights for angular speed, gear selection and
        // inertia. Lost torque capacity must never scale the speed sensor.
        let total = self.shares.iter().sum::<f64>();
        self.capacity = total;
        if total > 0. {
            for share in &mut self.shares {
                *share /= total;
            }
            if t.differential == Differential::Locked {
                self.capacity = 1.;
            }
        }
    }
    pub fn rpm(&self) -> f64 {
        self.omega * RPM
    }
    pub fn gear(&self) -> i8 {
        self.gear
    }
    pub fn shifting(&self) -> bool {
        self.remaining > 0.
    }
    fn shift(&mut self, gear: i8, delay: f64) {
        if self.pending == gear {
            return;
        }
        self.pending = gear;
        self.remaining = delay;
        self.hold = delay + 0.32;
        if delay == 0. {
            self.gear = gear;
        }
    }
    /// Lock all driven shafts after the road, brake and engine impulses.
    /// Project to the shared angular speed, conserving angular momentum
    /// even for unequal wheel inertias. Free rolling wheels do not participate.
    pub fn couple(&self, s: &VehicleSpec, wheels: &mut [WheelState]) {
        if s.transmission.differential != Differential::Locked {
            return;
        }
        let mut angular_momentum = 0.;
        let mut inertia = [0.; MAX_WHEELS];
        for (i, w) in s.wheels.iter().enumerate() {
            if self.shares[i] > 0. {
                inertia[i] = 0.5 * w.mass * w.radius * w.radius;
                angular_momentum += inertia[i] * wheels[i].angular_speed;
            }
        }
        let total = inertia.iter().sum::<f64>();
        if total == 0. {
            return;
        }
        let speed = angular_momentum / total;
        for (i, w) in wheels.iter_mut().enumerate() {
            if inertia[i] == 0. {
                continue;
            }
            let delta = speed - w.angular_speed;
            w.drive_torque += delta * inertia[i] / STEP;
            w.angle = (w.angle + delta * STEP * 0.5 + PI).rem_euclid(TAU) - PI;
            w.angular_speed = speed;
        }
    }
    pub fn step(
        &mut self,
        s: &VehicleSpec,
        control: Drive,
        velocity: f64,
        wheels: &[WheelState],
    ) -> Output {
        let t = &s.transmission;
        let e = &s.engine;
        let limit = s.max_steer_deg.to_radians() / (1. + s.speed_sensitivity * velocity * velocity);
        self.steering +=
            (control.steer - self.steering).clamp(-s.steer_rate * STEP, s.steer_rate * STEP);
        self.hold = (self.hold - STEP).max(0.);
        if self.remaining > 0. {
            self.remaining = (self.remaining - STEP).max(0.);
            if self.remaining == 0. {
                self.gear = self.pending;
            }
        }
        let mut throttle = control.throttle.abs();
        let mut brake = control.brake;
        let rpm = self.rpm();
        let mut gear = self.gear;
        // Spinning unloaded wheels do not indicate road speed. Keep the current
        // automatic ratio over crests and let the limiter control airborne rpm.
        let coupled_share = wheels
            .iter()
            .zip(&s.wheels)
            .enumerate()
            .filter(|(_, (x, w))| {
                w.driven && x.contact && x.load > 1. && x.slip.abs() < w.slip_peak * 1.8
            })
            .map(|(i, _)| self.shares[i])
            .sum::<f64>();
        let connected = coupled_share > 0.5 && self.gearbox_loss < 1.;
        // A single loaded tyre after landing is not a settled driveline.
        // Give the wheel speed time to converge before selecting a taller gear.
        self.grounded_for = if connected {
            (self.grounded_for + STEP).min(1.)
        } else {
            0.
        };
        if let Some(request) = control.gear {
            gear = request;
        } else if t.automatic {
            if control.throttle < -0.01 {
                gear = -1;
            } else if control.throttle > 0.01 && gear <= 0 {
                gear = 1;
            } else if gear > 0 && connected && !self.shifting() && self.hold <= 0. {
                // A sliding wheel during ABS or a spinning half-axle on split
                // grip is a poor shift sensor. Cross-check the measured engine
                // rpm with the rolling rpm of this gear at chassis speed.
                let radius_inv = s
                    .wheels
                    .iter()
                    .enumerate()
                    .map(|(i, w)| self.shares[i] / wheels[i].rolling_radius(w))
                    .sum::<f64>();
                let rolling_rpm =
                    velocity.abs() * radius_inv * t.final_drive * t.ratios[gear as usize - 1] * RPM;
                if rpm >= t.up_rpm
                    && rolling_rpm > t.up_rpm * 0.72
                    && (gear as usize) < t.ratios.len()
                    && self.grounded_for >= 0.10
                    && brake == 0.
                    && throttle > 0.01
                {
                    gear += 1;
                } else if gear > 1 && rpm < t.down_rpm && rolling_rpm < t.down_rpm * 1.08 {
                    gear -= 1;
                }
            }
        }
        if (gear < 0 && velocity > 0.55) || (gear > 0 && velocity < -0.55) {
            // Direction changes are braked to a stop before engaging.
            brake = brake.max(throttle);
            throttle = 0.;
        } else if !self.shifting() {
            self.shift(gear, t.shift_time + 0.38 * self.gearbox_loss);
        }
        let ratio = t.final_drive
            * match self.gear {
                -1 => -t.reverse,
                0 => 0.,
                g => t.ratios[g as usize - 1],
            };
        let cut = self.shifting() || rpm >= e.max_rpm;
        let open = if cut { 0. } else { throttle * self.output };
        let drag = e.braking * (rpm / e.max_rpm) * (1. - open);
        let input = open * e.torque(rpm) - drag;
        let idle = e.idle_rpm / RPM;
        let free = (self.omega + STEP * input / e.inertia).max(idle);
        let mut shaft = 0.;
        let mut inverse = 0.;
        for (i, w) in s.wheels.iter().enumerate() {
            shaft += self.shares[i] * wheels[i].angular_speed;
            inverse += self.shares[i].powi(2) / (0.5 * w.mass * w.radius * w.radius);
        }
        // Solve the clutch and reflected wheel inertia implicitly. At idle
        // disengage progressively so a stationary car needs no parking impulse.
        let engagement = if self.shifting() || ratio == 0. {
            0.
        } else {
            (1. - control.clutch) * ((shaft * ratio / idle).clamp(0., 1.).powi(2).max(throttle))
        };
        // Shaft slip is already represented by the clutch solver. Reduce
        // its transferable torque once so rpm and wheel force stay coupled.
        let bound = t.clutch_torque * engagement * self.capacity * (1. - self.gearbox_loss);
        let mut clutch = ((free - shaft * ratio)
            / (STEP * (e.inertia.recip() + ratio * ratio * inverse * t.efficiency) + 0.015))
            .clamp(-bound, bound);
        if clutch > 0. {
            clutch = clutch.min((free - idle) * e.inertia / STEP);
        }
        self.omega = (free - clutch * STEP / e.inertia).clamp(idle, e.max_rpm / RPM * 1.03);
        let total = clutch * ratio * t.efficiency;
        let mut torque = self.shares.map(|v| v * total);
        if t.differential == Differential::LimitedSlip {
            // Bias a limited-slip axle toward the slower wheel without
            // changing total signed torque.
            for (i, a) in s.wheels.iter().enumerate() {
                if self.shares[i] <= 0. {
                    continue;
                }
                for (j, b) in s.wheels.iter().enumerate().skip(i + 1) {
                    if self.shares[j] <= 0. || a.axle != b.axle {
                        continue;
                    }
                    let inv =
                        2. / (a.mass * a.radius * a.radius) + 2. / (b.mass * b.radius * b.radius);
                    let equalise =
                        (wheels[j].angular_speed - wheels[i].angular_speed) / (STEP * inv);
                    let limit = total.abs() * t.bias * self.shares[i].min(self.shares[j]);
                    let transfer = (equalise * 0.32).clamp(-limit, limit);
                    torque[i] += transfer;
                    torque[j] -= transfer;
                }
            }
        }
        Output {
            // Combustion and delivered torque both contribute to exhaust load.
            load: open * 0.7 + 0.3 * (clutch / e.torque(rpm).max(1.)).clamp(0., 1.),
            torque,
            brake,
            steer: self.steering * limit,
        }
    }
}

#[test]
fn shift_guard_uses_loaded_rolling_radii() {
    let spec = VehicleSpec::default();
    let t = &spec.transmission;
    let w = spec.wheels.iter().find(|w| w.driven).unwrap();
    // At the same road speed a flat axle can already be turning too fast
    // to accept a downshift. Hold measured engine RPM below the threshold.
    let velocity = t.down_rpm * w.radius / (t.final_drive * t.ratios[1] * RPM);
    for pressure in [1., 0.] {
        let mut drive = Powertrain::new(&spec);
        drive.gear = 2;
        drive.pending = 2;
        drive.omega = t.down_rpm * 0.9 / RPM;
        let wheels = vec![
            WheelState {
                pressure,
                contact: true,
                load: 2000.,
                ..Default::default()
            };
            spec.wheels.len()
        ];
        drive.step(&spec, Drive::default(), velocity, &wheels);
        assert_eq!(drive.pending, if pressure == 1. { 1 } else { 2 });
    }
}

#[cfg(test)]
mod tests;
