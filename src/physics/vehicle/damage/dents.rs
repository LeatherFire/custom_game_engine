//! A press in the rest space of a mesh survives opening, separation, spin
//! and origin shifts. Only a new impact can change the two stored presses.
use super::*;
use crate::vehicle::{Breakaway, VehiclePanel};
use glam::Vec4;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Dents {
    marks: HashMap<Entity, [Vec4; 2]>,
    last_drawn: u32,
    first_frame: bool,
    // Fixed-step damped motion, shared by the lower lip and its trim.
    // No extra bodies, joints or update work after settling.
    remaining: u8,
    display: [f32; 2],
}

// Rigid instances never use the two vegetation vectors. A negative W (plant
// flutter is nonnegative) tags a dent. Integer part: centimetres * 8 + inward
// axis and sign. Fraction: 0..0.875 severity. See geometry.wgsl.
fn press(center: DVec3, inward: DVec3, radius: f64, severity: f64) -> Vec4 {
    let axis = inward.abs().max_position();
    let side = axis * 2 + usize::from(inward[axis] < 0.);
    let cm = (radius * 100.).round().clamp(4., 300.);
    center
        .as_vec3()
        .extend(-(cm * 8. + side as f64 + severity.clamp(0., 1.) * 0.875) as f32)
}

fn force(v: Vec4) -> f32 {
    (-v.w).fract()
}

const SETTLE: u8 = 90;
impl Dents {
    pub(super) fn advance(&mut self) {
        self.remaining = self.remaining.saturating_sub(1);
    }

    fn present(&mut self) -> bool {
        let now = if self.remaining == 0 {
            0.
        } else {
            let t = f32::from(SETTLE - self.remaining) * STEP as f32;
            -(-8. * t).exp() * (25. * t).cos()
        };
        self.display = [now, self.display[0]];
        self.display[0] != self.display[1]
    }

    fn add(&mut self, e: Entity, value: Vec4) {
        let pair = self.marks.entry(e).or_default();
        // A second blow to the same spot deepens it rather than erasing
        // damage on the opposite side. Retain the two strongest regions.
        for mark in pair.iter_mut() {
            if mark.w < 0.
                && mark.truncate().distance_squared(value.truncate()) < 0.01
                && (-mark.w as u32) % 8 == (-value.w as u32) % 8
            {
                let size = (-mark.w).floor().max((-value.w).floor());
                mark.w = -(size + (force(*mark) + force(value)).min(0.875));
                return;
            }
        }
        let i = usize::from(force(pair[0]) > force(pair[1]));
        if force(value) > force(pair[i]) {
            pair[i] = value;
        }
    }

    // Buckle the released sheet across its thin axis. Project the hit into
    // the panel, including on secondary parts thrown free by a blast.
    pub(super) fn fold(
        &mut self,
        panel: &Panel,
        spec: &VehiclePanel,
        p: &Breakaway,
        hit: &Hit,
        amount: f64,
    ) {
        let size = DVec3::from_array(p.size);
        let center = DVec3::from_array(p.center);
        let pivot = DVec3::from_array(spec.pivot);
        let local = panel.local_rotation(spec).inverse() * (hit.point - pivot);
        let axis = size.min_position();
        let mut offset = (local - (center - pivot)).clamp(-size * 0.29, size * 0.29);
        offset[axis] = 0.;
        let mut dir = DVec3::ZERO;
        dir[axis] = if axis == 1 || center[axis] < 0. {
            1.
        } else {
            -1.
        };
        let radius = size.max_element() * (0.38 + 0.19 * amount);
        let mark = press(center - pivot + offset, dir, radius, 0.52 + 0.48 * amount);
        for e in panel.entities() {
            self.add(e, mark);
        }
    }

    pub(super) fn rim(&mut self, entity: Entity, wheel: &Wheel, local: DVec3, amount: f64) {
        let edge = DVec3::new(0., local.y, local.z).normalize_or(DVec3::Y);
        self.add(
            entity,
            press(
                edge * wheel.radius * 0.8,
                -edge,
                wheel.radius * 1.06,
                amount,
            ),
        );
    }
}

impl Crash {
    pub(super) fn stamp(
        &mut self,
        root: Entity,
        spec: &VehicleSpec,
        panels: &[Panel],
        hit: &Hit,
        strength: f64,
    ) {
        let r = (spec.size[0] * (0.23 + 0.53 * strength.sqrt())).clamp(0.18, 2.);
        let severity = strength.sqrt();
        if hit.direction.abs().max_position() == 2 && severity > 0.48 {
            self.dents.remaining = SETTLE;
        }
        self.dents
            .add(root, press(hit.point, -hit.direction, r, severity));
        for (i, (panel, p)) in panels.iter().zip(&spec.panels).enumerate() {
            if self.panel(i) {
                continue;
            }
            // Fixed shell, grille etc. can also be separate vehicle panels.
            let to_local = panel.local_rotation(p).inverse();
            let center = to_local * (hit.point - DVec3::from_array(p.pivot));
            if let Some(part) = spec
                .damage
                .as_ref()
                .and_then(|d| d.panels.iter().find(|b| b.id == p.id))
            {
                let relative = center + DVec3::from_array(p.pivot) - DVec3::from_array(part.center);
                if (relative.abs() - DVec3::from_array(part.size) * 0.5)
                    .max(DVec3::ZERO)
                    .length_squared()
                    > r * r
                {
                    continue;
                }
            }
            let mark = press(center, to_local * -hit.direction, r, severity);
            for entity in panel.entities() {
                self.dents.add(entity, mark);
            }
        }
    }
}

impl Physics {
    // Multiple fixed steps may precede one presentation. Invalidate cached
    // geometry even when interpolation has not moved the chassis yet.
    pub(crate) fn prepare_dents(&mut self, objects: &World) -> (bool, bool) {
        let (mut any, mut changed) = (false, false);
        let alpha = (self.bank / STEP).clamp(0., 1.);
        for rig in self.vehicles.values_mut() {
            let marks = &mut rig.crash.dents;
            if marks.marks.is_empty() {
                continue;
            }
            let hits = rig.state.damage.as_ref().unwrap().hits;
            any = true;
            changed |= rig
                .crash
                .tyres
                .present(&rig.spec, &rig.state, &rig.previous, alpha, |i| {
                    objects
                        .get::<&Object>(rig.parts[i].wheel)
                        .unwrap()
                        .rigid_rotation()
                });
            changed |= marks.present() | (hits != marks.last_drawn);
            marks.first_frame = marks.last_drawn == 0;
            marks.last_drawn = hits;
        }
        (any, changed)
    }
    pub(crate) fn dents(&self, id: u32, entity: Entity) -> Option<([Vec4; 2], bool, [f32; 2])> {
        let rig = self.vehicles.get(&id)?;
        let dents = &rig.crash.dents;
        if let Some(pair) = dents.marks.get(&entity) {
            return Some((*pair, dents.first_frame, dents.display));
        }
        rig.crash.tyres.display(&rig.parts, entity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loose_bumper_rebounds_then_settles_without_a_render_clock() {
        let mut marks = Dents {
            remaining: SETTLE,
            ..Default::default()
        };
        assert!(marks.present());
        assert_eq!(marks.display, [-1., 0.]);
        assert!(!marks.present());
        for _ in 0..15 {
            marks.advance();
        }
        assert!(marks.present());
        assert!(marks.display[0] > 0.3 && marks.display[1] == -1.);
        for _ in 0..120 {
            marks.advance();
        }
        assert!(marks.present());
        assert!(!marks.present());
        assert_eq!(marks.display, [0.; 2]);
    }
    #[test]
    fn dent_encoding_preserves_axis_radius_and_two_persistent_zones() {
        let mut objects = World::new();
        let id = objects.spawn(());
        let mut d = Dents::default();
        for (i, dir) in [
            DVec3::X,
            -DVec3::X,
            DVec3::Y,
            -DVec3::Y,
            DVec3::Z,
            -DVec3::Z,
        ]
        .into_iter()
        .enumerate()
        {
            let v = press(dir, dir, 1.37, 0.6);
            assert_eq!((-v.w) as u32, 137 * 8 + i as u32);
            assert!((force(v) / 0.875 - 0.6).abs() < 0.001);
        }
        for (p, s) in [
            (DVec3::Z, 0.4),
            (-DVec3::Z, 0.7),
            (DVec3::Z, 0.5),
            (DVec3::X, 0.3),
        ] {
            d.add(id, press(p, -p, 1., s));
        }
        let [a, b] = d.marks[&id];
        assert_eq!([a.truncate(), b.truncate()], [Vec3::Z, -Vec3::Z]);
        assert!((force(a) / 0.875 - 0.9).abs() < 0.001);
    }
}
