//! A press in the rest space of a mesh survives opening, separation, spin
//! and origin shifts. Allocate the bounded history only on damaged parts.
use super::*;
use crate::vehicle::{Breakaway, MAX_BODY_MARKS, VehiclePanel};
use glam::Vec4;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Dents {
    marks: HashMap<Entity, [Vec4; MAX_BODY_MARKS]>,
    initialized: bool,
    revised: bool,
    first_frame: bool,
    // Fixed-step damped motion, shared by the lower lip and its trim.
    // No extra bodies, joints or update work after settling.
    remaining: u8,
    display: [f32; 2],
}

// A negative W (plant flutter is nonnegative) tags a dent. Integer part:
// centimetres * 8 + inward axis and sign. Fraction: 0..0.875 severity.
fn press(center: DVec3, inward: DVec3, radius: f64, severity: f64) -> Vec4 {
    pack(
        center,
        inward,
        (radius * 100.).round().clamp(4., 300.) as u32,
        severity,
    )
}

fn pack(center: DVec3, inward: DVec3, code: u32, severity: f64) -> Vec4 {
    let axis = inward.abs().max_position();
    let side = axis * 2 + usize::from(inward[axis] < 0.);
    center
        .as_vec3()
        .extend(-(f64::from(code * 8) + side as f64 + severity.clamp(0., 1.) * 0.875) as f32)
}

fn force(v: Vec4) -> f32 {
    (-v.w).fract()
}

// Bit 12 selects a sweep up to 5 m either side of its midpoint. Bits
// 13..15 store its inclination or a roof flag and crease orientation.
const SCRATCH: u32 = 4096;
const LOAD: u32 = 8192;
const ORIENTATION: u32 = 3 << 14;

// A scratch can use all 500 cm. A stamp uses at most 200 cm, so two
// additional profiles fit in the unused part of the same nine-bit field.
// Keep 1..300 for rims, loose panels and the original spherical press.
// 301..400 and 401..500 encode the *base* radius in 2 cm increments.
// A narrow pole loads the metal more than a wall at the same impulse.
#[derive(Clone, Copy)]
struct Footprint {
    radius: f64,
    lateral: f64,
    gain: f64,
    code: u32,
}

fn radius_cm(code: u32) -> u32 {
    match code {
        401.. => (code - 400) * 2,
        301.. => (code - 300) * 2,
        _ => code,
    }
}

fn encode_radius(band: u32, cm: u32) -> u32 {
    if band == 0 {
        cm
    } else {
        band + cm.div_ceil(2).min(100)
    }
}

impl Hit {
    fn profile(&self, spec: &VehicleSpec, severity: f64) -> Footprint {
        let ratio = self.span / spec.size[0];
        let (lateral, gain, band) = if ratio < 0.25 {
            (0.64, 1.24, 300)
        } else if ratio >= 0.60 {
            (1.36, 0.76, 400)
        } else {
            (1., 1., 0)
        };
        let base = (spec.size[0] * (0.23 + 0.53 * severity)).clamp(0.18, 2.);
        let code = encode_radius(band, (base * 100.).round() as u32);
        Footprint {
            radius: radius_cm(code) as f64 * 0.01,
            lateral,
            gain,
            code,
        }
    }

    // Nominal depth of the press at its centre, without the fine ridges.
    // Mirror the roof cap and smooth saturation used in metal_shape.
    pub(in crate::physics::vehicle) fn footprint(
        &self,
        spec: &VehicleSpec,
        strength: f64,
    ) -> (f64, f64) {
        let severity = strength.sqrt();
        let p = self.profile(spec, severity);
        let travel = if self.direction.y > 0.7 {
            p.radius.min(0.53)
        } else {
            p.radius
        };
        let depth = 0.233 * travel * p.gain * severity;
        let depth = if depth > 0.26 {
            0.42 - 0.0256 / (depth - 0.10)
        } else {
            depth
        };
        (p.radius * p.lateral, depth)
    }
}

// Keep the crease aligned across panel seams. Project the sliding direction
// into the same signed basis as fold_axis in dents.wgsl. If a normal strike
// has no slip, use its obliquity, then the original position-based variant.
fn oriented(mut mark: Vec4, point: DVec3, travel: DVec3) -> Vec4 {
    let side = (-mark.w) as usize & 7;
    let axis = side >> 1;
    let sign = if side & 1 == 0 { 1. } else { -1. };
    let x = travel[(axis + 2) % 3] * sign;
    let y = travel[(axis + 1) % 3] * sign;
    let band = if x.abs().max(y.abs()) < 0.04 {
        (point.dot(DVec3::new(1.13, 2.3, 2.6)).round() as i32 & 3) as u32
    } else if x.abs() >= y.abs() {
        if x >= 0. { 0 } else { 3 }
    } else if y >= 0. {
        1
    } else {
        2
    };
    mark.w -= (band << 14) as f32;
    mark
}
// The lamp response starts at 0.21 (before glass fracture). Never let
// capacity pressure heal a broken light or pane by evicting its mark.
const OPTICAL_DAMAGE: f32 = 0.21 * 0.875;

fn stroke(start: DVec3, end: DVec3, inward: DVec3, strength: f64) -> Vec4 {
    let axis = inward.abs().max_position();
    let along = if axis == 2 { 0 } else { 2 };
    let rise = 3 - axis - along;
    let side = axis * 2 + usize::from(inward[axis] < 0.);
    let delta = end - start;
    let half = (delta[along].hypot(delta[rise]) * 50.)
        .round()
        .clamp(1., 500.) as u32;
    // A scrape has no separate crease or roof flag. Use those three bits
    // for the line through the true midpoint. Spend most bins near level.
    let u = delta[along].abs();
    let v = delta[rise].abs();
    let slope = if v < u * 0.04 {
        0
    } else if v < u * 0.165 {
        1
    } else if v < u * 0.49 {
        2
    } else if v < u * 2. {
        3
    } else {
        4
    };
    let angle = if slope != 0 && delta[along] * delta[rise] < 0. {
        8 - slope
    } else {
        slope
    };
    let word = SCRATCH | (half << 3) | side as u32 | (angle << 13);
    ((start + end) * 0.5)
        .as_vec3()
        .extend(-(word as f32 + strength.clamp(0., 1.) as f32 * 0.875))
}

fn join(old: Vec4, value: Vec4, cumulative: bool) -> Option<Vec4> {
    let a = (-old.w) as u32;
    let b = (-value.w) as u32;
    if old.w >= 0. || (a ^ b) & (SCRATCH | 7) != 0 {
        return None;
    }
    let mut delta = old.truncate() - value.truncate();
    let strength = force(old).max(force(value));
    if a & SCRATCH != 0 {
        let axis = (a as usize >> 1) & 3;
        let along = if axis == 2 { 0 } else { 2 };
        let rise = 3 - axis - along;
        let ra = (a >> 3 & 511) as f32 * 0.01;
        let rb = (b >> 3 & 511) as f32 * 0.01;
        if (a | b) >> 13 != 0 {
            // Each update carries both endpoints of the entire sweep.
            // Keep the true midpoint when its inclination changes. A
            // crossing scratch with a different origin remains separate.
            let extent = (rb - ra).abs();
            let offset = delta[along].hypot(delta[rise]);
            if (offset - extent).abs() > 0.045
                || delta[axis].abs() > 0.06
                || (extent < 0.01 && a >> 13 != b >> 13)
            {
                return None;
            }
            let mut v = if rb > ra { value } else { old };
            v.w = -(v.w.abs().trunc() + strength);
            return Some(v);
        }
        if delta[along].abs() > ra + rb + 0.25 {
            return None;
        }
        delta[along] = 0.;
        if delta.length_squared() > 0.037 {
            return None;
        }
        let lo = (old[along] - ra).min(value[along] - rb);
        let hi = (old[along] + ra).max(value[along] + rb);
        let cm = ((hi - lo) * 50.).round().min(500.) as u32;
        let mut v = old;
        if cm > (a >> 3 & 511) {
            v[along] = (lo + hi) * 0.5;
        }
        v.w = -(((cm << 3) | (a & 7) | SCRATCH) as f32 + strength);
        return Some(v);
    }
    if (a ^ b) & LOAD != 0 {
        return None;
    }
    if cumulative {
        // The next hit on the same crumpled face may start *inside* the
        // old rest surface as the coarse collider follows the indentation.
        let axis = (a as usize >> 1) & 3;
        let recess = delta[axis] * if a & 1 == 0 { -1. } else { 1. };
        if (0. ..=0.42).contains(&recess) {
            delta[axis] = 0.;
        }
    }
    let spread = if a & LOAD != 0 {
        0.58
    } else if cumulative {
        0.10
    } else {
        0.32
    };
    if delta.length_squared() >= spread * spread {
        return None;
    }
    let s = if cumulative {
        (force(old) + force(value)).min(0.875)
    } else {
        strength
    };
    let mut v = if !cumulative && force(value) > force(old) && force(old) < OPTICAL_DAMAGE {
        value
    } else {
        old
    };
    // A deeper imprint retains the original profile and crease direction.
    // Comparing the packed values would turn a narrow dent into a wall.
    let code = (a >> 3) & 511;
    let old_cm = radius_cm(code);
    let new_cm = radius_cm((b >> 3) & 511);
    let band = if code > 400 {
        400
    } else if code > 300 {
        300
    } else {
        0
    };
    let word = (a & (ORIENTATION | LOAD | 7)) | (encode_radius(band, old_cm.max(new_cm)) << 3);
    v.w = -(word as f32 + s);
    Some(v)
}

// Only called when all slots are occupied. Short scrapes go first, then
// light dents. A scratch can only replace a shorter or fainter scratch.
fn replacement(marks: &[Vec4; MAX_BODY_MARKS], value: Vec4) -> Option<usize> {
    let rank = |v: Vec4| {
        if (-v.w) as u32 & SCRATCH != 0 {
            // Half length in cm, then severity as a tie breaker.
            (((-v.w) as u32 >> 3) & 511) as f32 + force(v)
        } else {
            512. + force(v)
        }
    };
    let mut limit = rank(value).min(512. + OPTICAL_DAMAGE);
    let mut index = None;
    for (i, &mark) in marks.iter().enumerate() {
        let score = rank(mark);
        if score < limit {
            index = Some(i);
            limit = score;
        }
    }
    index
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
        self.record(e, value, true);
    }

    fn record(&mut self, e: Entity, value: Vec4, cumulative: bool) -> bool {
        // Always keep a dense prefix. The renderer can stop at the first
        // zero, so a single hit never incurs work for eleven empty slots.
        let marks = self.marks.entry(e).or_default();
        for mark in marks.iter_mut() {
            if mark.w >= 0. {
                *mark = value;
                self.revised = true;
                return true;
            }
            if let Some(merged) = join(*mark, value, cumulative) {
                self.revised |= *mark != merged;
                *mark = merged;
                return true;
            }
        }
        if let Some(slot) = replacement(marks, value) {
            marks[slot] = value;
            self.revised = true;
            return true;
        }
        false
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
        let to_local = panel.local_rotation(spec).inverse();
        let local = to_local * (hit.point - pivot);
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
        let travel = to_local * (hit.tangent - hit.direction);
        let mark = oriented(
            press(center - pivot + offset, dir, radius, 0.52 + 0.48 * amount),
            hit.point,
            travel,
        );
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
        let severity = strength.sqrt();
        if !self.imprint(root, spec, panels, hit, severity, true) {
            return;
        }
        self.crush.record(spec, hit, strength);
        if hit.direction.abs().max_position() == 2 && severity > 0.48 {
            self.dents.remaining = SETTLE;
        }
    }

    pub(super) fn crush(
        &mut self,
        root: Entity,
        spec: &VehicleSpec,
        panels: &[Panel],
        hit: &Hit,
        severity: f64,
    ) {
        if self.imprint(root, spec, panels, hit, severity, false) {
            // Pressure supplies absolute severity. Only fresh mechanical
            // strikes are allowed to compound the previous compression.
            self.crush
                .record(spec, &Hit { delta: 0., ..*hit }, severity * severity);
        }
    }

    fn imprint(
        &mut self,
        root: Entity,
        spec: &VehicleSpec,
        panels: &[Panel],
        hit: &Hit,
        severity: f64,
        cumulative: bool,
    ) -> bool {
        let roof = hit.direction.y > 0.7;
        let mut point = hit.point;
        if roof
            && let Some((c, size)) = cabin(spec)
            && (point.z - c.z).abs() < size.z * 0.66
        {
            point.y = point.y.max(c.y + size.y * 0.5 + 0.14);
        }
        let profile = hit.profile(spec, severity);
        let travel = hit.tangent - hit.direction;
        self.project(
            root,
            spec,
            panels,
            point,
            hit.direction,
            profile.radius * profile.lateral.max(1.),
            cumulative,
            |p, n, q| {
                let mut v = oriented(pack(p, n, profile.code, severity), point, q * travel);
                if roof {
                    v.w -= LOAD as f32;
                }
                v
            },
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn scrape(
        &mut self,
        root: Entity,
        spec: &VehicleSpec,
        panels: &[Panel],
        start: DVec3,
        end: DVec3,
        normal: DVec3,
        severity: f64,
    ) {
        let half = (end - start) * 0.5;
        self.project(
            root,
            spec,
            panels,
            start + half,
            normal,
            half.length() + 0.29,
            false,
            |p, n, q| {
                let delta = q * half;
                stroke(p - delta, p + delta, n, severity)
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn project(
        &mut self,
        root: Entity,
        spec: &VehicleSpec,
        panels: &[Panel],
        point: DVec3,
        normal: DVec3,
        r: f64,
        cumulative: bool,
        make: impl Fn(DVec3, DVec3, DQuat) -> Vec4,
    ) -> bool {
        // If all body slots are protected, do not move a collider or a
        // neighbouring panel without a corresponding mark on the shell.
        if !self
            .dents
            .record(root, make(point, -normal, DQuat::IDENTITY), cumulative)
        {
            return false;
        }
        for (i, (panel, p)) in panels.iter().zip(&spec.panels).enumerate() {
            if self.panel(i) {
                continue;
            }
            // Fixed shell, grille etc. can also be separate vehicle panels.
            let to_local = panel.local_rotation(p).inverse();
            let center = to_local * (point - DVec3::from_array(p.pivot));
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
            let mark = make(center, to_local * -normal, to_local);
            for entity in panel.entities() {
                self.dents.record(entity, mark, cumulative);
            }
        }
        true
    }
}

impl Physics {
    // Conservative offset for culling and cache invalidation. The code
    // for a narrow press is not a 3–4 metre displacement radius.
    pub(crate) fn dent_extent(mark: Vec4) -> f32 {
        let word = (-mark.w) as u32;
        if word & SCRATCH != 0 {
            return 0.035;
        }
        let code = (word >> 3) & 511;
        // Positive ridge coefficients in crease total at most 0.353
        // with the base press. Only the pole profile amplifies depth.
        let factor = if (301..=400).contains(&code) {
            1.24
        } else {
            1.
        };
        0.36 * factor * radius_cm(code) as f32 * 0.01
    }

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
            changed |= marks.present() | std::mem::take(&mut marks.revised);
            marks.first_frame = !marks.initialized;
            marks.initialized = true;
        }
        (any, changed)
    }
    pub(crate) fn dents(
        &self,
        id: u32,
        entity: Entity,
    ) -> Option<([Vec4; MAX_BODY_MARKS], bool, [f32; 2])> {
        let rig = self.vehicles.get(&id)?;
        let dents = &rig.crash.dents;
        if let Some(marks) = dents.marks.get(&entity) {
            return Some((*marks, dents.first_frame, dents.display));
        }
        let (tyre, first, previous) = rig.crash.tyres.display(&rig.parts, entity)?;
        let mut marks = [Vec4::ZERO; MAX_BODY_MARKS];
        marks[..2].copy_from_slice(&tyre);
        Some((marks, first, previous))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pole_and_wall_share_impulse_and_optical_radius_but_not_shape() {
        let spec = VehicleSpec::default();
        let pole = Hit {
            point: -DVec3::X,
            direction: -DVec3::X,
            span: 0.12,
            ..Default::default()
        };
        let wall = Hit {
            span: spec.size[0],
            ..pole
        };
        for strength in [0.02, 0.36, 0.68, 1.] {
            let (narrow, deep) = pole.footprint(&spec, strength);
            let (wide, shallow) = wall.footprint(&spec, strength);
            assert!(narrow * 2. < wide && shallow < deep && deep < 0.42);
            let a = pole.profile(&spec, strength.sqrt());
            let b = wall.profile(&spec, strength.sqrt());
            assert_eq!(a.radius, b.radius);
            assert!((301..=400).contains(&a.code) && (401..=500).contains(&b.code));
            let pad = Physics::dent_extent(pack(pole.point, DVec3::X, a.code, strength.sqrt()));
            assert!(f64::from(pad) >= deep && pad < 1.);
        }
        let roof = Hit {
            direction: DVec3::Y,
            ..pole
        };
        assert!(roof.footprint(&spec, 1.).1 < 0.16);
    }

    #[test]
    fn repeated_strike_inside_the_crumpled_face_deepens_the_initial_crease() {
        let spec = VehicleSpec {
            damage: Some(Default::default()),
            ..Default::default()
        };
        let mut car = Crash::default();
        let id = World::new().spawn(());
        let mut hit = Hit {
            point: -DVec3::X,
            direction: -DVec3::X,
            tangent: DVec3::Z,
            ..Default::default()
        };
        car.stamp(id, &spec, &[], &hit, 0.25);
        let first = car.dents.marks[&id][0];
        hit.point.x += 0.14;
        hit.span = 2.;
        hit.tangent = -DVec3::Z;
        car.stamp(id, &spec, &[], &hit, 0.16);
        let [next, rest @ ..] = car.dents.marks[&id];
        assert!(rest.iter().all(|m| *m == Vec4::ZERO));
        assert_eq!(next.truncate(), first.truncate());
        assert_eq!((-next.w) as u32, (-first.w) as u32);
        assert!(force(next) > force(first));
        hit.point.z = 0.35;
        car.stamp(id, &spec, &[], &hit, 0.25);
        let later = car.dents.marks[&id][1];
        assert_ne!(
            (-first.w) as u32 & ORIENTATION,
            (-later.w) as u32 & ORIENTATION
        );
    }

    #[test]
    fn inclined_sweeps_extend_in_one_slot_and_keep_crossing_lines() {
        let start = DVec3::NEG_X;
        let draw = |v| stroke(start, start + v, DVec3::X, 0.8);
        let rising = DVec3::new(0., 0.25, 1.);
        let short = draw(rising);
        let long = draw(rising * 2.);
        assert_eq!(join(short, long, false), Some(long));
        assert_eq!((-long.w) as u32 >> 13, 2);
        assert_eq!((-draw(DVec3::Y).w) as u32 >> 13, 4);
        let cross = stroke(start + DVec3::Y * 0.5, start + DVec3::Z * 2., DVec3::X, 0.8);
        assert_eq!((-cross.w) as u32 >> 13, 6);
        assert!(join(long, cross, false).is_none());
        let rail = draw(DVec3::Z * 9.);
        assert_eq!((-rail.w) as u32, SCRATCH | (450 << 3));
    }

    #[test]
    fn deeper_blows_keep_the_original_crease_direction_across_panels() {
        let a = DVec3::new(0.89, 0., -0.56);
        let b = a.with_z(0.56);
        let make =
            |local, at, r, strength| oriented(press(local, DVec3::X, r, strength), at, DVec3::ZERO);
        let first = make(a, a, 0.6, 0.32);
        let angle = |m: Vec4| (-m.w) as u32 & ORIENTATION;
        assert_eq!(angle(first), angle(make(a - DVec3::Z, a, 0.6, 0.32)));
        let later = make(a, b, 1.23, 0.95);
        assert_ne!(angle(first), angle(later));
        let merged = join(first, later, false).unwrap();
        assert_eq!(angle(first), angle(merged));
        assert_eq!((-merged.w) as u32 & 4095, 123 * 8);
        assert!((force(merged) / 0.875 - 0.95).abs() < 0.004);
    }

    #[test]
    fn rail_extends_one_score_and_does_not_recount_a_continuous_load() {
        let id = World::new().spawn(());
        let mut d = Dents::default();
        let p = DVec3::new(-1., 0.1, 0.);
        let push = press(p, DVec3::X, 1., 0.51);
        for i in 1..=120 {
            d.record(id, push, false);
            d.record(
                id,
                stroke(p - DVec3::Z, p.with_z(i as f64 / 60. - 1.), DVec3::X, 0.75),
                false,
            );
        }
        let [dent, rail, rest @ ..] = d.marks[&id];
        assert!(rest.iter().all(|m| *m == Vec4::ZERO));
        assert_eq!(dent, push);
        assert_eq!((-rail.w) as u32, SCRATCH + 800);
        assert!(rail.z.abs() < 0.01);
        d.revised = false;
        d.record(id, push, false);
        d.record(id, rail, false);
        assert!(!d.revised);
        let opposite = press(-p, -DVec3::X, 1., 0.9);
        d.add(id, opposite);
        assert!(d.marks[&id].contains(&opposite));
        assert!(d.revised);
    }

    #[test]
    fn twelve_independent_marks_survive_overflow_and_merge_in_place() {
        let mut world = World::new();
        let id = world.spawn(());
        let intact = world.spawn(());
        let mut d = Dents::default();
        let row = |i| DVec3::new(-0.91, 0.1, -1.65 + i as f64 * 0.30);
        for i in 0..MAX_BODY_MARKS {
            d.add(id, press(row(i), DVec3::X, 0.62, 0.70));
            assert!(d.marks[&id][..=i].iter().all(|m| m.w < 0.));
            assert!(d.marks[&id][i + 1..].iter().all(|m| *m == Vec4::ZERO));
        }
        assert!(!d.marks.contains_key(&intact));
        let full = d.marks[&id];
        d.revised = false;
        // Even a hard new hit cannot restore panes on the opposite side.
        d.add(id, press(DVec3::X, -DVec3::X, 1., 1.));
        d.add(id, stroke(-DVec3::Z, DVec3::Z, -DVec3::X, 1.));
        assert_eq!(d.marks[&id], full);
        assert!(!d.revised);
        let last = MAX_BODY_MARKS - 1;
        d.add(id, press(row(last) + DVec3::Z * 0.08, DVec3::X, 0.62, 0.15));
        assert!(d.revised);
        assert_eq!(&d.marks[&id][..last], &full[..last]);
        assert!((force(d.marks[&id][last]) / 0.875 - 0.85).abs() < 0.001);
    }

    #[test]
    fn protected_full_shell_rejects_invisible_collision_changes() {
        use crate::{
            game::{Commands, Vehicle},
            scene::Scene,
        };
        let mut s = Scene::default();
        let mut commands = Commands::default();
        let spec = VehicleSpec {
            damage: Some(Default::default()),
            ..Default::default()
        };
        let id = commands.vehicle(Vehicle::new(spec)).unwrap().get();
        s.apply_commands(&mut commands).unwrap();
        let p = s.physics.as_mut().unwrap();
        let rig = p.vehicles.get_mut(&id).unwrap();
        let collider = p.world.bodies[rig.handle].colliders()[0];
        let hit = Hit {
            point: DVec3::NEG_Z * (rig.spec.size[2] * 0.5),
            direction: DVec3::NEG_Z,
            delta: 17.,
            ..Default::default()
        };
        for i in 0..MAX_BODY_MARKS {
            let at = DVec3::new(-0.92, 0., -1.65 + 0.30 * i as f64);
            rig.crash.dents.add(rig.root, press(at, DVec3::X, 0.5, 0.7));
        }
        let before = rig.crash.dents.marks[&rig.root];
        rig.crash.stamp(rig.root, &rig.spec, &rig.panels, &hit, 0.6);
        rig.crash.crush(rig.root, &rig.spec, &rig.panels, &hit, 0.8);
        rig.update_shell(&mut p.world);
        assert_eq!(rig.crash.dents.marks[&rig.root], before);
        assert_eq!(rig.crash.dents.remaining, 0);
        assert!(p.world.colliders[collider].shape().as_compound().is_none());
        // The same hit with one evictable mark must move the collider.
        rig.crash.dents.marks.get_mut(&rig.root).unwrap()[0] =
            stroke(DVec3::ZERO, DVec3::Z, DVec3::X, 0.5);
        rig.crash.stamp(rig.root, &rig.spec, &rig.panels, &hit, 0.6);
        rig.update_shell(&mut p.world);
        assert!(p.world.colliders[collider].shape().as_compound().is_some());
    }

    #[test]
    fn full_history_replaces_the_shortest_scratch_then_only_light_dents() {
        let id = World::new().spawn(());
        let mut d = Dents::default();
        let scratch = |x, len| stroke(DVec3::new(x, 0., 0.), DVec3::new(x, 0., len), DVec3::X, 0.7);
        d.add(id, scratch(-1., 1.5));
        d.add(id, scratch(-0.6, 0.5));
        for i in 2..MAX_BODY_MARKS {
            d.add(
                id,
                press(
                    DVec3::Z * (i as f64 * 0.3),
                    DVec3::X,
                    0.4,
                    if i == 2 { 0.12 } else { 0.8 },
                ),
            );
        }
        d.revised = false;
        d.add(id, scratch(0.6, 0.3));
        assert!(!d.revised);
        d.add(id, scratch(0.6, 0.7));
        assert_eq!(d.marks[&id][0], scratch(-1., 1.5));
        assert_eq!(d.marks[&id][1], scratch(0.6, 0.7));
        let hit = |z| press(DVec3::new(0.9, 0.1, z), -DVec3::X, 0.8, 0.9);
        for (i, slot) in [1, 0, 2].into_iter().enumerate() {
            let mark = hit(i as f64 * 0.5);
            d.add(id, mark);
            assert_eq!(d.marks[&id][slot], mark);
        }
        d.revised = false;
        d.add(id, hit(2.));
        assert!(!d.revised);
    }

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
    fn dent_encoding_preserves_axis_radius_and_independent_zones() {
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
        let [a, b, c, rest @ ..] = d.marks[&id];
        assert_eq!(
            [a.truncate(), b.truncate(), c.truncate()],
            [Vec3::Z, -Vec3::Z, Vec3::X]
        );
        assert!(rest.iter().all(|m| *m == Vec4::ZERO));
        assert!((force(a) / 0.875 - 0.9).abs() < 0.001);
    }
}

// The editor reads just the root records used by the shader. It does not
// count projections on child panels again, nor consume the render dirty bit.
#[cfg(all(target_os = "macos", feature = "editor"))]
impl Physics {
    pub(crate) fn body_marks(
        &self,
        id: u32,
    ) -> [Option<crate::editor_scene::BodyMark>; MAX_BODY_MARKS] {
        let Some(rig) = self.vehicles.get(&id) else {
            return [None; MAX_BODY_MARKS];
        };
        let Some(marks) = rig.crash.dents.marks.get(&rig.root) else {
            return [None; MAX_BODY_MARKS];
        };
        marks.map(|m| {
            if m.w >= 0. {
                return None;
            }
            let word = (-m.w) as u32;
            let zone = match word & 7 {
                // Press axes point inward, ImpactZone points outward.
                0 => ImpactZone::Left,
                1 => ImpactZone::Right,
                2 => ImpactZone::Bottom,
                3 => ImpactZone::Top,
                4 => ImpactZone::Front,
                5 => ImpactZone::Rear,
                _ => return None,
            };
            let scratch = word & SCRATCH != 0;
            Some(crate::editor_scene::BodyMark {
                zone,
                position: m.truncate().to_array(),
                scratch_m: if scratch {
                    (word >> 3 & 511) as f32 * 0.02
                } else {
                    0.
                },
                dent: if scratch {
                    0.
                } else {
                    (force(m) / 0.875).min(1.)
                },
            })
        })
    }
}
