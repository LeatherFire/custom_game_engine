//! Persistent coarse compression of the original rounded boxes. The cells
//! tile the *inner* box before adding its radius. Adjacent cells therefore
//! have no gaps and merging unchanged neighbours cannot restore lost volume.
use super::*;
use rapier3d_f64::prelude::{Collider, SharedShape};

const STEP_M: f64 = 0.025;
type Insets = [u8; 6];

#[derive(Default)]
pub(super) struct Crush {
    grid: Option<Box<Grid>>,
    original: Option<SharedShape>,
    dirty: bool,
}
#[derive(Default)]
struct Grid {
    base: [[Insets; 4]; 8],
    top: [[Insets; 3]; 3],
}

struct Shell {
    center: DVec3,
    half: DVec3,
    radius: f64,
}
impl Shell {
    fn new(center: DVec3, size: DVec3, radius: f64) -> Self {
        Self {
            center,
            half: size * 0.5 - DVec3::splat(radius),
            radius,
        }
    }
    fn base(s: &VehicleSpec) -> Self {
        Self::new(DVec3::ZERO, s.size.into(), 0.045)
    }
    fn roof(s: &VehicleSpec) -> Option<Self> {
        cabin(s).map(|(c, d)| Self::new(c, d, (d.min_element() * 0.4).min(0.085)))
    }
    fn cell<const X: usize, const Z: usize>(&self) -> DVec3 {
        2. * self.half / DVec3::new(X as f64, 1., Z as f64)
    }
    fn press<const X: usize, const Z: usize>(
        &self,
        cells: &mut [[Insets; X]; Z],
        hit: &damage::Hit,
        radius: f64,
        depth: f64,
        repeat: bool,
    ) -> bool {
        let axis = hit.direction.abs().max_position();
        let positive = hit.direction[axis] > 0.;
        let slot = 2 * axis + usize::from(positive);
        let stride = self.cell::<X, Z>();
        let cap = (stride[axis] * 0.40 / STEP_M).floor().min(10.) as u8;
        let mut changed = false;
        for (z, row) in cells.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                if (axis == 0 && x != if positive { X - 1 } else { 0 })
                    || (axis == 2 && z != if positive { Z - 1 } else { 0 })
                {
                    continue;
                }
                let min = self.center - self.half + stride * DVec3::new(x as f64, 0., z as f64);
                let mut distance = hit.point - hit.point.clamp(min, min + stride);
                distance[axis] = 0.;
                let influence = (1. - distance.length_squared() / radius.powi(2)).max(0.);
                let old = cell[slot];
                let additional = if repeat {
                    old as f64 * STEP_M * 0.72
                } else {
                    0.
                };
                let level = ((depth * 0.82 * influence + additional) / STEP_M).floor() as u8;
                if level.min(cap) > old {
                    cell[slot] = level.min(cap);
                    changed = true
                }
            }
        }
        changed
    }
    fn boxes<const X: usize, const Z: usize>(
        &self,
        cells: &[[Insets; X]; Z],
        out: &mut Vec<(Pose, SharedShape)>,
    ) {
        let stride = self.cell::<X, Z>();
        let mut used = [[false; X]; Z];
        for z in 0..Z {
            for x in 0..X {
                if used[z][x] {
                    continue;
                }
                let c = cells[z][x];
                let mut right = x + 1;
                while right < X && !used[z][right] && cells[z][right] == c {
                    right += 1
                }
                let mut end = z + 1;
                while end < Z && (x..right).all(|i| !used[end][i] && cells[end][i] == c) {
                    end += 1
                }
                for row in &mut used[z..end] {
                    row[x..right].fill(true)
                }
                let low = DVec3::new(c[0] as f64, c[2] as f64, c[4] as f64) * STEP_M;
                let high = DVec3::new(c[1] as f64, c[3] as f64, c[5] as f64) * STEP_M;
                let min =
                    self.center - self.half + stride * DVec3::new(x as f64, 0., z as f64) + low;
                let max = self.center - self.half
                    + stride * DVec3::new(right as f64, 1., end as f64)
                    - high;
                let h = (max - min) * 0.5;
                out.push((
                    Pose::from_translation(v((min + max) * 0.5)),
                    SharedShape::round_cuboid(h.x, h.y, h.z, self.radius),
                ));
            }
        }
    }
}

impl Crush {
    pub(super) fn record(&mut self, s: &VehicleSpec, hit: &damage::Hit, strength: f64) {
        if strength < 0.13 {
            return;
        }
        let (radius, depth) = hit.footprint(s, strength);
        if depth < STEP_M {
            return;
        }
        let grid = self.grid.get_or_insert_with(Box::default);
        // The wear path can submit an increasing absolute load every few
        // steps. Only a fresh, debounced impact may compound the old dent.
        let repeat = hit.delta > s.damage.as_ref().unwrap().threshold_mps;
        self.dirty |=
            if let Some(roof) = Shell::roof(s).filter(|_| hit.point.y > s.size[1] * 0.5 + 0.015) {
                roof.press(&mut grid.top, hit, radius, depth, repeat)
            } else {
                Shell::base(s).press(&mut grid.base, hit, radius, depth, repeat)
            };
    }
    fn install(&mut self, s: &VehicleSpec, c: &mut Collider) {
        let g = self.grid.as_ref().unwrap();
        let mut parts = Vec::with_capacity(8);
        Shell::base(s).boxes(&g.base, &mut parts);
        if let Some(r) = Shell::roof(s) {
            r.boxes(&g.top, &mut parts)
        }
        self.original
            .get_or_insert_with(|| c.shared_shape().clone());
        // Chassis mass, inertia and CoM are explicit in insert_vehicle.
        // Keep the same collider, filters, friction, CCD and owner.
        c.set_shape(SharedShape::compound(parts));
        self.dirty = false;
    }
    pub(super) fn restore(&mut self, c: &mut Collider) {
        if let Some(shape) = self.original.take() {
            c.set_shape(shape)
        }
    }
}
impl Rig {
    pub(in crate::physics) fn update_shell(&mut self, world: &mut PhysicsWorld) {
        if self.crash.crush.dirty {
            let id = world.bodies[self.handle].colliders()[0];
            self.crash
                .crush
                .install(&self.spec, &mut world.colliders[id]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{Commands, Vehicle},
        scene::Scene,
    };
    fn edge(c: &Collider, x: f64, z: f64) -> f64 {
        let ray = Ray::new(Vector::new(x, 0., z), Vector::new(-x.signum(), 0., 0.));
        c.shape().cast_local_ray(&ray, 10., true).unwrap()
    }
    #[test]
    fn damaged_shell_preserves_inertia_and_restores_same_collider() {
        let mut s = Scene::default();
        let mut cmd = Commands::default();
        let spec = VehicleSpec {
            damage: Some(Default::default()),
            ..Default::default()
        };
        let id = cmd.vehicle(Vehicle::new(spec)).unwrap().get();
        s.apply_commands(&mut cmd).unwrap();
        let p = s.physics.as_mut().unwrap();
        let rig = p.vehicles.get_mut(&id).unwrap();
        let body = rig.handle;
        let c = p.world.bodies[body].colliders()[0];
        let original = p.world.colliders[c].mass_properties();
        let start = edge(&p.world.colliders[c], 3., -0.5);
        let mut previous = start;
        let shot = damage::Hit {
            delta: 15.,
            point: DVec3::new(rig.spec.size[0] * 0.5, 0., -0.5),
            direction: DVec3::X,
            span: 0.12,
            tangent: DVec3::ZERO,
        };
        for strength in [0.005, 0.34, 0.84, 1.] {
            rig.crash.crush.record(&rig.spec, &shot, strength);
            rig.update_shell(&mut p.world);
            p.world.step_with_events(&damage::ReleaseContacts, &());
            let col = &p.world.colliders[c];
            assert_eq!(col.mass_properties(), original);
            assert_eq!(p.world.bodies[body].colliders(), &[c]);
            let now = edge(col, 3., -0.5);
            eprintln!("shell strength={strength} inward_m={:.3}", now - start);
            assert!((edge(col, -3., -0.5) - start).abs() < 1e-6);
            assert!((edge(col, 3., 1.9) - start).abs() < 1e-6);
            assert!(now >= previous);
            if strength < 0.01 {
                assert_eq!(now, start)
            } else if strength < 1. {
                assert!(now > previous)
            }
            previous = now;
        }
        p.reset_vehicle(id, None).unwrap();
        assert_eq!(edge(&p.world.colliders[c], 3., -0.5), start);
    }
}
