//! Wheel angular momentum and a combined slip contact patch. Velocity and
//! force are in the ground tangent frame, positive along the rolling direction.
use super::{Drive, STEP, VehicleSpec, Wheel, WheelState};
use std::f64::consts::PI;
// Match the libm implementation used by Rapier's enhanced-determinism.
// Platform atan/tan/hypot differ in the last bits, amplified by slip control.
use rapier3d_f64::na::{ComplexField, RealField};

// At walking speeds a locked tread can transmit force at zero velocity.
// Integrate the small tangential deflection in the contact frame. Limit it by
// both tyre capacity and available brake torque; never pin the rigid body.
#[derive(Clone, Copy, Default)]
pub(super) struct Rest {
    surface: Option<super::ColliderHandle>,
    offset: [f64; 2],
}
impl Rest {
    pub(super) fn update(&mut self, surface: Option<super::ColliderHandle>) {
        if self.surface != surface || surface.is_none() {
            *self = Self {
                surface,
                offset: [0.; 2],
            };
        }
    }
    fn relax(&mut self, i: usize, speed: f64, inverse_mass: f64, limit: f64, blend: f64) -> f64 {
        let stiffness = 24_f64.powi(2) / inverse_mass;
        let bound = limit / stiffness;
        self.offset[i] = (self.offset[i] + speed * STEP * blend).clamp(-bound, bound);
        (-self.offset[i] * stiffness - 42. * speed / inverse_mass).clamp(-limit, limit)
    }
}
pub(super) struct Patch {
    pub forward: f64,
    pub side: f64,
    pub brake: f64,
    pub torque: f64,
    pub load: f64,
    pub grip: f64,
}

fn brake(value: f64, amount: f64) -> f64 {
    value - value.clamp(-amount, amount)
}

pub(super) fn solve(
    s: &VehicleSpec,
    w: &Wheel,
    control: Drive,
    state: &mut WheelState,
    p: Patch,
    rest: &mut Rest,
) {
    let speed = p.forward;
    let inv_i = 2. / (w.mass * w.radius.powi(2));
    // Bending the rim does not remove rotating mass. Keep the same
    // moment of inertia as the driveline but shorten the rolling lever.
    let radius = state.rolling_radius(w);
    let effective = s.wheels.len() as f64 / s.mass;
    let omega = state.angular_speed;
    let denominator = speed.abs().max(1.4);
    let slip = (omega * radius - speed) / denominator;
    let slip_angle = RealField::atan2(p.side, denominator);
    let peak = p.load * p.grip;
    let drive_slip = slip * p.torque.signum();
    let stopping = -slip * speed.signum();
    let abs = s.abs && p.brake > 0. && speed.abs() > 2. && stopping > w.slip_peak && peak > 0.;
    // Steering consumes part of the friction circle. Rear drive must leave
    // enough lateral grip to follow the front axle even before wheelspin.
    // No steering override, pose correction, or assistance in the air.
    let powered = s.traction_control
        && p.torque.abs() > 1.
        && peak > 0.
        && p.torque * control.throttle > 0.
        && control.handbrake == 0.;
    let corner = if powered {
        let lateral = (slip_angle.abs() / w.corner_peak_deg.to_radians()).min(1.);
        let capacity = peak * radius * (1. - lateral * lateral).sqrt();
        // Do not change the straight-line clutch launch on low or split grip.
        let mix = ((lateral - 0.1) * 3.).clamp(0., 1.);
        p.torque + mix * (p.torque.clamp(-capacity, capacity) - p.torque)
    } else {
        p.torque
    };
    let spinning =
        s.traction_control && p.torque.abs() > 1. && drive_slip > w.slip_peak && peak > 0.;
    let tc = spinning || (corner - p.torque).abs() > 0.1;
    let torque = if spinning {
        let limit = (peak * radius
            - (drive_slip - w.slip_peak) * denominator / (radius * inv_i * STEP) * 0.45)
            .max(0.);
        corner.clamp(-limit, limit)
    } else {
        corner
    };
    // Release brake pressure when wheel speed falls behind the target
    // slip. In particular, after a jump a locked wheel must spin back up
    // using road torque instead of staying locked at a fixed pressure.
    let service = if abs {
        let recovery = (stopping - w.slip_peak) * denominator / (radius * inv_i * STEP);
        (peak * radius * 0.94 - recovery * 0.45).clamp(0., p.brake * w.brake_torque)
    } else {
        p.brake * w.brake_torque
    };
    let brake_torque = service.max(control.handbrake * w.handbrake_torque);
    let free = omega + torque * STEP * inv_i;
    let slowed = brake(free, brake_torque * STEP * inv_i);
    let mut fx = 0.;
    let mut fy = 0.;
    if peak > 1e-6 {
        // Backward Euler solves the wheel and chassis response in the same
        // step. Treat a held brake as a constraint until the tyre can unlock it.
        let compliance = denominator * w.slip_peak / peak + STEP * effective;
        let locked = -speed / compliance;
        let holding =
            (free / (inv_i * STEP) - locked.clamp(-peak, peak) * radius).abs() <= brake_torque;
        fx = if holding {
            locked
        } else {
            (slowed * radius - speed) / (compliance + STEP * inv_i * radius.powi(2))
        };
        fy = -p.side
            / (denominator
                * ComplexField::tan(w.corner_peak_deg.to_radians())
                * (1. + (1. - state.pressure) * 0.7)
                / peak
                + STEP * effective);
        let contact_speed = ComplexField::hypot(speed, p.side).max((omega * radius).abs());
        // Limit the static patch to the final centimetres of a stop.
        // A moving locked wheel is sliding and cannot store static deflection.
        let blend = ((0.3 - contact_speed) / 0.20).clamp(0., 1.);
        if blend > 0. {
            let cap = ((brake_torque - torque.abs()) / radius).clamp(0., peak);
            if holding && cap > 0. {
                fx += blend * (rest.relax(0, speed, effective, cap, blend) - fx);
            } else {
                rest.offset[0] = 0.;
            }
            fy += blend * (rest.relax(1, p.side, effective, peak, blend) - fy);
        } else {
            rest.offset = [0.; 2];
        }
        let demand = ComplexField::hypot(fx, fy) / peak;
        if demand > 1. {
            // Friction circle: locking a tyre also loses steering authority.
            let sliding = 0.8 + 0.2 / (1. + (demand - 1.) * 0.42);
            fx *= sliding / demand;
            fy *= sliding / demand;
        }
    }
    if peak <= 1e-6 {
        rest.offset = [0.; 2];
    }
    let rolling = (s.rolling + state.extra_drag()) * p.load * radius;
    let new = brake(
        free - fx * radius * STEP * inv_i,
        (brake_torque + rolling) * STEP * inv_i,
    )
    .clamp(-3000., 3000.);
    state.angle = (state.angle + (omega + new) * 0.5 * STEP + PI).rem_euclid(PI * 2.) - PI;
    state.angular_speed = new;
    state.load = p.load;
    state.slip = if state.contact { slip } else { 0. };
    state.slip_angle = if state.contact { slip_angle } else { 0. };
    state.grip = p.grip;
    state.longitudinal = fx;
    state.lateral = fy;
    state.drive_torque = torque;
    state.brake_torque = brake_torque;
    state.abs = abs;
    state.traction_control = tc;
}
