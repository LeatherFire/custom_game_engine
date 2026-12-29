//! Read impulses *after* the shared Rapier step. A contact is a short event,
//! not a frame counter. Each released visual reuses its own mesh and entity.
use super::*;
use crate::vehicle::{DamageState, ImpactZone};
use rapier3d_f64::prelude::{Group, InteractionGroups, InteractionTestMode};

const LIMIT: usize = 6;
const CHASSIS: Group = Group::GROUP_2;
const SCRAP: Group = Group::GROUP_3;

pub(in crate::physics) fn chassis_groups() -> InteractionGroups {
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
    handle: RigidBodyHandle,
    previous: Pose,
    // Model origin relative to the centre of the simplified collider.
    offset: DVec3,
}
#[derive(Default)]
pub(in crate::physics) struct Crash {
    released: Vec<Loose>,
    cooldown: f64,
    pub(in crate::physics) effects: Effects,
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
        self.cooldown = (self.cooldown - STEP).max(0.);
    }
    pub(in crate::physics) fn wheel(&self, i: usize) -> bool {
        self.released.iter().any(|p| p.key == Part::Wheel(i))
    }
    pub(in crate::physics) fn panel(&self, i: usize) -> bool {
        self.released.iter().any(|p| p.key == Part::Panel(i))
    }
}
struct Hit {
    delta: f64,
    point: DVec3,
    direction: DVec3,
}
fn collision(
    world: &PhysicsWorld,
    handle: RigidBodyHandle,
    mass: f64,
    threshold: f64,
) -> Option<Hit> {
    let body = &world.bodies[handle];
    let collider = body.colliders()[0];
    let mut strength = 0.;
    let mut weighted = DVec3::ZERO;
    let mut normal = DVec3::ZERO;
    for pair in world.contact_pairs_with(collider) {
        let first = pair.collider1 == collider;
        for m in pair.solver_manifolds() {
            for pt in &m.points {
                let j = pt.data.impulse;
                if j <= 0. {
                    continue;
                }
                strength += j;
                weighted += gv(if first { pt.local_p1 } else { pt.local_p2 }) * j;
                normal += gv(m.data.normal) * if first { j } else { -j };
            }
        }
    }
    let delta = strength / mass;
    if delta <= threshold {
        return None;
    }
    let point = weighted / strength;
    let q = DQuat::from_array(body.rotation().to_array());
    let direction = (q.inverse() * normal).normalize_or(point.normalize_or(DVec3::NEG_Z));
    Some(Hit {
        delta,
        point,
        direction,
    })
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
        for piece in &self.crash.released {
            if let Part::Wheel(i) = piece.key {
                let center = anchor + gv(world.bodies[piece.handle].translation());
                self.state.wheels[i].center = center.to_array();
            }
        }
        self.crash.effects.advance(source, velocity, report);
        if self.crash.cooldown > 0. || report.amount >= 1. {
            return;
        }
        let Some(hit) = collision(world, self.handle, self.spec.mass, cfg.threshold_mps) else {
            return;
        };
        let part = zone(hit.direction);
        let strength =
            ((hit.delta - cfg.threshold_mps) / (cfg.destroy_mps - cfg.threshold_mps)).min(1.);
        self.crash.cooldown = 0.14;
        report.amount = (report.amount + strength).min(1.);
        report.zone = Some(part);
        report.point = hit.point.to_array();
        report.hits += 1;
        report.last_impact_mps = hit.delta;
        report.smoking = report.amount >= cfg.smoke_at;
        report.disabled = report.amount >= cfg.disable_at;
        report.exploded = cfg.explode && report.amount >= 1.;
        if report.disabled {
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
        self.crash.effects.burst(
            anchor + pos + q * hit.point,
            source,
            q * hit.direction,
            strength,
            report.exploded,
        );
        if report.amount < cfg.detach_at {
            return;
        }
        let blast = report.exploded;
        let mut candidates = Vec::new();
        for (i, cfg) in cfg.panels.iter().enumerate() {
            let Some(index) = self.spec.panels.iter().position(|p| p.id == cfg.id) else {
                continue;
            };
            if self.crash.panel(index) || index >= self.panels.len() {
                continue;
            }
            let center = DVec3::from_array(cfg.center);
            if !blast && center.normalize_or_zero().dot(hit.direction) < 0.18 {
                continue;
            }
            // Larger panels can be hit at a corner, far from their pivots.
            let d = ((center - hit.point).abs() - DVec3::from_array(cfg.size) * 0.5)
                .max(DVec3::ZERO)
                .length_squared();
            candidates.push((d, Part::Panel(index), i));
        }
        if cfg.wheels {
            for (i, w) in self.spec.wheels.iter().enumerate() {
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
                    let center = pos + q * (DVec3::from_array(w.center) + DVec3::Y * s.compression);
                    let rotation = q
                        * DQuat::from_rotation_y(-s.steer)
                        * DQuat::from_rotation_x(-s.angle)
                        * DQuat::from_rotation_y(if w.flip { PI } else { 0. });
                    *s = WheelState {
                        center: (center + anchor).to_array(),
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
            let direction =
                ((center - pos).normalize_or_zero() + q * DVec3::X * sign * 0.48 + DVec3::Y * 1.1
                    - q * hit.direction * 0.75)
                    .normalize_or(DVec3::Y);
            let throw = direction * (2.5 + strength * 4. + if blast { 3. } else { 0. });
            let start = body_pose(center, rotation);
            let handle = world
                .insert(
                    RigidBodyBuilder::dynamic()
                        .pose(start)
                        .linvel(v(velocity + throw))
                        .angvel(v(q * DVec3::new(3.5, 1.7 * sign, sign * 5.6)))
                        .angular_damping(0.54)
                        .ccd_enabled(true),
                    hull.mass(mass)
                        .friction(0.72)
                        .restitution(0.19)
                        .collision_groups(InteractionGroups::new(
                            SCRAP,
                            Group::GROUP_1,
                            InteractionTestMode::And,
                        )),
                )
                .0;
            self.crash.released.push(Loose {
                key,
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
