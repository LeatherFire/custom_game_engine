//! Project a batch of candidate positions onto one selected rigid mesh.
//! Reuse picking data and world transforms. Test each triangle only against
//! points within its projected XZ range. No readback, permanent acceleration
//! structure, mesh clone or game component.
use super::*;
use crate::{
    document::{Mesh as Kind, scatter::MAX_SAMPLES},
    editor_scene::SpawnSpec,
};
use std::collections::HashMap;

type Hit = Option<(f64, f64)>; // Absolute height, slope in degrees.

struct SampleSet<'a> {
    points: &'a [[f64; 2]],
    order: Vec<usize>,
    hits: Vec<Hit>,
}
impl<'a> SampleSet<'a> {
    fn new(points: &'a [[f64; 2]]) -> Self {
        let mut order: Vec<_> = (0..points.len()).collect();
        order.sort_unstable_by(|&a, &b| points[a][0].total_cmp(&points[b][0]));
        Self {
            points,
            order,
            hits: vec![None; points.len()],
        }
    }

    fn surface<I: Copy + Into<u32>>(
        &mut self,
        positions: &[Vec3],
        indices: &[I],
        base: DVec3,
        basis: glam::DMat3,
    ) {
        let vertex = |i: I| base + basis * positions[i.into() as usize].as_dvec3();
        for tri in indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(vertex);
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            let left = self.order.partition_point(|&i| self.points[i][0] < lo.x);
            if left == self.order.len() || self.points[self.order[left]][0] > hi.x {
                continue;
            }
            let u = b - a;
            let v = c - a;
            let normal = u.cross(v);
            if normal.y.abs() < 1e-13 {
                continue;
            }
            let mut slope = None;
            for &i in &self.order[left..] {
                let [x, z] = self.points[i];
                if x > hi.x {
                    break;
                }
                if z < lo.z || z > hi.z || self.hits[i].is_some_and(|(top, _)| hi.y <= top) {
                    continue;
                }
                let s = ((z - a.z) * v.x - (x - a.x) * v.z) / normal.y;
                let t = (u.z * (x - a.x) - u.x * (z - a.z)) / normal.y;
                if s < -1e-10 || t < -1e-10 || s + t > 1. + 1e-10 {
                    continue;
                }
                let y = a.y + u.y * s + v.y * t;
                if self.hits[i].is_none_or(|(top, _)| y > top) {
                    let degrees = *slope
                        .get_or_insert_with(|| normal.y.abs().atan2(normal.x.hypot(normal.z)));
                    self.hits[i] = Some((y, 90. - degrees.to_degrees()));
                }
            }
        }
    }
}
impl Engine {
    #[doc(hidden)]
    pub fn editor_scatter_surface(
        &self,
        key: u64,
        points: &[[f64; 2]],
    ) -> Result<Vec<Hit>, String> {
        if points.len() > MAX_SAMPLES || points.iter().flatten().any(|x| !x.is_finite()) {
            return Err("Invalid point set".into());
        }
        let scene = self.editor_source();
        let entity = Entity::from_bits(key).ok_or("Invalid surface ID")?;
        let object = scene
            .world
            .get::<&Object>(entity)
            .map_err(|_| "Stale surface")?;
        let meshes = self
            .assets
            .meshes
            .get(&object.shape)
            .ok_or("Surface unavailable")?;
        if scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity))
            || scene.world.satisfies::<&Playback>(entity).unwrap_or(false)
            || meshes.iter().any(|m| m.plant.is_some())
        {
            return Err("Sabit bir yüzey seç / Select a rigid surface".into());
        }
        let mut samples = SampleSet::new(points);
        let basis = Mat3::from_mat4(object.transform).as_dmat3();
        for surface in meshes.iter().filter_map(triangles) {
            match &surface.indices {
                Indices::Narrow(i) => {
                    samples.surface(&surface.positions, i, object.position, basis)
                }
                Indices::Wide(i) => samples.surface(&surface.positions, i, object.position, basis),
            }
        }
        Ok(samples.hits)
    }

    // A single traversal avoids an O(n²) object-key lookup on large levels.
    #[doc(hidden)]
    pub fn editor_scatter_bounds(&self) -> HashMap<u32, [[f64; 3]; 2]> {
        let scene = self.editor_source();
        scene
            .world
            .query::<&Object>()
            .iter()
            .filter_map(|(_, o)| {
                let (low, high) = bounds(self.assets.meshes.get(&o.shape)?)?;
                let basis = Mat3::from_mat4(o.transform).as_dmat3();
                let midpoint = o.position + basis * ((low + high) * 0.5).as_dvec3();
                let half = basis.abs() * ((high - low) * 0.5).as_dvec3();
                Some((o.id, [(midpoint - half).into(), (midpoint + half).into()]))
            })
            .collect()
    }

    #[doc(hidden)]
    pub fn editor_scatter_bottom(&mut self, mesh: &Kind) -> Result<f64, String> {
        self.editor_mesh_bottom(mesh, DVec3::Y)
    }

    /// World up expressed in mesh space, including the full scale of the branch.
    #[doc(hidden)]
    pub fn editor_mesh_bottom(&mut self, mesh: &Kind, vertical: DVec3) -> Result<f64, String> {
        let shape = match mesh {
            Kind::Model(p) => {
                self.editor_spawn_shape(&SpawnSpec::default_model(p.clone(), [0.; 3]))?
            }
            Kind::Box => crate::scene::Shape::Box,
            Kind::Sphere => crate::scene::Shape::Sphere,
            Kind::Ground => return Err("Unsupported ground instance".into()),
        };
        if let Some(bottom) = self
            .assets
            .meshes
            .get(&shape)
            .into_iter()
            .flatten()
            .filter_map(triangles)
            .map(|s| s.bottom(vertical))
            .reduce(f64::min)
            && bottom.is_finite()
        {
            return Ok(bottom);
        }
        if matches!(mesh, Kind::Box) {
            return Ok(-0.5 * vertical.abs().element_sum());
        }
        if matches!(mesh, Kind::Sphere) {
            return Ok(-0.5 * vertical.length());
        }
        Err("Model tabanı okunamadı / Missing model bounds".into())
    }
}

#[test]
fn scatter_projection_finds_the_highest_slope_and_holes_at_100_km() {
    let mut samples = SampleSet::new(&[
        [100001., -69999.],
        [100000., -70000.],
        [100005., -69999.],
        [99999., -70000.],
    ]);
    let base = DVec3::new(100000., 10., -70000.);
    let pos = [
        Vec3::ZERO,
        Vec3::X * 2.,
        Vec3::Z * 2. + Vec3::Y,
        Vec3::Z * 2.,
    ];
    let scale = glam::DMat3::from_diagonal(DVec3::new(1., 2., 1.));
    samples.surface(&pos, &[0u16, 1, 3, 0, 1, 2, 0, 1, 1], base, scale);
    samples.surface(&pos, &[3u32, 1, 0], base - DVec3::Y * 0.5, scale);
    let (y, slope) = samples.hits[0].unwrap();
    assert!((y - 11.).abs() < 1e-10 && (slope - 45.).abs() < 1e-10);
    assert_eq!(samples.hits[1], Some((10., 0.)));
    assert!(samples.hits[2].is_none() && samples.hits[3].is_none());
}
