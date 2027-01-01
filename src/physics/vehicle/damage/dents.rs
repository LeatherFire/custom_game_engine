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

// Narrow horizontal sweeps use the same vector format as point dents.
// Normal presses use words 32..2405. Bit 12 marks a scratch, bit 13 a
// cabin load. Each sweep has up to 5 m either side of its midpoint.
const SCRATCH: u32 = 4096;
const LOAD: u32 = 8192;
const ORIENTATION: u32 = 3 << 14;

// Pick the fold in chassis space *before* mapping the contact onto each
// panel. Dividing a door into submeshes must not open cracks at the seams.
// Two high bits leave at least eight fractional bits for severity.
fn oriented(mut mark: Vec4, point: DVec3) -> Vec4 {
    let band = point.dot(DVec3::new(1.13, 2.3, 2.6)).round() as i32;
    mark.w -= ((band & 3) << 14) as f32;
    mark
}
// The lamp response starts at 0.21 (before glass fracture). Never let
// capacity pressure heal a broken light or pane by evicting its mark.
const OPTICAL_DAMAGE: f32 = 0.21 * 0.875;

fn stroke(start: DVec3, end: DVec3, inward: DVec3, strength: f64) -> Vec4 {
    let axis = inward.abs().max_position();
    let along = if axis == 2 { 0 } else { 2 };
    let side = axis * 2 + usize::from(inward[axis] < 0.);
    let half = ((start[along] - end[along]).abs() * 50.)
        .round()
        .clamp(1., 500.) as u32;
    let word = SCRATCH | (half << 3) | side as u32;
    ((start + end) * 0.5)
        .as_vec3()
        .extend(-(word as f32 + strength.clamp(0., 1.) as f32 * 0.875))
}

fn join(old: Vec4, value: Vec4, cumulative: bool) -> Option<Vec4> {
    let a = (-old.w) as u32;
    let b = (-value.w) as u32;
    if old.w >= 0. || (a ^ b) & (SCRATCH | LOAD | 7) != 0 {
        return None;
    }
    let mut delta = old.truncate() - value.truncate();
    let strength = force(old).max(force(value));
    if a & SCRATCH != 0 {
        let along = if a & 6 == 4 { 0 } else { 2 };
        let ra = (a >> 3 & 511) as f32 * 0.01;
        let rb = (b >> 3 & 511) as f32 * 0.01;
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
    // A deeper imprint retains the original direction of the fold.
    let word = (a & ORIENTATION) | (a & !ORIENTATION).max(b & !ORIENTATION);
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

    fn record(&mut self, e: Entity, value: Vec4, cumulative: bool) {
        // Always keep a dense prefix. The renderer can stop at the first
        // zero, so a single hit never incurs work for eleven empty slots.
        let marks = self.marks.entry(e).or_default();
        for mark in marks.iter_mut() {
            if mark.w >= 0. {
                *mark = value;
                self.revised = true;
                return;
            }
            if let Some(merged) = join(*mark, value, cumulative) {
                self.revised |= *mark != merged;
                *mark = merged;
                return;
            }
        }
        if let Some(slot) = replacement(marks, value) {
            marks[slot] = value;
            self.revised = true;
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
        if hit.direction.y > 0.7 {
            self.crush(root, spec, panels, hit, severity);
        } else {
            self.project(
                root,
                spec,
                panels,
                hit.point,
                hit.direction,
                r,
                true,
                |p, n, _| oriented(press(p, n, r, severity), hit.point),
            );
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
        let roof = hit.direction.y > 0.7;
        let mut point = hit.point;
        if roof
            && let Some((c, size)) = cabin(spec)
            && (point.z - c.z).abs() < size.z * 0.66
        {
            point.y = point.y.max(c.y + size.y * 0.5 + 0.14);
        }
        let r = (spec.size[0] * (0.23 + 0.53 * severity)).clamp(0.18, 2.);
        self.project(
            root,
            spec,
            panels,
            point,
            hit.direction,
            r,
            false,
            |p, n, _| {
                let mut v = oriented(press(p, n, r, severity), point);
                if roof {
                    v.w -= LOAD as f32;
                }
                v
            },
        );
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
    ) {
        self.dents
            .record(root, make(point, -normal, DQuat::IDENTITY), cumulative);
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
    fn deeper_blows_keep_the_original_crease_direction_across_panels() {
        let a = DVec3::new(0.89, 0., -0.56);
        let b = a.with_z(0.56);
        let make = |local, at, r, strength| oriented(press(local, DVec3::X, r, strength), at);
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
