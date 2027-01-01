//! Merge coplanar touching manifolds before applying the speed threshold.
//! Slots are local to the physics tick. No per-contact allocation or actor ids.
use super::*;

const PATCHES: usize = 8;
pub(super) const MAX_HITS: usize = 4;

// Keep the moment about the chassis origin. A second wall segment meeting the
// first at a seam should give the same centre of pressure as one wide wall.
#[derive(Clone, Copy)]
struct Patch {
    other: ColliderHandle,
    fixed: bool,
    impulse: f64,
    moment: DVec3,
    normal: DVec3,
    low: DVec3,
    high: DVec3,
}

impl Patch {
    fn adjacent(&self, b: &Self) -> bool {
        // Do not add the visual weight of two separate movable objects.
        (self.other == b.other || self.fixed && b.fixed)
            && self.normal.dot(b.normal) > 0.94
            && (self.low.max(b.low) - self.high.min(b.high)).max_element() <= 0.09
    }

    fn absorb(&mut self, b: Self) {
        self.normal = (self.normal * self.impulse + b.normal * b.impulse).normalize_or(self.normal);
        self.impulse += b.impulse;
        self.moment += b.moment;
        self.low = self.low.min(b.low);
        self.high = self.high.max(b.high);
    }

    fn span(&self) -> f64 {
        let size = self.high - self.low;
        match self.normal.abs().max_position() {
            0 => size.z,
            1 => size.x.max(size.z),
            _ => size.x,
        }
    }
}

#[derive(Default)]
struct Patches([Option<Patch>; PATCHES]);

impl Patches {
    fn add(&mut self, mut patch: Patch) {
        // A late middle segment may connect two earlier ones. Reconsider
        // neighbours on expansion, with at most PATCHES merges per insert.
        while let Some(slot) = self
            .0
            .iter_mut()
            .find(|p| p.is_some_and(|p| p.adjacent(&patch)))
        {
            patch.absorb(slot.take().unwrap());
        }
        if let Some(slot) = self.0.iter_mut().find(|p| p.is_none()) {
            *slot = Some(patch);
        } else if let Some(slot) = self
            .0
            .iter_mut()
            .min_by(|a, b| a.unwrap().impulse.total_cmp(&b.unwrap().impulse))
            && patch.impulse > slot.unwrap().impulse
        {
            *slot = Some(patch);
        }
    }
}

#[derive(Default)]
pub(super) struct Hits {
    entries: [Hit; MAX_HITS],
    count: usize,
}
impl Hits {
    pub(super) fn as_slice(&self) -> &[Hit] {
        &self.entries[..self.count]
    }

    fn add(&mut self, hit: Hit) {
        let rank = self.as_slice().partition_point(|h| h.delta >= hit.delta);
        if rank < MAX_HITS {
            self.count = (self.count + 1).min(MAX_HITS);
            self.entries[rank..self.count].rotate_right(1);
            self.entries[rank] = hit;
        }
    }
}

impl Hit {
    pub(super) fn overlaps(&self, point: DVec3, normal: DVec3, span: f64) -> bool {
        if self.direction.dot(normal) < 0.72 {
            return false;
        }
        let d = (self.point - point).abs();
        let along = match self.direction.abs().max_position() {
            0 => d.z,
            1 => d.x.max(d.z),
            _ => d.x,
        };
        along < 0.36 + (self.span + span) * 0.5 && d.y < 0.65
    }
}

#[derive(Default)]
pub(super) struct Recent(Vec<(Hit, f64)>);
impl Recent {
    pub(super) fn advance(&mut self) {
        self.0.retain_mut(|(_, time)| {
            *time -= STEP;
            *time > 0.
        });
    }

    pub(super) fn remember(&mut self, hit: Hit) {
        if self.0.len() == PATCHES {
            self.0.remove(0);
        }
        self.0.push((hit, 0.14));
    }

    fn repeated(&mut self, hit: &Hit) -> bool {
        if let Some((_, time)) = self
            .0
            .iter_mut()
            .find(|(old, _)| old.overlaps(hit.point, hit.direction, hit.span))
        {
            // A contact sustained above the threshold remains one event.
            *time = 0.14;
            true
        } else {
            false
        }
    }
}

pub(super) fn collect(world: &PhysicsWorld, rig: &mut Rig, q: DQuat, threshold: f64) -> Hits {
    let body = &world.bodies[rig.handle];
    let collider = body.colliders()[0];
    let local = q.inverse();
    // A moving chassis normally has no contacts: wheels are suspension
    // queries. Skip the footprint buffers while no track needs ageing.
    let mut pairs = world
        .contact_pairs_with(collider)
        .filter(|p| p.has_any_active_contact())
        .peekable();
    if pairs.peek().is_none() && rig.crash.wear.idle() {
        return Hits::default();
    }
    let mut patches = Patches::default();
    for pair in pairs {
        let first = pair.collider1 == collider;
        let other = if first {
            pair.collider2
        } else {
            pair.collider1
        };
        let obstacle = &world.colliders[other];
        if scrap(obstacle) {
            continue;
        }
        let fixed = obstacle.parent().is_none_or(|h| world.bodies[h].is_fixed());
        for m in pair.solver_manifolds() {
            let child = if first {
                m.subshape_pos1()
            } else {
                m.subshape_pos2()
            };
            let mut patch = Patch {
                other,
                fixed,
                impulse: 0.,
                moment: DVec3::ZERO,
                normal: local * gv(m.data.normal) * if first { 1. } else { -1. },
                low: DVec3::splat(f64::INFINITY),
                high: DVec3::splat(f64::NEG_INFINITY),
            };
            for pt in &m.points {
                // A support point on a wall seam may transfer no impulse.
                // It can still bound the footprint. Exclude predictive gaps.
                let j = pt.data.impulse.max(0.);
                if j == 0. && pt.dist > 0.01 {
                    continue;
                }
                let p = if first { pt.local_p1 } else { pt.local_p2 };
                let point = gv(child.map_or(p, |pose| *pose * p));
                patch.low = patch.low.min(point);
                patch.high = patch.high.max(point);
                patch.impulse += j;
                patch.moment += point * j;
            }
            if patch.impulse > 0. {
                patches.add(patch);
            }
        }
    }

    let mut wear = contact_wear::Contacts::default();
    let mut hits = Hits::default();
    for patch in patches.0.into_iter().flatten() {
        let point = patch.moment / patch.impulse;
        let arm = body.translation() + v(q * point);
        let surface = world.colliders[patch.other]
            .parent()
            .map_or(Vector::ZERO, |h| world.bodies[h].velocity_at_point(arm));
        let relative = local * gv(surface - body.velocity_at_point(arm));
        let slip = relative - patch.normal * relative.dot(patch.normal);
        let hit = Hit {
            delta: patch.impulse / rig.spec.mass,
            point,
            direction: patch.normal,
            span: patch.span(),
            tangent: if slip.length_squared() > 0.36 {
                slip.normalize()
            } else {
                DVec3::ZERO
            },
        };
        wear.record(patch.other, hit, patch.impulse, slip);
        if hit.delta > threshold && !rig.crash.recent.repeated(&hit) {
            hits.add(hit);
        }
    }

    // Compare only with earlier solver ticks, never suppress a second
    // independent strike from the current batch.
    for &hit in hits.as_slice() {
        rig.crash.recent.remember(hit);
    }
    wear.apply(world, rig, hits.as_slice());
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Commands, Vehicle, VehicleDamage};
    use crate::scene::Scene;

    #[test]
    fn joined_wall_does_not_gain_an_extra_impact_at_the_seam() {
        let section = |piece, left, right| Patch {
            fixed: true,
            other: ColliderHandle::from_raw_parts(piece, 0),
            impulse: 100. * (right - left),
            moment: DVec3::new(0.5 * (left + right), 0., -2.) * (100. * (right - left)),
            normal: DVec3::NEG_Z,
            low: DVec3::new(left, -0.25, -2.),
            high: DVec3::new(right, 0.25, -2.),
        };
        let mut patches = Patches::default();
        patches.add(section(1, -1., -0.3));
        patches.add(section(2, 0.3, 1.));
        assert_eq!(patches.0.iter().flatten().count(), 2);
        patches.add(section(3, -0.3, 0.3));
        let single = section(4, -1., 1.);
        let mut combined = patches.0.into_iter().flatten();
        let patch = combined.next().unwrap();
        assert!(combined.next().is_none());
        assert_eq!(patch.span(), single.span());
        assert!((patch.impulse - single.impulse).abs() < 1e-10);
        assert!(patch.moment.abs_diff_eq(single.moment, 1e-10));
    }

    #[test]
    fn repeated_pressure_is_debounced_locally_but_a_new_corner_is_not() {
        let hit = Hit {
            point: DVec3::new(-0.9, 0., -1.),
            direction: DVec3::NEG_X,
            span: 0.12,
            ..Default::default()
        };
        let mut recent = Recent::default();
        recent.remember(hit);
        for tick in 0..120 {
            recent.advance();
            if tick == 6 {
                // Seven 120 Hz steps, 58.33 ms since the first collision.
                assert!(!recent.repeated(&Hit {
                    point: hit.point.with_z(1.),
                    ..hit
                }));
                assert!(!recent.repeated(&Hit {
                    point: hit.point.with_x(0.9),
                    direction: DVec3::X,
                    ..hit
                }));
            }
            assert!(recent.repeated(&hit));
        }
        for _ in 0..17 {
            recent.advance();
        }
        assert!(!recent.repeated(&hit));
    }

    #[test]
    fn bounded_batch_keeps_the_strongest_first_even_on_overflow() {
        let mut hits = Hits::default();
        for delta in [2., 6., 3., 5., 4., 1., 7.] {
            hits.add(Hit {
                delta,
                ..Default::default()
            });
        }
        assert_eq!(hits.as_slice().len(), MAX_HITS);
        assert_eq!(hits.entries.map(|h| h.delta), [7., 6., 5., 4.]);
    }

    fn rig() -> (Scene, u32) {
        let mut scene = Scene::default();
        let mut commands = Commands::default();
        let spec = VehicleSpec {
            damage: Some(VehicleDamage {
                wheels: false,
                threshold_mps: 1.,
                destroy_mps: 90.,
                ..Default::default()
            }),
            ..Default::default()
        };
        let id = commands
            .vehicle(Vehicle::new(spec).at([0., 2., 0.]))
            .unwrap();
        scene.apply_commands(&mut commands).unwrap();
        (scene, id.get())
    }

    #[test]
    fn two_simultaneous_strikers_leave_two_real_centres_and_reset() {
        // Use massive projectiles, not the D1 light props used by R12.
        for (side, end) in [(1., 0.85), (-1., 0.85), (1., -0.85)] {
            let (mut scene, id) = rig();
            let p = scene.physics.as_mut().unwrap();
            for (x, z) in [(-1., -0.85), (side, end)] {
                p.world.insert(
                    RigidBodyBuilder::dynamic()
                        .translation(v(DVec3::new(x * 1.48, 2., z) - p.anchor))
                        .linvel(Vector::new(-x * 10., 0., 0.)),
                    ColliderBuilder::ball(0.25).mass(1450.),
                );
            }
            for _ in 0..10 {
                scene.advance_physics(STEP as f32);
            }
            let p = scene.physics.as_mut().unwrap();
            let rig = &p.vehicles[&id];
            let d = rig.state.damage.as_ref().unwrap();
            let hits = &rig.crash.recent.0;
            println!("R14 paired contacts {hits:?} report {d:?}");
            assert_eq!(d.hits, 2, "{d:?}");
            assert_eq!(hits.len(), 2);
            assert!(d.point[0].abs() > 0.8 && d.point[2].abs() > 0.7);
            assert_eq!(d.last_impact_mps, hits[0].0.delta);
            assert!((d.amount - (hits[0].0.delta + hits[1].0.delta - 2.) / 89.).abs() < 1e-9);
            let (marks, ..) = p.dents(id, rig.root).unwrap();
            for (x, z) in [(-1., -0.85), (side, end)] {
                assert!(
                    marks.iter().any(|m| {
                        x * m.x as f64 > 0.8 && (m.z as f64 - z).abs() < 0.1 && m.w < 0.
                    }),
                    "{marks:?}"
                );
            }
            p.reset_vehicle(id, None).unwrap();
            assert!(p.vehicles[&id].crash.recent.0.is_empty());
        }
    }

    #[test]
    fn opposite_hits_seven_ticks_apart_both_reach_the_solver_report() {
        let (mut scene, id) = rig();
        let mut events = Vec::new();
        for (index, sign) in [-1., 1.].into_iter().enumerate() {
            let p = scene.physics.as_mut().unwrap();
            let rig = &p.vehicles[&id];
            let body = &p.world.bodies[rig.handle];
            let q = DQuat::from_array(body.rotation().to_array());
            let origin = body.translation() + v(q * DVec3::new(1.48 * sign, -0.12, 0.02));
            let velocity = body.velocity_at_point(origin) - v(q * DVec3::X * (10. * sign));
            let ball = p
                .world
                .insert(
                    RigidBodyBuilder::dynamic()
                        .translation(origin)
                        .linvel(velocity),
                    ColliderBuilder::ball(0.25).mass(1450.),
                )
                .0;
            for tick in 0..7 {
                scene.advance_physics(STEP as f32);
                let d = scene.vehicle(id).unwrap().damage.as_ref().unwrap();
                if d.hits as usize > events.len() {
                    assert!(d.point[0] * sign > 0.85);
                    events.push(index * 7 + tick);
                }
            }
            scene.physics.as_mut().unwrap().world.remove_body(ball);
        }
        assert_eq!(events.len(), 2);
        assert_eq!(events[1] - events[0], 7);
        println!("R14 opposite impacts at solver ticks {events:?}");
    }

    #[test]
    fn pole_and_wall_contacts_have_distinct_spans_at_similar_impulses() {
        let run = |width: f64, pieces: usize| {
            let (mut scene, id) = rig();
            let p = scene.physics.as_mut().unwrap();
            for index in 0..pieces {
                let size = width / pieces as f64;
                let x = -width * 0.5 + (index as f64 + 0.5) * size;
                p.world.insert(
                    RigidBodyBuilder::fixed().translation(v(DVec3::new(x, 2., -2.64) - p.anchor)),
                    ColliderBuilder::cuboid(size * 0.5, 1., 0.2),
                );
            }
            p.world.bodies[p.vehicles[&id].handle].set_linvel(Vector::new(0., 0., -10.), true);
            for _ in 0..10 {
                scene.advance_physics(STEP as f32);
            }
            let rig = &scene.physics.as_ref().unwrap().vehicles[&id];
            let hits = &rig.crash.recent.0;
            assert_eq!(hits.len(), 1, "{hits:?}");
            hits[0].0
        };
        let wall = run(4., 1);
        let split = run(4., 2);
        let pole = run(0.2, 1);
        println!("R14 wall {wall:?}, split {split:?}, pole {pole:?}");
        assert!(wall.span > 1.4 && pole.span <= 0.25);
        assert!((wall.span - split.span).abs() < 0.12);
        assert!(wall.point.distance(split.point) < 0.15);
        assert!((wall.delta - split.delta).abs() < 0.7);
        assert!((wall.delta - pole.delta).abs() < 1.2);
    }
}
