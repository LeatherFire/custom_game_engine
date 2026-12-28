//! Use the same post-assist rack angle as the wheel solver, the speed
//! measured after integration, and the engaged (not requested) gear.
use super::*;
use crate::vehicle::{VehicleDial, VehicleInstruments};

#[derive(Default)]
pub(super) struct Instruments {
    pub entities: Vec<Entity>,
    pub(super) steering: [f64; 2],
    pub(super) previous_speed: f64,
}

impl Instruments {
    pub fn reset(&mut self) {
        self.steering = [0.; 2];
        self.previous_speed = 0.;
    }
    pub fn sample(&mut self, speed: f64, rack: f64, max_steer: f64) {
        self.previous_speed = speed;
        let position = if max_steer > 0. {
            (rack / max_steer).clamp(-1., 1.)
        } else {
            0.
        };
        self.steering = [self.steering[1], position];
    }
}

impl Rig {
    pub(super) fn draw_instruments(
        &self,
        objects: &mut World,
        pos: DVec3,
        q: DQuat,
        origin: DVec3,
        alpha: f64,
    ) -> bool {
        let Some(VehicleInstruments {
            steering_wheel,
            speedometer,
            full_scale_mps,
            selector,
        }) = &self.spec.instruments
        else {
            return false;
        };
        let cluster = &self.instruments;
        // VehicleSpec::instrument_models defines the contiguous ID order.
        let mut entities = cluster.entities.iter();
        let mut changed = false;
        let mut place = |offset: [f64; 3], rotation: DQuat| {
            let pivot = pos + q * DVec3::from_array(offset);
            let m = Mat4::from_rotation_translation(
                (q * rotation).as_quat(),
                (pivot - origin).as_vec3(),
            );
            let e = *entities.next().expect("Missing instrument entity");
            let mut obj = objects.get::<&mut Object>(e).unwrap();
            changed |= obj.transform != m;
            obj.position = pivot;
            obj.transform = m;
        };
        let mut dial = |d: &VehicleDial, amount: f64| {
            // Interpolate travel before rotation. A steering wheel can
            // make several revolutions between full left and full right.
            let axis = DVec3::from_array(d.axis).normalize();
            place(
                d.pivot,
                DQuat::from_axis_angle(axis, d.angle_deg.to_radians() * amount),
            );
        };
        let lerp = |a: f64, b: f64| a + (b - a) * alpha;
        if let Some(wheel) = steering_wheel {
            dial(wheel, lerp(cluster.steering[0], cluster.steering[1]));
        }
        if let Some(needle) = speedometer {
            let speed = lerp(cluster.previous_speed, self.state.speed).abs();
            dial(needle, (speed / full_scale_mps).min(1.));
        }
        if let Some(strip) = selector {
            let position = match self.state.gear {
                -1 => strip.reverse,
                0 => strip.neutral,
                _ => strip.drive,
            };
            place(position, DQuat::IDENTITY);
        }
        debug_assert!(entities.next().is_none());
        changed
    }
}
