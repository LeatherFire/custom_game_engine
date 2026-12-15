//! One driver, two solvers. Creation, readback and destruction stay outside timed steps.
use rapier3d_f64::prelude::*;
use std::ffi::c_void;
use std::ptr::NonNull;

pub const DT: f64 = 1.0 / 120.0;
pub type Point = [f64; 3];
pub type State = [f64; 14]; // xyz, quaternion xyzw, velocity xyz, angular velocity xyz, asleep

#[derive(Clone, Copy)]
#[repr(i32)]
pub enum Kind {
    Floor,
    Box,
    Ball,
}

#[derive(Clone, Copy)]
#[repr(i32)]
pub enum Profile {
    Base,
    Tight,
    Extra,
}

impl Profile {
    pub fn name(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Tight => "tight",
            Self::Extra => "extra",
        }
    }
}

pub trait Backend {
    const NAME: &'static str;
    fn new(allow_sleep: bool, profile: Profile) -> Self;
    fn add(&mut self, kind: Kind, center: Point, half: Point);
    fn step(&mut self);
    fn read(&self, i: usize) -> State;
}

pub struct Rapier {
    world: PhysicsWorld,
    ids: Vec<RigidBodyHandle>,
    allow_sleep: bool,
}

impl Backend for Rapier {
    const NAME: &'static str = "Rapier";
    fn new(allow_sleep: bool, profile: Profile) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0., -9.81, 0.);
        world.integration_parameters.dt = DT;
        // Rapier 0.36.1: normalized_allowed_linear_error affects CCD,
        // not discrete contact bias. Avoid a false equivalence with Jolt.
        world.integration_parameters.max_ccd_substeps = 0;
        if !matches!(profile, Profile::Base) {
            // Stiffen contacts under load. These are spring frequencies, not step rates.
            world
                .integration_parameters
                .contact_softness
                .natural_frequency = 120.;
            world
                .integration_parameters
                .static_contact_softness
                .natural_frequency = 240.;
        }
        if matches!(profile, Profile::Extra) {
            world.integration_parameters.num_solver_iterations *= 2;
        }
        Self {
            world,
            ids: vec![],
            allow_sleep,
        }
    }

    fn add(&mut self, kind: Kind, center: Point, [x, y, z]: Point) {
        let body = match kind {
            Kind::Floor => RigidBodyBuilder::fixed(),
            _ => RigidBodyBuilder::dynamic().can_sleep(self.allow_sleep),
        }
        .translation(Vector::from_array(center))
        .linear_damping(0.)
        .angular_damping(0.);
        let shape = match kind {
            Kind::Ball => ColliderBuilder::ball(x),
            _ => ColliderBuilder::cuboid(x, y, z),
        }
        .friction(0.6)
        .density(1.)
        .restitution(0.);
        self.ids.push(self.world.insert(body, shape).0);
    }

    fn step(&mut self) {
        self.world.step();
    }

    fn read(&self, i: usize) -> State {
        let body = &self.world.bodies[self.ids[i]];
        let mut state = [0.; 14];
        state[..3].copy_from_slice(&body.translation().to_array());
        state[3..7].copy_from_slice(&body.rotation().to_array());
        state[7..10].copy_from_slice(&body.linvel().to_array());
        state[10..13].copy_from_slice(&body.angvel().to_array());
        state[13] = u8::from(body.is_sleeping()).into();
        state
    }
}

unsafe extern "C" {
    fn jolt_init();
    fn jolt_shutdown();
    fn jolt_create(allow_sleep: bool, profile: Profile) -> *mut c_void;
    fn jolt_destroy(ptr: *mut c_void);
    fn jolt_add(
        ptr: *mut c_void,
        kind: i32,
        x: f64,
        y: f64,
        z: f64,
        hx: f64,
        hy: f64,
        hz: f64,
    ) -> bool;
    fn jolt_step(ptr: *mut c_void, dt: f64) -> bool;
    fn jolt_read(ptr: *mut c_void, i: u32, out: *mut f64);
}

// Only called by the single-threaded CLI. No world escapes the benchmark.
pub fn with_jolt(run: fn()) {
    unsafe { jolt_init() };
    run();
    unsafe { jolt_shutdown() };
}

pub struct Jolt {
    ptr: NonNull<c_void>,
    count: usize,
}

impl Drop for Jolt {
    fn drop(&mut self) {
        unsafe { jolt_destroy(self.ptr.as_ptr()) };
    }
}

impl Backend for Jolt {
    const NAME: &'static str = "Jolt";
    fn new(allow_sleep: bool, profile: Profile) -> Self {
        let ptr = NonNull::new(unsafe { jolt_create(allow_sleep, profile) }).unwrap();
        Self { ptr, count: 0 }
    }

    fn add(&mut self, kind: Kind, [x, y, z]: Point, [hx, hy, hz]: Point) {
        assert!(unsafe { jolt_add(self.ptr.as_ptr(), kind as i32, x, y, z, hx, hy, hz) });
        self.count += 1;
    }

    fn step(&mut self) {
        assert!(unsafe { jolt_step(self.ptr.as_ptr(), DT) });
    }

    fn read(&self, i: usize) -> State {
        assert!(i < self.count);
        let mut state = [0.; 14];
        unsafe { jolt_read(self.ptr.as_ptr(), i as u32, state.as_mut_ptr()) };
        state
    }
}
