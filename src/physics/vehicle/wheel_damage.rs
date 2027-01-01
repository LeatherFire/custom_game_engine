//! Damage is driven by the accepted chassis impulse. Pressure and alignment
//! belong to the mounted corner. Rubber follows the road and bent metal rolls.
use super::*;
use glam::{Vec2, Vec4};

impl WheelState {
    pub(super) fn rolling_radius(&self, w: &Wheel) -> f64 {
        w.radius * (1. - 0.205 * (1. - self.pressure))
    }

    pub(super) fn grip_factor(&self) -> f64 {
        1. - 0.54 * (1. - self.pressure) - 0.12 * self.rim_damage
    }

    pub(super) fn extra_drag(&self) -> f64 {
        0.086 * (1. - self.pressure) + 0.024 * self.rim_damage
    }
}

// Allocate only on a real hit. At most one record per mounted wheel.
#[derive(Default)]
pub(super) struct Tyres(Vec<Corner>);
struct Corner {
    index: usize,
    stress: f64,
    target: f64,
    buckle: Vec2,
    drawn: Option<[Vec4; 2]>,
    previous: Vec2,
    first: bool,
}

impl Tyres {
    pub(super) fn release(&mut self, index: usize) {
        self.0.retain(|c| c.index != index);
    }

    pub(super) fn advance(&self, wheels: &mut [WheelState]) {
        for corner in &self.0 {
            let s = &mut wheels[corner.index];
            // Full collapse in about a third of a second. The suspension
            // can follow the receding contact patch without a teleport.
            s.pressure = (s.pressure - 3. * STEP).max(corner.target);
        }
    }

    pub(super) fn strike(
        &mut self,
        spec: &VehicleSpec,
        wheels: &mut [WheelState],
        detached: &[usize],
        hit: &damage::Hit,
        strength: f64,
    ) -> u16 {
        let axis = hit.direction.abs().max_position();
        if axis == 1 {
            return 0;
        }
        // One bit per corner reached by THIS impulse, independent of the
        // vehicle's total damage or any marks left by an earlier impact.
        const { assert!(MAX_WHEELS <= u16::BITS as usize) };
        let mut affected = 0;
        let front_or_rear = axis == 2;
        let half_track = spec.size[0] * 0.5;
        for (index, (w, s)) in spec.wheels.iter().zip(wheels).enumerate() {
            if detached.contains(&index) || !hit.reaches_side(spec.size[0], w.center[0]) {
                continue;
            }
            let hub = DVec3::from_array(w.center) + DVec3::Y * s.compression;
            let d = hit.point - hub;
            // A broad end impact can reach both corners of the near axle.
            // A side impact travels a much shorter way across the track.
            let (depth, across) = if front_or_rear {
                (
                    d.z.abs() / (3. * w.radius + 0.15 * spec.size[2]),
                    d.x.abs() / (1.7 * half_track),
                )
            } else {
                (
                    d.x.abs() / (w.width + 0.42 * half_track),
                    d.z.abs() / (2.4 * w.radius),
                )
            };
            let high = (d.y.abs() / w.radius - 0.7).max(0.);
            let local = strength
                * (1. - depth.powi(4)).max(0.)
                * (1. - across * across).max(0.)
                * (1. - high * high).max(0.);
            if local < 0.065 {
                continue;
            }
            affected |= 1 << index;
            let corner = match self.0.iter_mut().find(|c| c.index == index) {
                Some(c) => c,
                None => {
                    self.0.push(Corner {
                        index,
                        stress: 0.,
                        target: 1.,
                        buckle: Vec2::ZERO,
                        drawn: None,
                        previous: Vec2::ZERO,
                        first: true,
                    });
                    self.0.last_mut().unwrap()
                }
            };
            corner.stress = (corner.stress + local).min(1.);
            corner.target = (1. - (corner.stress - 0.105) / 0.158).clamp(0., 1.);
            let rim = ((corner.stress - 0.145) / 0.42).clamp(0., 1.);
            if rim > s.rim_damage {
                let rotation = DQuat::from_rotation_y(-s.steer)
                    * DQuat::from_rotation_x(-s.angle)
                    * DQuat::from_rotation_y(if w.flip { PI } else { 0. });
                let p = rotation.inverse() * d;
                corner.buckle = Vec2::new(p.y as f32, p.z as f32).normalize_or(Vec2::Y);
                s.rim_damage = rim;
            }
            // Toe changes the contact frame itself. No artificial force or
            // camera shake. Side strikes bend inwards, end strikes outwards.
            let side = if hub.x < 0. { -1. } else { 1. };
            let sign = if front_or_rear { side } else { -side };
            let delta = (local - 0.105).max(0.) * sign * 0.24;
            let toe = (s.toe_offset + delta).clamp(-0.14, 0.14);
            s.steer += toe - s.toe_offset;
            s.toe_offset = toe;
        }
        affected
    }

    // A negative one is outside the R09 press range (minimum radius 4 cm).
    // Store the local ground vector separately from the rotating rim dent.
    pub(super) fn present(
        &mut self,
        spec: &VehicleSpec,
        state: &Telemetry,
        last: &[WheelState],
        alpha: f64,
        rendered_rotation: impl Fn(usize) -> DQuat,
    ) -> bool {
        let mut changed = false;
        for c in &mut self.0 {
            let i = c.index;
            let w = &spec.wheels[i];
            let a = last[i];
            let b = state.wheels[i];
            let mut patch = Vec2::ZERO;
            if b.contact {
                // Follow the displayed pose, including interpolated chassis
                // pitch and roll, steering, spin, and mirrored wheel meshes.
                let down = rendered_rotation(i).inverse() * -DVec3::from_array(b.normal);
                let r = a.rolling_radius(w) + (b.rolling_radius(w) - a.rolling_radius(w)) * alpha;
                patch = Vec2::new(down.y as f32, down.z as f32).normalize_or_zero()
                    * (w.radius - r) as f32;
            }
            let rim = c.buckle * b.rim_damage as f32;
            let pair = [
                Vec4::new(patch.x, patch.y, w.radius as f32, -1.),
                Vec4::new(rim.x, rim.y, w.width as f32, -1.),
            ];
            c.first = c.drawn.is_none();
            let old = c
                .drawn
                .map_or(Vec2::ZERO, |pair| pair[0].truncate().truncate());
            changed |= c.drawn != Some(pair);
            c.drawn = Some(pair);
            c.previous = old;
        }
        changed
    }

    pub(super) fn display(
        &self,
        parts: &[WheelParts],
        entity: Entity,
    ) -> Option<([Vec4; 2], bool, [f32; 2])> {
        let corner = self
            .0
            .iter()
            .find(|c| parts.get(c.index).is_some_and(|p| p.wheel == entity))?;
        Some((corner.drawn?, corner.first, corner.previous.to_array()))
    }
}
