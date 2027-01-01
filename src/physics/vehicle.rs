//! R03 · The chassis is a regular Rapier body. All wheel contacts are sampled
//! before applying impulses so axle forces do not depend on wheel order.
use super::*;
use crate::vehicle::{
    Contact, Drive, LinkMount, MAX_WHEELS, Steering, Telemetry, VehicleSpec, Wheel, WheelLink,
    WheelState,
};
use rapier3d_f64::na::{ComplexField, RealField};
use rapier3d_f64::{
    parry::query::{ShapeCastOptions, cast_shapes},
    prelude::{Ball, ColliderHandle, MassProperties, QueryFilter, Ray, Rotation},
};
use std::f64::consts::{PI, TAU};
mod crush;
mod damage;
mod mechanics;
pub(super) use damage::ReleaseContacts;
pub(crate) use damage::{Particle, ParticleKind};
mod driveline;
mod effects;
mod instruments;
mod panels;
use panels::Panel;
pub(crate) use panels::PanelParts;
mod suspension;
mod tire;
mod wheel_damage;
use driveline::Powertrain;

impl Object {
    /// A parked suspension never sleeps in Rapier. Compare to the last
    /// *displayed* pose, so sub-micrometre solver noise can't invalidate all
    /// shadow/probe caches. Motion accumulates and a rebase always wins.
    /// This doesn't touch contacts, integration, telemetry or the 120 Hz step.
    pub(super) fn place_rig(&mut self, position: DVec3, transform: Mat4) -> bool {
        // A very short suspension arm magnifies that same roundoff in
        // its unit axes. Keep translation (including rebase) stricter
        // than angular noise: 10 µrad at 1 m is 0.01 mm.
        if self.position.abs_diff_eq(position, 1.0e-6)
            && self.transform.w_axis.abs_diff_eq(transform.w_axis, 1.0e-6)
            && self.transform.abs_diff_eq(transform, 1.0e-5)
        {
            return false;
        }
        let changed = self.transform != transform;
        self.position = position;
        self.transform = transform;
        changed
    }
}

#[derive(Default)]
pub(crate) struct VehicleParts {
    pub wheels: Vec<WheelParts>,
    pub panels: Vec<PanelParts>,
    pub instruments: Vec<Entity>,
}

pub(crate) struct WheelParts {
    pub wheel: Entity,
    pub upright: Option<Entity>,
    pub links: Vec<Entity>,
}
impl WheelParts {
    fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        std::iter::once(self.wheel)
            .chain(self.upright)
            .chain(self.links.iter().copied())
    }
}

fn link_pivots(link: &WheelLink, pos: DVec3, q: DQuat, hub: DVec3, yaw: DQuat) -> [DVec3; 2] {
    [
        pos + q * DVec3::from_array(link.chassis),
        hub + (if link.steer { yaw } else { q }) * DVec3::from_array(link.hub),
    ]
}

/// +Y points at the far pivot. Keep +Z in the vehicle's fore/aft plane,
/// even when it is banked. Neither wheel spin nor a rim flip affects a link.
fn link_pose(
    link: &WheelLink,
    pos: DVec3,
    q: DQuat,
    hub: DVec3,
    yaw: DQuat,
) -> (DVec3, DQuat, Vec3) {
    let [chassis_end, hub_end] = link_pivots(link, pos, q, hub, yaw);
    let (a, b) = if link.mount == LinkMount::Hub {
        (hub_end, chassis_end)
    } else {
        (chassis_end, hub_end)
    };
    let y = (b - a).try_normalize().unwrap_or(q * DVec3::Y);
    let mut x = y.cross(q * DVec3::Z);
    if x.length_squared() < 1e-8 {
        x = y.cross(q * DVec3::X);
    }
    let x = x.normalize();
    let basis = glam::DMat3::from_cols(x, y, x.cross(y));
    let rotation = DQuat::from_mat3(&basis) * DQuat::from_rotation_y(link.roll_deg.to_radians());
    let scale = match link.mount {
        LinkMount::Span => Vec3::new(1., (a.distance(b).max(1e-6) / link.length) as f32, 1.),
        _ => Vec3::ONE,
    };
    (a, rotation, scale)
}

pub(super) struct Rig {
    pub handle: RigidBodyHandle,
    pub(super) crash: damage::Crash,
    root: Entity,
    parts: Vec<WheelParts>,
    panels: Vec<Panel>,
    instruments: instruments::Instruments,
    spec: VehicleSpec,
    spawn: (DVec3, DQuat),
    power: Powertrain,
    fx: effects::Signals,
    displayed_lamps: (bool, bool),
    drive: Drive,
    state: Telemetry,
    previous: [WheelState; MAX_WHEELS],
    wheelbase: f64,
    preload: [f64; MAX_WHEELS],
    suspension: [suspension::Suspension; MAX_WHEELS],
    support: [Option<Support>; MAX_WHEELS],
    patches: [tire::Rest; MAX_WHEELS],
}

fn v(x: DVec3) -> Vector {
    Vector::from_array(x.to_array())
}
fn gv(x: Vector) -> DVec3 {
    DVec3::from_array(x.to_array())
}
fn body_pose(position: DVec3, q: DQuat) -> Pose {
    Pose::from_parts(v(position), Rotation::from_array(q.normalize().to_array()))
}

// Tall, thin side panels describe the sash height without relying on a
// vehicle or mesh name. Both sides must agree. Leave open chassis, low
// doors, spoilers and vehicles without a damage profile alone.
fn cabin(spec: &VehicleSpec) -> Option<(DVec3, DVec3)> {
    let [width, height, length] = spec.size;
    let mut left = 0.0_f64;
    let mut right = 0.0_f64;
    let (mut front, mut back) = (length, -length);
    for part in &spec.damage.as_ref()?.panels {
        let [x, y, z] = part.center;
        let [w, h, d] = part.size;
        if x.abs() < width * 0.32
            || x.abs() > width * 0.67
            || w >= h * 0.55
            || d < length * 0.14
            || z.abs() > length * 0.34
        {
            continue;
        }
        let top = y + h * 0.5;
        if x < 0. {
            left = left.max(top);
        } else {
            right = right.max(top);
        }
        front = front.min(z - d * 0.5);
        back = back.max(z + d * 0.5);
    }
    let top = left.min(right).min(height * 1.4);
    let base = height * 0.5;
    if top - base < 0.16 || back - front < 0.5 || (left - right).abs() > 0.18 {
        return None;
    }
    let rise = (top - base) * 0.51;
    let size = DVec3::new(
        width * 0.77,
        rise + 0.08,
        (back - front).min(length * 0.6) * 0.83,
    );
    Some((
        DVec3::new(0., base + rise - size.y * 0.5, (back + front) * 0.5),
        size,
    ))
}

// Keep one body, collider handle, mass and inertia. The inset top stops
// falling props against a compressed roof instead of the driver's seat.
fn chassis(spec: &VehicleSpec) -> ColliderBuilder {
    use rapier3d_f64::prelude::SharedShape;
    let [x, y, z] = spec.size;
    let bevel = 0.045;
    let half = DVec3::new(x, y, z) * 0.5 - DVec3::splat(bevel);
    let Some((center, size)) = cabin(spec) else {
        return ColliderBuilder::round_cuboid(half.x, half.y, half.z, bevel);
    };
    let b = (size.min_element() * 0.4).min(0.085);
    let roof = size * 0.5 - DVec3::splat(b);
    ColliderBuilder::compound(vec![
        (
            Pose::IDENTITY,
            SharedShape::round_cuboid(half.x, half.y, half.z, bevel),
        ),
        (
            Pose::from_translation(v(center)),
            SharedShape::round_cuboid(roof.x, roof.y, roof.z, b),
        ),
    ])
}

impl Physics {
    pub(crate) fn insert_vehicle(
        &mut self,
        id: u32,
        root: Entity,
        pieces: VehicleParts,
        spec: VehicleSpec,
        spawn: (DVec3, DQuat),
    ) {
        let pose = body_pose(self.authored_position(spawn.0), spawn.1);
        let [x, y, z] = spec.size;
        let m = spec.mass;
        let inertia = Vector::new(y * y + z * z, x * x + z * z, x * x + y * y) * (m / 12.);
        let collider = chassis(&spec)
            .mass_properties(MassProperties::new(
                Vector::from_array(spec.center_of_mass),
                m,
                inertia,
            ))
            .collision_groups(damage::chassis_groups())
            .friction(0.45)
            .restitution(0.05);
        let handle = self
            .world
            .insert(
                RigidBodyBuilder::dynamic()
                    .pose(pose)
                    .angular_damping(0.11)
                    .can_sleep(false)
                    .ccd_enabled(true),
                collider,
            )
            .0;
        self.bindings.insert(
            root,
            Binding {
                handle,
                size: if spec.chassis.is_some() {
                    Vec3::ONE
                } else {
                    DVec3::from_array(spec.size).as_vec3()
                },
                previous: pose,
            },
        );
        self.settled = false;
        self.queries_dirty = true;
        let n = spec.wheels.len();
        let mut span = [f64::MAX, f64::MIN];
        let mut mean = DVec3::ZERO;
        for w in &spec.wheels {
            mean += DVec3::from_array(w.center) / n as f64;
            span[0] = span[0].min(w.center[2]);
            span[1] = span[1].max(w.center[2]);
        }
        // Distribute static weight to balance the authored centre of mass.
        let mut spread = DVec3::ZERO;
        for w in &spec.wheels {
            let r = DVec3::from_array(w.center) - mean;
            spread += r * r;
        }
        let slope =
            (DVec3::from_array(spec.center_of_mass) - mean) / spread.max(DVec3::splat(1e-6));
        let mut preload = [0.; MAX_WHEELS];
        for (i, w) in spec.wheels.iter().enumerate() {
            let r = DVec3::from_array(w.center) - mean;
            preload[i] = (1. / n as f64 + r.x * slope.x + r.z * slope.z).max(0.);
        }
        let scale = m * 9.81 / preload.iter().sum::<f64>();
        preload.iter_mut().for_each(|f| *f *= scale);
        let mut rig = Rig {
            crash: Default::default(),
            handle,
            root,
            parts: pieces.wheels,
            instruments: instruments::Instruments {
                entities: pieces.instruments,
                ..Default::default()
            },
            panels: pieces
                .panels
                .into_iter()
                .zip(&spec.panels)
                .map(|(e, s)| Panel::new(e, s))
                .collect(),
            spawn,
            power: Powertrain::new(&spec),
            fx: effects::Signals::default(),
            displayed_lamps: (false, false),
            drive: Drive::default(),
            state: Telemetry {
                damage: crate::vehicle::DamageState::new(&spec),
                wheels: vec![WheelState::default(); n],
                ..Default::default()
            },
            spec,
            patches: [tire::Rest::default(); MAX_WHEELS],
            previous: [WheelState::default(); MAX_WHEELS],
            wheelbase: span[1] - span[0],
            preload,
            suspension: [suspension::Suspension::default(); MAX_WHEELS],
            support: [None; MAX_WHEELS],
        };
        rig.pose(&self.world, self.anchor);
        self.vehicles.insert(id, rig);
    }
    pub(crate) fn reset_vehicle(
        &mut self,
        id: u32,
        pose: Option<(DVec3, DQuat)>,
    ) -> Result<(), String> {
        let rig = self
            .vehicles
            .get_mut(&id)
            .ok_or("Araç artık sahnede değil")?;
        let (pos, rot) = pose.unwrap_or(rig.spawn);
        let next = body_pose(pos - self.anchor, rot);
        let body = &mut self.world.bodies[rig.handle];
        body.set_position(next, true);
        body.set_linvel(Vector::ZERO, true);
        body.set_angvel(Vector::ZERO, true);
        self.bindings.get_mut(&rig.root).unwrap().previous = next;
        let collider = body.colliders()[0];
        rig.crash.crush.restore(&mut self.world.colliders[collider]);
        rig.crash.clear(&mut self.world);
        rig.state.damage = crate::vehicle::DamageState::new(&rig.spec);
        rig.power = Powertrain::new(&rig.spec);
        rig.drive = Drive::default();
        rig.fx = effects::Signals::default();
        rig.instruments.reset();
        for panel in &mut rig.panels {
            panel.close();
        }
        rig.previous.fill(WheelState::default());
        rig.suspension.fill(suspension::Suspension::default());
        rig.support.fill(None);
        rig.patches.fill(tire::Rest::default());
        rig.state.wheels.fill(WheelState::default());
        rig.pose(&self.world, self.anchor);
        self.queries_dirty = true;
        self.settled = false;
        Ok(())
    }
    pub(crate) fn drive_vehicle(&mut self, id: u32, drive: Drive) -> Result<(), String> {
        let rig = self
            .vehicles
            .get_mut(&id)
            .ok_or("Araç artık sahnede değil")?;
        if !drive.valid(rig.spec.transmission.ratios.len()) {
            return Err("Geçersiz sürüş komutu".into());
        }
        rig.drive = drive;
        Ok(())
    }
    pub(crate) fn vehicle(&self, id: u32) -> Option<&Telemetry> {
        self.vehicles.get(&id).map(|r| &r.state)
    }
    pub(crate) fn telemetry(&self) -> impl Iterator<Item = (u32, &Telemetry)> {
        self.vehicles.iter().map(|(&id, r)| (id, &r.state))
    }
    pub(crate) fn vehicle_part(&self, e: Entity) -> bool {
        self.vehicles.values().any(|r| {
            r.root == e
                || r.instruments.entities.contains(&e)
                || r.panels.iter().flat_map(Panel::entities).any(|p| p == e)
                || r.parts
                    .iter()
                    .flat_map(WheelParts::entities)
                    .any(|p| p == e)
        })
    }
    pub(crate) fn rig_entities(&self, id: u32) -> Option<Vec<Entity>> {
        let r = self.vehicles.get(&id)?;
        Some(
            std::iter::once(r.root)
                .chain(r.parts.iter().flat_map(WheelParts::entities))
                .chain(r.panels.iter().flat_map(Panel::entities))
                .chain(r.instruments.entities.iter().copied())
                .collect(),
        )
    }
    // Read the displayed poses. The latest physics state alone can be an
    // entire tick ahead, enough for the overlay to float above the arm.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn wheel_measure(
        &self,
        objects: &World,
        id: u32,
        index: usize,
        link: usize,
    ) -> Option<crate::editor_scene::WheelMeasure> {
        let r = self.vehicles.get(&id)?;
        let wheel = r.spec.wheels.get(index)?;
        let root = objects.get::<&Object>(r.root).ok()?;
        let q = root.rigid_rotation();
        let hub = objects
            .get::<&Object>(r.parts.get(index)?.wheel)
            .ok()?
            .position;
        let up = q * DVec3::Y;
        let base = root.position
            + q * (DVec3::from_array(wheel.center) + r.crash.mechanics.offset(index, wheel));
        let a = r.previous[index];
        let b = r.state.wheels[index];
        let alpha = (self.bank / STEP).clamp(0., 1.);
        let yaw = q * DQuat::from_rotation_y(-(a.steer + (b.steer - a.steer) * alpha));
        let pivots = wheel
            .links
            .get(link)
            .map(|part| link_pivots(part, root.position, q, hub, yaw).map(|p| p.to_array()));
        Some(crate::editor_scene::WheelMeasure {
            wheel: index,
            link,
            compression: (hub - base).dot(up),
            center: hub.to_array(),
            limits: [
                (base - up * wheel.drop).to_array(),
                (base + up * wheel.raise).to_array(),
            ],
            pivots,
        })
    }
    pub(crate) fn sync_vehicle(&self, id: u32, objects: &mut World, origin: DVec3) {
        let r = &self.vehicles[&id];
        let binding = &self.bindings[&r.root];
        let mut object = objects.get::<&mut Object>(r.root).unwrap();
        object.position = DVec3::from_array(r.state.position);
        object.transform = Mat4::from_scale_rotation_translation(
            binding.size,
            DQuat::from_array(r.state.rotation).as_quat(),
            (object.position - origin).as_vec3(),
        );
        drop(object);
        r.render(objects, origin, 1.);
    }
}

#[derive(Clone, Copy)]
struct Support {
    point: DVec3,
    normal: DVec3,
    velocity: DVec3,
    compression: f64,
    grip: f64,
    surface: ColliderHandle,
    other: Option<RigidBodyHandle>,
}

fn contact(
    world: &PhysicsWorld,
    handle: RigidBodyHandle,
    w: &Wheel,
    radius: f64,
    up: DVec3,
    hub: DVec3,
    dirty: bool,
) -> Option<Support> {
    // Loose, very light props still collide with the shell. They cannot
    // support a wheel. Treating them like pavement would deliver an entire
    // spring impulse to a sub-kilogram object and launch it into the car.
    let supports = |_: ColliderHandle, c: &rapier3d_f64::prelude::Collider| {
        c.parent().is_none_or(|id| {
            let b = &world.bodies[id];
            !b.is_dynamic() || b.mass() >= 0.5 * w.mass
        })
    };
    let filter = QueryFilter::default()
        .predicate(&supports)
        .groups(damage::suspension_groups())
        .exclude_sensors()
        .exclude_rigid_body(handle);
    let start = hub + up * w.raise;
    let len = w.raise + w.drop;
    let ray_contact = || {
        let ray = Ray::new(v(start), v(-up));
        let (c, hit) = if dirty {
            world
                .colliders
                .iter_enabled()
                .filter(|&(k, c)| {
                    !c.is_sensor()
                        && !damage::scrap(c)
                        && c.parent() != Some(handle)
                        && supports(k, c)
                })
                .filter_map(|(key, c)| {
                    c.shape()
                        .cast_ray_and_get_normal(c.position(), &ray, len + radius, false)
                        .map(|h| (key, h))
                })
                .min_by(|a, b| a.1.time_of_impact.total_cmp(&b.1.time_of_impact))
        } else {
            world.cast_ray_and_get_normal(&ray, len + radius, false, filter)
        }?;
        Some((
            c,
            gv(ray.point_at(hit.time_of_impact)),
            gv(hit.normal),
            hit.time_of_impact - radius,
        ))
    };
    let (collider, point, normal, toi) = match w.contact {
        Contact::Ray => ray_contact()?,
        Contact::Sphere => {
            let (pose, ball, options) = (
                Pose::from_translation(v(start)),
                Ball::new(radius),
                ShapeCastOptions::with_max_time_of_impact(len),
            );
            // Before the first step or an edit the broad phase still holds the
            // previous set. Use the same narrow phase with the new colliders.
            let (c, normal, toi) = if dirty {
                world
                    .colliders
                    .iter_enabled()
                    .filter(|&(k, c)| {
                        !c.is_sensor()
                            && !damage::scrap(c)
                            && c.parent() != Some(handle)
                            && supports(k, c)
                    })
                    .filter_map(|(key, c)| {
                        let hit = cast_shapes(
                            c.position(),
                            Vector::ZERO,
                            c.shape(),
                            &pose,
                            v(-up),
                            &ball,
                            options,
                        )
                        .ok()??;
                        Some((
                            key,
                            gv(c.position().rotation * hit.normal1),
                            hit.time_of_impact,
                        ))
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2))?
            } else {
                let (c, hit) = world.cast_shape(&pose, v(-up), &ball, options, filter)?;
                (c, gv(hit.normal1), hit.time_of_impact)
            };
            // A sphere is wider than a tyre. Its side can already overlap
            // a guardrail at the start of the cast, masking the road below.
            // Retry along the centreline only for a rejected surface.
            if normal.dot(up) < 0.15 || !normal.is_finite() {
                ray_contact()?
            } else {
                (c, start - up * toi - normal * radius, normal, toi)
            }
        }
    };
    if normal.dot(up) < 0.15 || !normal.is_finite() || !point.is_finite() {
        return None;
    }
    let surface = &world.colliders[collider];
    let other = surface.parent();
    let velocity = gv(world.bodies[handle].velocity_at_point(v(point)))
        - other.map_or(DVec3::ZERO, |h| {
            gv(world.bodies[h].velocity_at_point(v(point)))
        });
    Some(Support {
        point,
        normal,
        velocity,
        surface: collider,
        compression: (w.raise - toi).clamp(-w.drop, w.raise),
        grip: (surface.friction() / 0.6) * w.grip,
        other: other.filter(|&h| world.bodies[h].is_dynamic()),
    })
}

impl Rig {
    // Sample the suspension at the same pose as the published chassis.
    // Retain the result for force integration on the next tick. At 30 m/s
    // using last tick's support behind today's pose misses 25 cm of road.
    fn sample(&mut self, world: &PhysicsWorld, anchor: DVec3, dirty: bool) {
        let body = &world.bodies[self.handle];
        let q = DQuat::from_array(body.rotation().to_array());
        let pos = gv(body.translation());
        let up = q * DVec3::Y;
        let s = &self.spec;
        for (i, w) in s.wheels.iter().enumerate() {
            if self.crash.wheel(i) {
                self.support[i] = None;
                continue;
            }
            self.support[i] = contact(
                world,
                self.handle,
                w,
                self.state.wheels[i].rolling_radius(w),
                up,
                pos + q * (DVec3::from_array(w.center) + self.crash.mechanics.offset(i, w)),
                dirty,
            );
        }
        let condition = (self.power.detached, &self.crash.mechanics.shocks);
        let travel = suspension::solve(
            s,
            &self.preload,
            &self.state.wheels,
            &mut self.suspension,
            &mut self.support,
            !dirty,
            condition,
        );
        for (i, state) in self.state.wheels.iter_mut().enumerate() {
            state.compression = travel[i];
            state.load = self.support[i].map_or(0., |hit| {
                let load = suspension::load(s, i, &travel, self.preload[i], hit, condition);
                // A movable support may absorb the closing velocity plus
                // limited rebound, even before Rapier has reached equilibrium.
                hit.other.map_or(load, |id| {
                    load.min(
                        world.bodies[id].mass() * (1. + (-hit.velocity.dot(hit.normal)).max(0.))
                            / STEP,
                    )
                })
            });
            let hit = self.support[i].filter(|_| state.load > 0.);
            self.support[i] = hit;
            state.contact = hit.is_some();
            self.patches[i].update(hit.map(|h| h.surface));
            if let Some(hit) = hit {
                state.grip = hit.grip * state.grip_factor();
                state.point = (hit.point + anchor).to_array();
                state.normal = hit.normal.to_array();
            } else {
                state.grip = 0.;
                state.point = [0.; 3];
                state.normal = [0.; 3];
                state.longitudinal = 0.;
                state.lateral = 0.;
                state.slip = 0.;
                state.slip_angle = 0.;
                state.abs = false;
                state.traction_control = false;
            }
        }
    }

    pub(super) fn apply(&mut self, world: &mut PhysicsWorld, anchor: DVec3, dirty: bool) {
        if dirty {
            self.sample(world, anchor, true);
        }
        let body = &world.bodies[self.handle];
        let q = DQuat::from_array(body.rotation().to_array());
        let vel = gv(body.linvel());
        let up = q * DVec3::Y;
        let forward = q * DVec3::NEG_Z;
        let speed = vel.dot(forward);
        self.service(vel, q);
        let s = &self.spec;
        for (panel, spec) in self.panels.iter_mut().zip(&s.panels) {
            panel.step(spec);
        }
        self.crash.before(world);
        let disabled = self.disabled();
        let mut input = self.drive;
        if disabled {
            input.throttle = 0.;
            input.gear = Some(0);
            input.clutch = 1.;
        }
        let mut drive = self.power.step(s, input, speed, &self.state.wheels);
        if disabled {
            drive.torque.fill(0.);
            drive.load = 0.;
        }
        if s.instruments.is_some() {
            self.instruments
                .sample(self.state.speed, drive.steer, s.max_steer_deg.to_radians());
        }
        self.fx.braking = drive.brake > 0.01;
        self.fx.load += 0.18 * (drive.load - self.fx.load);
        let aerodynamic = -0.5
            * 1.225
            * (vel * vel.length() * s.drag_area + up * speed.powi(2) * s.downforce_area);
        // Apply the suspension continuously throughout Rapier's solver substeps.
        // A single up-front impulse biases the ride height at rest.
        world.bodies[self.handle].reset_forces(false);
        world.bodies[self.handle].reset_torques(false);
        world.bodies[self.handle].add_force(v(aerodynamic), true);
        for (i, w) in s.wheels.iter().enumerate() {
            let state = &mut self.state.wheels[i];
            self.previous[i] = *state;
            if self.crash.wheel(i) {
                continue;
            }
            let steering = w.steer * drive.steer;
            let tangent = ComplexField::tan(steering);
            state.steer = match s.steering {
                Steering::Parallel => steering,
                Steering::Ackermann => RealField::atan2(
                    tangent,
                    (1. - w.center[0] * tangent / self.wheelbase).max(0.05),
                ),
            };
            state.steer += state.toe_offset;
            let shock = self.crash.mechanics.shocks[i];
            if shock > 0. {
                state.steer += shock * (-w.center[0].signum() * 0.042 + 0.008 * state.angle.sin());
            }
            let rest = &mut self.patches[i];
            let mut patch = tire::Patch {
                forward: 0.,
                side: 0.,
                brake: drive.brake
                    * self
                        .state
                        .damage
                        .as_ref()
                        .and_then(|d| d.systems.as_ref())
                        .map_or(1., |t| 1. - t.brakes[i]),
                torque: drive.torque[i],
                load: state.load,
                grip: state.grip,
            };
            let Some(hit) = self.support[i] else {
                tire::solve(s, w, input, state, patch, rest);
                continue;
            };
            let (sin, cos) = ComplexField::sin_cos(state.steer);
            let fwd = q * DVec3::new(sin, 0., -cos);
            let side = fwd.cross(hit.normal).normalize_or_zero();
            let tangent = hit.normal.cross(side);
            patch.forward = hit.velocity.dot(tangent);
            patch.side = hit.velocity.dot(side);
            tire::solve(s, w, input, state, patch, rest);
            let force =
                v(hit.normal * state.load + tangent * state.longitudinal + side * state.lateral);
            world.bodies[self.handle].add_force_at_point(force, v(hit.point), true);
            if let Some(other) = hit.other {
                world.bodies[other].apply_impulse_at_point(-force * STEP, v(hit.point), true);
            }
        }
        if !disabled {
            self.power.couple(s, &mut self.state.wheels);
        }
    }
    pub(super) fn finish(&mut self, world: &PhysicsWorld, anchor: DVec3) {
        // Consume air once per completed step, before sampling the next
        // rolling radius. A dirty broad phase must never drain a tyre.
        self.crash.tyres.advance(&mut self.state.wheels);
        self.sample(world, anchor, false);
        self.pose(world, anchor);
        self.update_signals();
    }
    fn pose(&mut self, world: &PhysicsWorld, anchor: DVec3) {
        let body = &world.bodies[self.handle];
        let q = DQuat::from_array(body.rotation().to_array());
        let pos = gv(body.translation()) + anchor;
        let forward = q * DVec3::NEG_Z;
        let disabled = self.disabled();
        let st = &mut self.state;
        st.position = pos.to_array();
        st.rotation = q.to_array();
        st.velocity = body.linvel().to_array();
        st.forward = forward.to_array();
        st.speed = gv(body.linvel()).dot(forward);
        st.rpm = if disabled { 0. } else { self.power.rpm() };
        st.gear = if disabled { 0 } else { self.power.gear() };
        st.shifting = !disabled && self.power.shifting();
        for (i, (w, state)) in self.spec.wheels.iter().zip(&mut st.wheels).enumerate() {
            state.center = (pos
                + q * (DVec3::from_array(w.center)
                    + self.crash.mechanics.offset(i, w)
                    + DVec3::Y * state.compression))
                .to_array();
        }
    }
    pub(super) fn render(&self, objects: &mut World, origin: DVec3, alpha: f64) -> bool {
        let root = objects.get::<&Object>(self.root).unwrap();
        let pos = root.position;
        let q = root.rigid_rotation();
        drop(root);
        let mut changed = self.draw_instruments(objects, pos, q, origin, alpha);
        for (index, (panel, spec)) in self.panels.iter().zip(&self.spec.panels).enumerate() {
            if self.crash.panel(index) {
                continue;
            }
            changed |= panel.draw(spec, objects, pos, q, origin, alpha);
        }
        for (i, parts) in self.parts.iter().enumerate() {
            let w = &self.spec.wheels[i];
            let a = self.previous[i];
            let b = self.state.wheels[i];
            let compression = a.compression + (b.compression - a.compression) * alpha;
            let steer = a.steer + (b.steer - a.steer) * alpha;
            let spin = a.angle + ((b.angle - a.angle + PI).rem_euclid(TAU) - PI) * alpha;
            let hub = pos
                + q * (DVec3::from_array(w.center)
                    + self.crash.mechanics.offset(i, w)
                    + DVec3::Y * compression);
            let yaw = q * DQuat::from_rotation_y(-steer);
            let face = if w.flip {
                DQuat::from_rotation_y(PI)
            } else {
                DQuat::IDENTITY
            };
            for (e, rolling) in
                std::iter::once((parts.wheel, true)).chain(parts.upright.map(|e| (e, false)))
            {
                if rolling && self.crash.wheel(i) {
                    continue;
                }
                let scale = if rolling && w.model.is_none() && self.spec.wheel_model.is_none() {
                    Vec3::new(
                        w.width as f32,
                        (w.radius * 2.) as f32,
                        (w.radius * 2.) as f32,
                    )
                } else {
                    Vec3::ONE
                };
                let rot = if rolling {
                    yaw * DQuat::from_rotation_x(-spin) * face
                } else {
                    yaw * face
                };
                let mut obj = objects.get::<&mut Object>(e).unwrap();
                let m = Mat4::from_scale_rotation_translation(
                    scale,
                    rot.as_quat(),
                    (hub - origin).as_vec3(),
                );
                changed |= obj.place_rig(hub, m);
            }
            for (&entity, link) in parts.links.iter().zip(&w.links) {
                let (p, rot, scale) = link_pose(link, pos, q, hub, yaw);
                let mut obj = objects.get::<&mut Object>(entity).unwrap();
                let m = Mat4::from_scale_rotation_translation(
                    scale,
                    rot.as_quat(),
                    (p - origin).as_vec3(),
                );
                changed |= obj.place_rig(p, m);
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests;
