//! Fixed-step dynamics in world space. The render origin never enters Rapier.
use crate::scene::{Object, Shape};
use glam::{DQuat, DVec3, Mat4, Vec3};
use hecs::{Entity, World};
use rapier3d_f64::prelude::{
    ColliderBuilder, PhysicsWorld, Pose, RigidBodyBuilder, RigidBodyHandle, Vector,
};
use std::collections::BTreeMap;

const STEP: f64 = 1. / 120.;
const MAX_STEPS: usize = 12;

mod character;
mod vehicle;
pub use character::CharacterPose;
pub(crate) use vehicle::{PanelParts, Particle, ParticleKind, VehicleParts, WheelParts};

#[cfg(feature = "physics-check")]
mod trace;
#[cfg(feature = "physics-check")]
pub use trace::{physics_trace, vehicle_trace, vehicle_trial};

// Validate before replacing an existing entity or collider.
pub struct BodySpec {
    dynamic: bool,
    pub(crate) grip: f32,
    collider: ColliderBuilder,
    size: Vec3,
}

impl BodySpec {
    #[cfg(test)]
    pub fn decode(code: f32, shape: &Shape, size: Vec3) -> Result<Option<Self>, String> {
        let dynamic = match code {
            0. => return Ok(None),
            1. => false,
            2. => true,
            _ => return Err("Invalid body mode".into()),
        };
        Self::new(dynamic, shape, size).map(Some)
    }

    pub(crate) fn new(dynamic: bool, shape: &Shape, size: Vec3) -> Result<Self, String> {
        if !size.is_finite() || size.min_element() <= 0. {
            return Err("Expected a positive body size".into());
        }
        let [x, y, z] = (size.as_dvec3() * 0.5).to_array();
        let collider = match shape {
            Shape::Box => ColliderBuilder::cuboid(x, y, z),
            Shape::Sphere if x == y && x == z => ColliderBuilder::ball(x),
            Shape::Sphere => return Err("Sphere bodies require a uniform diameter".into()),
            // A finite slab with its top on the mesh plane. Ground size.y is visual scale.
            Shape::Ground if !dynamic => {
                ColliderBuilder::cuboid(x, 0.5, z).translation(Vector::new(0., -0.5, 0.))
            }
            Shape::Ground => return Err("Ground only supports a fixed body".into()),
            _ => return Err("Models do not support a body".into()),
        };
        Ok(Self {
            dynamic,
            grip: 1.,
            collider,
            size,
        })
    }
}

struct Binding {
    handle: RigidBodyHandle,
    size: Vec3,
    // The pose immediately before the most recent *physics* step. Render history stays in Object.
    previous: Pose,
}

pub struct Physics {
    world: PhysicsWorld,
    bindings: BTreeMap<Entity, Binding>,
    player: Option<character::Character>,
    vehicles: BTreeMap<u32, vehicle::Rig>,
    anchor: DVec3,
    bank: f64,
    settled: bool,
    queries_dirty: bool,
}

impl Default for Physics {
    fn default() -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0., -9.81, 0.);
        let parameters = &mut world.integration_parameters;
        parameters.dt = STEP;
        parameters.num_solver_iterations = 4;
        parameters.contact_softness.natural_frequency = 120.;
        parameters.static_contact_softness.natural_frequency = 240.;
        Self {
            world,
            bindings: BTreeMap::new(),
            player: None,
            vehicles: BTreeMap::new(),
            anchor: DVec3::ZERO,
            bank: 0.,
            settled: false,
            queries_dirty: false,
        }
    }
}

impl Physics {
    fn authored_position(&mut self, position: DVec3) -> DVec3 {
        // Pick a fixed world-space reference for this group of bodies. Matching
        // authoring coordinates must give the same contact inputs when a whole
        // scene is translated. Discard only packet round-off (<= 5 nm per axis)
        // on spawn/teleport, never during integration.
        if self.is_empty() {
            self.anchor = (position / 200.).round() * 200.;
        }
        ((position - self.anchor) * 1e8).round() / 1e8
    }

    pub fn insert(&mut self, entity: Entity, spec: BodySpec, position: DVec3, yaw: f32) {
        let body = if spec.dynamic {
            RigidBodyBuilder::dynamic()
        } else {
            RigidBodyBuilder::fixed()
        };
        let body = body.rotation(Vector::Y * f64::from(yaw));
        self.insert_body(entity, spec, position, body);
    }

    pub(crate) fn insert_oriented(
        &mut self,
        entity: Entity,
        spec: BodySpec,
        position: DVec3,
        rotation: DQuat,
    ) {
        let rotation = rapier3d_f64::prelude::Rotation::from_array(rotation.normalize().to_array());
        let body = if spec.dynamic {
            RigidBodyBuilder::dynamic()
        } else {
            RigidBodyBuilder::fixed()
        };
        self.insert_body(
            entity,
            spec,
            position,
            body.pose(Pose::from_rotation(rotation)),
        );
    }

    fn insert_body(
        &mut self,
        entity: Entity,
        spec: BodySpec,
        position: DVec3,
        body: RigidBodyBuilder,
    ) {
        let local = self.authored_position(position);
        let body = body.translation(Vector::from_array(local.to_array()));
        let collider = spec
            .collider
            .friction(0.6 * f64::from(spec.grip))
            .density(1.)
            .restitution(0.);
        let handle = self.world.insert(body, collider).0;
        self.settled = false;
        self.queries_dirty = true;
        self.bindings.insert(
            entity,
            Binding {
                handle,
                size: spec.size,
                previous: *self.world.bodies[handle].position(),
            },
        );
    }

    pub fn remove(&mut self, entity: Entity) {
        if let Some(binding) = self.bindings.remove(&entity) {
            self.vehicles.retain(|_, rig| {
                if rig.handle == binding.handle {
                    rig.crash.clear(&mut self.world);
                    false
                } else {
                    true
                }
            });
            self.world.remove_body(binding.handle);
            self.settled = false;
            self.queries_dirty = true;
        }
    }

    pub(crate) fn is_dynamic(&self, entity: Entity) -> bool {
        self.bindings
            .get(&entity)
            .is_some_and(|b| self.world.bodies[b.handle].is_dynamic())
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn editor_fixed(&self, entity: Entity) -> bool {
        self.bindings.contains_key(&entity) && !self.is_dynamic(entity)
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn insert_fixed_rotated(
        &mut self,
        entity: Entity,
        shape: &Shape,
        position: DVec3,
        size: Vec3,
        rotation: glam::Quat,
    ) -> Result<(), String> {
        let spec = BodySpec::new(false, shape, size)?;
        let rotation =
            rapier3d_f64::prelude::Rotation::from_array(rotation.as_dquat().normalize().to_array());
        let body = RigidBodyBuilder::fixed().pose(Pose::from_rotation(rotation));
        self.insert_body(entity, spec, position, body);
        Ok(())
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn edit_fixed(
        &mut self,
        entity: Entity,
        shape: &Shape,
        position: DVec3,
        size: Vec3,
        rotation: glam::Quat,
    ) -> Result<(), String> {
        if self.editor_fixed(entity) {
            let spec = BodySpec::new(false, shape, size)?;
            // Düzenleme sırasında simülasyon bekler. İlk zemin ve kamera
            // sorgusu için çarpışma şeklini doğru dönüşle oluştur.
            let rotation = rapier3d_f64::prelude::Rotation::from_array(
                rotation.as_dquat().normalize().to_array(),
            );
            let body = RigidBodyBuilder::fixed().pose(Pose::from_rotation(rotation));
            self.remove(entity);
            self.insert_body(entity, spec, position, body);
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty() && self.player.is_none()
    }

    // A TS set() authors a complete pose. Rebuild to clear old impulses and preserve
    // the exact scale, even when the edit changes shape dimensions or moves a fixed support.
    pub fn reset_pose(
        &mut self,
        entity: Entity,
        shape: &Shape,
        position: DVec3,
        size: Vec3,
        yaw: f32,
    ) -> Result<(), String> {
        if let Some(binding) = self.bindings.get(&entity) {
            let dynamic = self.world.bodies[binding.handle].is_dynamic();
            let spec = BodySpec::new(dynamic, shape, size)?;
            self.remove(entity);
            self.insert(entity, spec, position, yaw);
        }
        Ok(())
    }

    pub fn advance(&mut self, objects: &mut World, origin: DVec3, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0. {
            return false;
        }
        self.bank += f64::from(dt).min(STEP * MAX_STEPS as f64);
        let steps = ((self.bank / STEP) as usize).min(MAX_STEPS);
        self.bank -= steps as f64 * STEP;
        // Pose edits and removals invalidate sleep. Origin shifts have already
        // rebuilt the matrices, so the idle world does not need another pass.
        if self.settled && self.player.is_none() && self.vehicles.is_empty() {
            return false;
        }
        for i in 0..steps {
            if !self.settled {
                if i + 1 == steps {
                    for binding in self.bindings.values_mut() {
                        binding.previous = *self.world.bodies[binding.handle].position();
                    }
                }
                for rig in self.vehicles.values_mut() {
                    rig.apply(&mut self.world, self.anchor, self.queries_dirty);
                }
                self.sweep_debris();
                self.world.step_with_events(&vehicle::ReleaseContacts, &());
                for rig in self.vehicles.values_mut() {
                    rig.finish(&self.world, self.anchor);
                    rig.impact(&mut self.world, self.anchor);
                }
                // Finish reading both sides of each solver pair before resizing.
                for rig in self.vehicles.values_mut() {
                    rig.update_shell(&mut self.world);
                }
                self.queries_dirty = false;
            }
            // Query the updated broad phase. Walking never wakes the rigid
            // bodies, so a static level can keep its solver asleep.
            if let Some(player) = &mut self.player {
                player.step(&self.world, self.settled);
            }
        }
        if self.settled {
            return false;
        }
        let alpha = (self.bank / STEP).clamp(0., 1.);
        let mut changed = false;
        self.settled = steps != 0 && self.vehicles.is_empty();
        for (&entity, binding) in &self.bindings {
            let body = &self.world.bodies[binding.handle];
            if !body.is_dynamic() {
                continue;
            }
            self.settled &= body.is_sleeping();
            let current = body.position();
            let pose = if *current == binding.previous || body.is_sleeping() {
                *current
            } else {
                binding.previous.lerp(current, alpha)
            };
            let object = objects
                .query_one_mut::<&mut Object>(entity)
                .expect("stale physics entity");
            let position = self.anchor + DVec3::from_array(pose.translation.to_array());
            let rotation = DQuat::from_array(pose.rotation.to_array()).as_quat();
            let transform = Mat4::from_scale_rotation_translation(
                binding.size,
                rotation,
                (position - origin).as_vec3(),
            );
            if self.vehicles.contains_key(&object.id) {
                changed |= object.place_rig(position, transform);
            } else {
                changed |= object.transform != transform;
                object.position = position;
                object.transform = transform;
            }
        }
        for rig in self.vehicles.values() {
            changed |= rig.render(objects, origin, alpha);
            changed |= rig.draw_debris(&self.world, objects, self.anchor, origin, alpha);
        }
        changed
    }
}

#[cfg(test)]
mod tests;
