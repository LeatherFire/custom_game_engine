//! Read impulses *after* the shared Rapier step. A contact is a short event,
//! not a frame counter. Each released visual reuses its own mesh and entity.
use super::*;
use crate::vehicle::{DamageState, ImpactZone};
mod clusters;
mod contact_wear;
mod dents;
use rapier3d_f64::prelude::{
    ActiveHooks, Cylinder, Group, InteractionGroups, InteractionTestMode, PairFilterContext,
    PhysicsHooks, SolverFlags,
};

// A clamshell including a deep bumper can start almost entirely *inside*
// its chassis proxy. Allow only this pair to separate upwards. A barrier,
// another vehicle or another detached part still blocks the shell.
pub(in crate::physics) struct ReleaseContacts;
fn owner_id(handle: RigidBodyHandle) -> u128 {
    let (index, generation) = handle.into_raw_parts();
    (u128::from(generation) << 32) | u128::from(index)
}
impl PhysicsHooks for ReleaseContacts {
    fn filter_contact_pair(&self, ctx: &PairFilterContext) -> Option<SolverFlags> {
        let releasing = |id: ColliderHandle, other: Option<RigidBodyHandle>| {
            let piece = &ctx.colliders[id];
            piece
                .active_hooks()
                .contains(ActiveHooks::FILTER_CONTACT_PAIRS)
                && other.is_some_and(|h| owner_id(h) == piece.user_data)
        };
        if releasing(ctx.collider1, ctx.rigid_body2) || releasing(ctx.collider2, ctx.rigid_body1) {
            None
        } else {
            Some(SolverFlags::COMPUTE_RIGID_IMPULSES)
        }
    }
}

const LIMIT: usize = 6;
const CHASSIS: Group = Group::GROUP_2;
const SCRAP: Group = Group::GROUP_3;

pub(in crate::physics) fn chassis_groups() -> InteractionGroups {
    InteractionGroups::new(CHASSIS, Group::ALL, InteractionTestMode::And)
}
fn scrap_groups() -> InteractionGroups {
    InteractionGroups::new(SCRAP, Group::ALL, InteractionTestMode::And)
}

// A loose part can hit the chassis and other parts, but is never a road
// surface. The pre-broad-phase sampling path applies the same exclusion.
pub(in crate::physics) fn suspension_groups() -> InteractionGroups {
    InteractionGroups::new(
        CHASSIS,
        Group::ALL.difference(SCRAP),
        InteractionTestMode::And,
    )
}
pub(in crate::physics) fn scrap(c: &rapier3d_f64::prelude::Collider) -> bool {
    c.collision_groups().memberships == SCRAP
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Wheel(usize),
    Panel(usize),
}
struct Loose {
    key: Part,
    release_steps: u8,
    handle: RigidBodyHandle,
    previous: Pose,
    // Model origin relative to the centre of the simplified collider.
    offset: DVec3,
}
#[derive(Default)]
pub(in crate::physics) struct Crash {
    released: Vec<Loose>,
    recent: clusters::Recent,
    pub(super) crush: super::crush::Crush,
    pub(super) mechanics: super::mechanics::Mechanics,
    pub(in crate::physics) effects: Effects,
    dents: dents::Dents,
    wear: contact_wear::Wear,
    pub(super) tyres: wheel_damage::Tyres,
}
impl Crash {
    pub(in crate::physics) fn clear(&mut self, world: &mut PhysicsWorld) {
        for piece in self.released.drain(..) {
            world.remove_body(piece.handle);
        }
        *self = Self::default();
    }
    pub(in crate::physics) fn before(&mut self, world: &PhysicsWorld) {
        for p in &mut self.released {
            p.previous = *world.bodies[p.handle].position();
        }
        self.dents.advance();
        self.recent.advance();
    }
    pub(in crate::physics) fn wheel(&self, i: usize) -> bool {
        self.released.iter().any(|p| p.key == Part::Wheel(i))
    }
    pub(in crate::physics) fn panel(&self, i: usize) -> bool {
        self.released.iter().any(|p| p.key == Part::Panel(i))
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Hit {
    pub(super) delta: f64,
    pub(super) point: DVec3,
    pub(super) direction: DVec3,
    /// Width of the contact patch across this face, in metres.
    pub(super) span: f64,
    /// Obstacle motion across the body in chassis space (zero near rest).
    pub(super) tangent: DVec3,
}
impl Hit {
    // A narrow, offset end hit must not cross the centreline just because
    // the closest wheel has already left the axle.
    pub(super) fn reaches_side(&self, width: f64, x: f64) -> bool {
        self.direction.abs().max_position() != 2
            || self.point.x * x >= 0.
            || self.point.x.abs() <= width * 0.09 + self.span * 0.5
    }
}
fn zone(n: DVec3) -> ImpactZone {
    use ImpactZone::*;
    if n.y.abs() > n.z.abs().max(n.x.abs()) {
        if n.y > 0. { Top } else { Bottom }
    } else if n.z.abs() > n.x.abs() {
        if n.z > 0. { Rear } else { Front }
    } else if n.x > 0. {
        Right
    } else {
        Left
    }
}
impl Rig {
    pub(in crate::physics) fn disabled(&self) -> bool {
        self.state.damage.as_ref().is_some_and(|d| d.disabled)
    }

    pub(in crate::physics) fn impact(&mut self, world: &mut PhysicsWorld, anchor: DVec3) {
        let Some(cfg) = &self.spec.damage else { return };
        let report = self.state.damage.as_mut().unwrap();
        let body = &world.bodies[self.handle];
        let pos = gv(body.translation());
        let q = DQuat::from_array(body.rotation().to_array());
        let velocity = gv(body.linvel());
        let source = anchor + pos + q * DVec3::from_array(cfg.origin);
        for piece in &mut self.crash.released {
            if piece.release_steps > 0 {
                let id = world.bodies[piece.handle].colliders()[0];
                let shell = &world.colliders[id];
                let car = &world.colliders[body.colliders()[0]];
                piece.release_steps -= 1;
                if piece.release_steps == 0
                    || !rapier3d_f64::parry::query::intersection_test(
                        car.position(),
                        car.shape(),
                        shell.position(),
                        shell.shape(),
                    )
                    .is_ok_and(|hit| hit.intersecting)
                {
                    piece.release_steps = 0;
                    world.colliders[id].set_active_hooks(ActiveHooks::empty());
                }
            }
            if let Part::Wheel(i) = piece.key {
                let center = anchor + gv(world.bodies[piece.handle].translation());
                self.state.wheels[i].center = center.to_array();
            }
        }
        self.crash.effects.advance(source, velocity, report);
        if report.amount >= 1. {
            return;
        }
        let threshold = cfg.threshold_mps;
        let batch = clusters::collect(world, self, q, threshold);
        let hits = batch.as_slice();
        let Some(&strongest) = hits.first() else {
            return;
        };

        // Commit every local strike before releasing anything. Even a
        // simultaneous total loss must leave marks on both sides.
        let cfg = self.spec.damage.as_ref().unwrap();
        let report = self.state.damage.as_mut().unwrap();
        let mut affected = [0; clusters::MAX_HITS];
        let floor = cfg.threshold_mps;
        let range = cfg.destroy_mps - floor;
        let severity = |hit: Hit| ((hit.delta - floor) / range).min(1.);
        for (index, &hit) in hits.iter().enumerate() {
            let strength = severity(hit);
            report.amount = (report.amount + strength).min(1.);
            report.hits += 1;
            self.crash
                .stamp(self.root, &self.spec, &self.panels, &hit, strength);
            self.crash
                .mechanics
                .strike(&self.spec, &hit, strength, report);
            if cfg.wheels {
                affected[index] = self.crash.tyres.strike(
                    &self.spec,
                    &mut self.state.wheels,
                    &report.detached_wheels,
                    &hit,
                    strength,
                );
            }
        }
        // The legacy single-contact fields and sound describe the
        // strongest real contact, never a fictitious midpoint.
        report.zone = Some(zone(strongest.direction));
        report.point = strongest.point.to_array();
        report.last_impact_mps = strongest.delta;
        report.smoking |= report.amount >= cfg.smoke_at;
        report.disabled |= report.amount >= cfg.disable_at;
        report.exploded = cfg.explode && report.amount >= 1.;
        let strength = severity(strongest);
        if report.disabled {
            if let Some(t) = &mut report.systems {
                t.power = 0.;
            }
            self.state.rpm = 0.;
            self.state.gear = 0;
            self.state.shifting = false;
        }
        if let Some(audio) = &self.spec.audio
            && audio.impact.is_some()
            && audio.volume > 0.
        {
            self.fx.hit = Some((
                1.07 - strength * 0.52,
                (0.32 + 0.68 * strength as f32) * audio.volume,
            ));
            self.fx.cooldown = 0.18;
        }
        let blast = report.exploded;
        let detach = report.amount >= cfg.detach_at;
        for (index, &hit) in hits.iter().enumerate() {
            let strength = severity(hit);
            self.crash.effects.burst(
                anchor + pos + q * hit.point,
                source,
                q * hit.direction,
                strength,
                blast,
            );
            if detach {
                self.release(world, anchor, hit, strength, affected[index]);
            }
            // A wreck has one explosion and one budget of up to four pieces.
            if blast {
                break;
            }
        }
    }

    fn release(
        &mut self,
        world: &mut PhysicsWorld,
        anchor: DVec3,
        hit: Hit,
        strength: f64,
        affected: u16,
    ) {
        if self.crash.released.len() == LIMIT {
            return;
        }
        let cfg = self.spec.damage.as_ref().unwrap();
        let report = self.state.damage.as_mut().unwrap();
        let blast = report.exploded;
        let part = zone(hit.direction);
        let body = &world.bodies[self.handle];
        let pos = gv(body.translation());
        let q = DQuat::from_array(body.rotation().to_array());
        let velocity = gv(body.linvel());
        let mut candidates = Vec::new();
        let mechanical = cfg.mechanics.is_some();
        for (i, cfg) in cfg.panels.iter().enumerate() {
            let Some(index) = self.spec.panels.iter().position(|p| p.id == cfg.id) else {
                continue;
            };
            if self.crash.panel(index) || index >= self.panels.len() {
                continue;
            }
            if mechanical && !blast && !self.crash.mechanics.broken(index) {
                continue;
            }
            let center = DVec3::from_array(cfg.center);
            if !blast
                && (center.normalize_or_zero().dot(hit.direction) < 0.18
                    || (matches!(part, ImpactZone::Left | ImpactZone::Right)
                        && center.x * hit.direction.x < self.spec.size[0] * 0.12))
            {
                continue;
            }
            // Larger panels can be hit at a corner, far from their pivots.
            let d = ((center - hit.point).abs() - DVec3::from_array(cfg.size) * 0.5)
                .max(DVec3::ZERO)
                .length_squared();
            if !blast && part == ImpactZone::Top && d > 0.20 * 0.20 {
                continue;
            }
            candidates.push((d, Part::Panel(index), i));
        }
        if cfg.wheels && (blast || part != ImpactZone::Top) {
            for (i, w) in self.spec.wheels.iter().enumerate() {
                // A major side blow can tear off the nearest wheel even
                // when the average contact point lies between the axles.
                // A weaker follow-up must actually reach this corner.
                if !blast
                    && (!hit.reaches_side(self.spec.size[0], w.center[0])
                        || (strength < cfg.detach_at && affected & (1 << i) == 0))
                {
                    continue;
                }
                if self.crash.wheel(i) || i >= self.parts.len() {
                    continue;
                }
                let c = DVec3::from_array(w.center);
                if !blast && c.normalize_or_zero().dot(hit.direction) < 0.10 {
                    continue;
                }
                let d = ((c - hit.point).length() - w.radius).max(0.);
                candidates.push((d * d, Part::Wheel(i), i));
            }
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Bound collision and rendering work. A normal hit releases just the
        // nearest piece. An explosion can release at most four in one tick.
        let take = (LIMIT - self.crash.released.len()).min(if blast { 4 } else { 1 });
        for (_, key, i) in candidates.into_iter().take(take) {
            let (center, rotation, offset, hull, mass) = match key {
                Part::Panel(index) => {
                    let p = &cfg.panels[i];
                    let spec = &self.spec.panels[index];
                    report.detached_panels.push(p.id.clone());
                    self.crash
                        .dents
                        .fold(&self.panels[index], spec, p, &hit, report.amount);
                    let offset = DVec3::from_array(spec.pivot) - DVec3::from_array(p.center);
                    let rotation = q * self.panels[index].local_rotation(spec);
                    let center = pos + q * DVec3::from_array(spec.pivot) - rotation * offset;
                    let [x, y, z] = p.size.map(|v| v * 0.5 - 0.01);
                    (
                        center,
                        rotation,
                        offset,
                        ColliderBuilder::round_cuboid(x, y, z, 0.01),
                        14.,
                    )
                }
                Part::Wheel(index) => {
                    let w = &self.spec.wheels[index];
                    let s = &mut self.state.wheels[index];
                    report.detached_wheels.push(index);
                    self.crash.tyres.release(index);
                    self.power.detach(&self.spec, index);
                    let center = pos
                        + q * (DVec3::from_array(w.center)
                            + self.crash.mechanics.offset(index, w)
                            + DVec3::Y * s.compression);
                    let rotation = q
                        * DQuat::from_rotation_y(-s.steer)
                        * DQuat::from_rotation_x(-s.angle)
                        * DQuat::from_rotation_y(if w.flip { PI } else { 0. });
                    self.crash.dents.rim(
                        self.parts[index].wheel,
                        w,
                        rotation.inverse() * (q * hit.point - (center - pos)),
                        report.amount,
                    );
                    *s = WheelState {
                        center: (center + anchor).to_array(),
                        pressure: s.pressure,
                        rim_damage: s.rim_damage,
                        ..Default::default()
                    };
                    self.support[index] = None;
                    // A round rolling proxy keeps the detached tyre cheap.
                    let hull = ColliderBuilder::cylinder(w.width * 0.5, w.radius)
                        .rotation(Vector::new(0., 0., PI * 0.5));
                    (center, rotation, DVec3::ZERO, hull, w.mass)
                }
            };
            let sign = if (q.inverse() * (center - pos)).x < 0. {
                -1.
            } else {
                1.
            };
            let mut direction =
                ((center - pos).normalize_or_zero() + q * DVec3::X * sign * 0.48 + DVec3::Y * 1.1
                    - q * hit.direction * 0.75)
                    .normalize_or(DVec3::Y);
            let start = body_pose(center, rotation);
            let mut hull = hull
                .mass(mass)
                .friction(0.72)
                .restitution(0.19)
                .collision_groups(scrap_groups())
                .build();
            // Panel centres and wheel hubs can start inside the rounded
            // chassis proxy. Bias the existing launch *out* of the overlap,
            // without teleporting the mesh.
            let mut spin = DVec3::new(3.5, 1.7 * sign, sign * 5.6);
            let mut release_steps = 0;
            let chassis = &world.colliders[world.bodies[self.handle].colliders()[0]];
            if let Ok(Some(overlap)) = rapier3d_f64::parry::query::contact(
                chassis.position(),
                chassis.shape(),
                &(start * *hull.position()),
                hull.shape(),
                0.,
            ) {
                let outward = gv(overlap.normal1);
                let up = q * DVec3::Y;
                let embedded_cover = matches!(key, Part::Panel(_))
                    && outward.dot(up) < -0.7
                    && overlap.dist < -self.spec.size[1] * 0.5
                    && cfg.panels[i].size[1] < cfg.panels[i].size[0].min(cfg.panels[i].size[2]);
                if embedded_cover {
                    // Keep the leading edge away from the wall, with little
                    // roll until the broad cover has cleared the chassis.
                    direction =
                        (up - q * hit.direction * 0.36 + q * DVec3::X * sign * 0.22).normalize();
                    spin *= 0.16;
                    release_steps = 40; // safety bound, 1/3 s even under a ceiling
                    hull.user_data = owner_id(self.handle);
                    hull.set_active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS);
                } else {
                    let bias = (0.7 - direction.dot(outward)).max(0.);
                    direction = (direction + outward * bias).normalize_or(direction);
                }
            }
            let launch = 2.5 + strength * 4. + if blast { 3. } else { 0. };
            let throw = direction
                * if release_steps > 0 {
                    launch.max(7.5)
                } else {
                    launch
                };
            let handle = world
                .insert(
                    RigidBodyBuilder::dynamic()
                        .pose(start)
                        .linvel(v(velocity + throw))
                        .angvel(v(q * spin))
                        .angular_damping(0.54)
                        .ccd_enabled(true),
                    hull,
                )
                .0;
            self.crash.released.push(Loose {
                key,
                release_steps,
                handle,
                previous: start,
                offset,
            });
        }
    }
    pub(in crate::physics) fn draw_debris(
        &self,
        world: &PhysicsWorld,
        objects: &mut World,
        anchor: DVec3,
        origin: DVec3,
        alpha: f64,
    ) -> bool {
        let mut changed = false;
        for piece in &self.crash.released {
            let body = &world.bodies[piece.handle];
            let pose = if body.is_sleeping() {
                *body.position()
            } else {
                piece.previous.lerp(body.position(), alpha)
            };
            let q = DQuat::from_array(pose.rotation.to_array());
            let pos = anchor + gv(pose.translation) + q * piece.offset;
            let mut draw = |entity| {
                let mut o = objects.get::<&mut Object>(entity).unwrap();
                let scale = match piece.key {
                    Part::Wheel(i)
                        if self.spec.wheels[i].model.is_none()
                            && self.spec.wheel_model.is_none() =>
                    {
                        let w = &self.spec.wheels[i];
                        Vec3::new(
                            w.width as f32,
                            (w.radius * 2.) as f32,
                            (w.radius * 2.) as f32,
                        )
                    }
                    _ => Vec3::ONE,
                };
                changed |= o.place_rig(
                    pos,
                    Mat4::from_scale_rotation_translation(
                        scale,
                        q.as_quat(),
                        (pos - origin).as_vec3(),
                    ),
                );
            };
            match piece.key {
                Part::Wheel(i) => draw(self.parts[i].wheel),
                Part::Panel(i) => self.panels[i].entities().for_each(draw),
            }
        }
        changed
    }
}

// Effects live in absolute coordinates. Off-screen puffs expire on the same
// fixed steps as visible ones. A reset releases the entire emitter.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ParticleKind {
    Smoke,
    Flash,
    Fire,
    Spark,
}
#[derive(Clone, Copy)]
pub(crate) struct Particle {
    pub kind: ParticleKind,
    pub position: DVec3,
    pub velocity: DVec3,
    pub scale: f32,
    pub phase: f32,
    time: f64,
    life: f64,
}
impl Particle {
    pub fn progress(&self) -> f32 {
        (self.time / self.life) as f32
    }
}
#[derive(Default)]
pub(in crate::physics) struct Effects {
    active: Vec<Particle>,
    emission: f64,
    heat: f64,
    seed: u32,
}
impl Effects {
    fn random(&mut self) -> f64 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(self.seed) / 4294967296.
    }
    fn drift(&mut self) -> DVec3 {
        DVec3::new(
            self.random() * 2. - 1.,
            self.random() * 2. - 1.,
            self.random() * 2. - 1.,
        )
    }
    fn emit(&mut self, kind: ParticleKind, p: DVec3, v: DVec3, r: f32, life: f64) {
        if self.active.len() >= 96 {
            return;
        }
        let phase = self.random() as f32;
        self.active.push(Particle {
            kind,
            position: p,
            velocity: v,
            phase,
            scale: r,
            time: 0.,
            life,
        });
    }
    fn advance(&mut self, p: DVec3, v: DVec3, state: &DamageState) {
        use ParticleKind::*;
        if self.active.is_empty() && !state.smoking {
            return;
        }
        self.active.retain_mut(|a| {
            a.time += STEP;
            if a.time >= a.life {
                return false;
            }
            a.position += a.velocity * STEP;
            if a.kind == Spark {
                a.velocity.y -= STEP * 9.81;
            } else {
                a.velocity *= 1. - STEP * 0.92;
                a.velocity += DVec3::new(0.23, 1.27, 0.13) * STEP;
            }
            true
        });
        self.heat = (self.heat - STEP).max(0.);
        if state.smoking {
            self.emission -= STEP;
            if self.emission <= 0. {
                let hot = self.heat > 0.;
                self.emission += if hot { 0.082 } else { 0.167 };
                let offset = self.drift() * 0.19;
                let vel = v * 0.33 + DVec3::Y * (1.1 + self.random() * 0.55) + self.drift() * 0.3;
                self.emit(
                    Smoke,
                    p + offset,
                    vel,
                    if state.exploded {
                        0.77
                    } else {
                        0.30 + state.amount as f32 * 0.21
                    },
                    2.72,
                );
                if hot {
                    for _ in 0..2 {
                        let fire = self.drift();
                        self.emit(Fire, p + fire * 0.45, DVec3::Y * 2. + fire, 0.47, 0.59);
                    }
                }
            }
        }
    }
    fn burst(
        &mut self,
        contact: DVec3,
        engine: DVec3,
        outward: DVec3,
        strength: f64,
        exploded: bool,
    ) {
        use ParticleKind::*;
        if exploded {
            self.heat = 3.75;
            self.active.retain(|a| a.kind == Smoke);
            self.active.truncate(24);
            self.emit(Flash, engine + DVec3::Y * 0.38, DVec3::ZERO, 4.8, 0.29);
            for _ in 0..16 {
                let d = self.drift();
                let size = (0.88 + self.random() * 0.81) as f32;
                let life = 0.52 + self.random() * 0.66;
                self.emit(
                    Fire,
                    engine + d * 0.34,
                    d * 3.6 + DVec3::Y * 2.4,
                    size,
                    life,
                );
            }
            for _ in 0..9 {
                let d = self.drift();
                self.emit(
                    Smoke,
                    engine + d * 0.65,
                    d * 2. + DVec3::Y * 2.4,
                    1.45,
                    2.54,
                );
            }
        }
        for _ in 0..(6 + (strength * 23.) as u32) {
            let d = self.drift();
            let life = 0.22 + 0.55 * self.random();
            let dir = if exploded {
                d * 11. + DVec3::Y * 6.
            } else {
                d * 6. + DVec3::Y * 2. - outward * 2.
            };
            self.emit(
                Spark,
                if exploded { engine } else { contact },
                dir,
                0.019,
                life,
            );
        }
    }
}
impl Physics {
    // Tyres are suspension queries, not rigid bodies. A flat panel below
    // the chassis could therefore pass straight through a visible wheel.
    // Sweep only rolling tyres and move the loose proxy, never the axle.
    pub(in crate::physics) fn sweep_debris(&mut self) {
        if !self.vehicles.values().any(|r| !r.crash.released.is_empty()) {
            return;
        }
        for rig in self.vehicles.values() {
            let car = &self.world.bodies[rig.handle];
            let pose = *car.position();
            let q = DQuat::from_array(pose.rotation.to_array());
            let up = q * DVec3::Y;
            let speed = gv(car.linvel());
            let speed = speed - up * speed.dot(up);
            if speed.length_squared() < 0.25 {
                continue;
            }
            let direction = speed.normalize();
            let underside = -0.5 * rig.spec.size[1];
            let only_low = |_: ColliderHandle, c: &rapier3d_f64::prelude::Collider| {
                scrap(c) && c.shape().compute_aabb(&pose.inv_mul(c.position())).maxs.y < underside
            };
            let filter = QueryFilter::only_dynamic().predicate(&only_low);
            for (i, wheel) in rig.spec.wheels.iter().enumerate() {
                if rig.crash.wheel(i) {
                    continue;
                }
                let state = &rig.state.wheels[i];
                let center = gv(pose.translation)
                    + q * DVec3::from_array(wheel.center)
                    + up * state.compression;
                let rotation =
                    q * DQuat::from_rotation_y(-state.steer) * DQuat::from_rotation_z(PI * 0.5);
                let Some((id, _)) = self.world.cast_shape(
                    &body_pose(center, rotation),
                    v(speed),
                    &Cylinder::new(wheel.width * 0.5, state.rolling_radius(wheel)),
                    ShapeCastOptions::with_max_time_of_impact(STEP),
                    filter,
                ) else {
                    continue;
                };
                let Some(handle) = self.world.colliders[id].parent() else {
                    continue;
                };
                let piece = &mut self.world.bodies[handle];
                let closing = (speed - gv(piece.linvel())).dot(direction);
                if closing > 0.25 {
                    // Only the closing speed contributes. A second wheel
                    // must not accelerate the same panel twice.
                    let push = closing.min(34.);
                    let kick = direction * push + up * (push * 0.12).min(1.6);
                    piece.apply_impulse(v(kick * piece.mass()), true);
                }
            }
        }
    }

    /// First matching chassis in stable vehicle order. The usual intact case
    /// needs no allocation. A detached panel can own two visible mesh entities.
    pub(crate) fn reflection_rig(
        &self,
        matches: impl Fn(Entity) -> bool,
    ) -> Option<(Entity, Vec<Entity>)> {
        let rig = self.vehicles.values().find(|rig| matches(rig.root))?;
        let mut loose = Vec::new();
        for piece in &rig.crash.released {
            match piece.key {
                Part::Wheel(i) => loose.push(rig.parts[i].wheel),
                Part::Panel(i) => loose.extend(rig.panels[i].entities()),
            }
        }
        Some((rig.root, loose))
    }
    pub(crate) fn debris_effects(&self) -> impl Iterator<Item = &Particle> {
        self.vehicles
            .values()
            .flat_map(|r| r.crash.effects.active.iter())
    }
}
