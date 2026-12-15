//! Nested index ranges over the original model vertices. No second draw,
//! new vertex format or stochastic holes during a change in detail.
use crate::{
    mesh::{Mesh, Vertex},
    wind::Plant,
};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::{collections::HashMap, ops::Range};

pub mod rigid;

pub const STEPS: usize = 4;
pub type Levels = [Range<u32>; STEPS];

// Trees span many more pixels than ground cover. Use smaller fractions of
// the plant height to pick useful sampling points on the error curve.
fn unit(kind: Plant, height: f32) -> f32 {
    height * if kind == Plant::Tree { 0.00015 } else { 0.002 }
}

pub fn scale(model: Mat4) -> f32 {
    // Scene transforms are rotation times (potentially nonuniform) scale.
    model
        .x_axis
        .length_squared()
        .max(model.y_axis.length_squared())
        .max(model.z_axis.length_squared())
        .sqrt()
}

// A displacement along the view axis also moves the projection near
// the edges of a wide lens. Bound its magnification at the corners.
pub fn pixel_scale(width: f32, height: f32, fov: f32) -> f32 {
    let focal = 0.5 * height / (fov.to_radians() * 0.5).tan();
    focal.hypot(0.5 * width.hypot(height))
}

pub fn camera_density(depth: Vec4, min: Vec3, max: Vec3, focal: f32) -> f32 {
    // W is linear eye depth, independent of the temporal jitter in X/Y.
    let nearest =
        depth.dot(((min + max) * 0.5).extend(1.)) - depth.truncate().abs().dot((max - min) * 0.5);
    if nearest > 0.05 {
        focal / nearest
    } else {
        f32::INFINITY
    }
}

pub fn select(plant: (Plant, f32), density: f32, id: u32, previous: usize) -> usize {
    // Stagger adjacent IDs with a stable multiplicative hash. Switch back
    // to more detail before the estimated error approaches half a pixel.
    let phase = id.wrapping_mul(0x9e3779b9) as f32 / u32::MAX as f32;
    choose(plant, density, 0.36 + 0.06 * phase, previous)
}

pub fn shadow(plant: (Plant, f32), texels_per_unit: f32) -> usize {
    choose(plant, texels_per_unit, 0.16, 0)
}

fn choose(plant: (Plant, f32), density: f32, budget: f32, previous: usize) -> usize {
    step_for(unit(plant.0, plant.1) * density, budget, previous)
}

fn step_for(mut error: f32, budget: f32, previous: usize) -> usize {
    let mut level = 0;
    while level < STEPS && error <= budget * if level < previous { 1.18 } else { 1. } {
        level += 1;
        error *= 2.;
    }
    level
}

type Fan = Vec<[usize; 2]>;

pub fn seams(meshes: &[Mesh]) -> Vec<Vec<bool>> {
    let mut locked: Vec<_> = meshes
        .iter()
        .map(|m| vec![false; m.vertices.len()])
        .collect();
    let mut seen = HashMap::new();
    for (part, mesh) in meshes.iter().enumerate() {
        for (i, v) in mesh.vertices.iter().enumerate() {
            // Split UVs, hard normals and shared material boundaries must
            // stay coincident even when the parts simplify independently.
            let key = v.position.map(|x| if x == 0. { 0 } else { x.to_bits() });
            if let Some((other, j)) = seen.insert(key, (part, i)) {
                locked[part][i] = true;
                locked[other][j] = true;
            }
        }
    }
    locked
}

// Find a pair of surviving neighbours that reproduces the removed sample
// in texture space. Penalize curvature, UV drift and long spans that would
// otherwise straighten visibly when the wind bends a frond.
fn cost(v: &Vertex, a: &Vertex, b: &Vertex, plant_height: Option<f32>) -> f32 {
    let u = Vec2::from(v.uv) - Vec2::from(a.uv);
    let du = Vec2::from(b.uv) - Vec2::from(a.uv);
    // A rigid untextured part can have no UVs. Project onto its actual
    // edge rather than manufacturing a chart or changing the vertex data.
    let flat_uv = plant_height.is_none() && a.uv == b.uv && a.uv == v.uv;
    let t = if flat_uv {
        let edge = Vec3::from(b.position) - Vec3::from(a.position);
        (Vec3::from(v.position) - Vec3::from(a.position)).dot(edge) / edge.length_squared()
    } else {
        u.dot(du) / du.length_squared()
    };
    if !(0.05..0.95).contains(&t)
        || a.color != v.color
        || b.color != v.color
        || a.tangent[3] != v.tangent[3]
        || b.tangent[3] != v.tangent[3]
    {
        return f32::INFINITY;
    }
    let delta = |x: [f32; 3], y: [f32; 3], z: [f32; 3]| {
        Vec3::from(x).distance(Vec3::from(y).lerp(Vec3::from(z), t))
    };
    let tangent = |v: &Vertex| Vec4::from(v.tangent).truncate().to_array();
    if delta(v.normal, a.normal, b.normal) > 0.18
        || delta(tangent(v), tangent(a), tangent(b)) > 0.25
    {
        return f32::INFINITY;
    }
    let span = Vec3::from(a.position).distance(Vec3::from(b.position));
    let drift = if flat_uv {
        0.
    } else {
        (u - t * du).length() * span / du.length()
    };
    let bend = plant_height.map_or(0., |height| 0.18 * t * (1. - t) * span * span / height);
    delta(v.position, a.position, b.position) + drift + bend
}

fn valid(fan: &Fan, vertices: &[Vertex], i: usize, a: usize, rigid: bool) -> bool {
    let p = |i: usize| Vec3::from(vertices[i].position);
    let uv = |i: usize| Vec2::from(vertices[i].uv);
    fan.iter().all(|&[j, k]| {
        if j == a || k == a {
            return true;
        }
        let winding = |x| (uv(k) - uv(j)).perp_dot(uv(x) - uv(j));
        let normal = |x| (p(k) - p(j)).cross(p(x) - p(j));
        let (n, m) = (normal(i), normal(a));
        let uniform = rigid && uv(i) == uv(a) && uv(j) == uv(a) && uv(k) == uv(a);
        (uniform || winding(i) * winding(a) > 0.)
            && n.dot(m) > (if rigid { 0.97 } else { 0.8 }) * n.length() * m.length()
    })
}

fn candidate(
    i: usize,
    fans: &[Fan],
    vertices: &[Vertex],
    plant_height: Option<f32>,
) -> Option<(f32, usize)> {
    let rigid = plant_height.is_none();
    let fan = &fans[i];
    // Never simplify an isolated triangle or either half of a leaf card.
    if !(2..=16).contains(&fan.len()) || fan.iter().flatten().all(|&j| fans[j].len() <= 2) {
        return None;
    }
    let mut neighbours = Vec::with_capacity(fan.len() + 1);
    let mut border = Vec::new();
    for &j in fan.iter().flatten() {
        if neighbours.contains(&j) {
            continue;
        }
        neighbours.push(j);
        match fan.iter().filter(|f| f.contains(&j)).count() {
            1 => border.push(j),
            2 => (),
            _ => return None,
        }
    }
    if rigid && (!border.is_empty() || neighbours.len() < 4) {
        return None;
    }
    // On an open strip the only legal replacement is along its rim.
    let choices = match border.len() {
        0 => &neighbours,
        2 => &border,
        _ => return None,
    };
    let mut best = None;
    let mut limit = f32::INFINITY;
    for &a in choices {
        if fans[a].len() > 16 {
            continue;
        }
        // Link condition. Avoid joining separate sides of a hole.
        if neighbours
            .iter()
            .filter(|&j| fans[a].iter().any(|f| f.contains(j)))
            .count()
            != fan.iter().filter(|f| f.contains(&a)).count()
        {
            continue;
        }
        for &b in choices {
            // The replacement segment must cross the fan. A pre-existing
            // triangle edge cannot account for an interior sample.
            if a == b || fan.iter().any(|f| f.contains(&a) && f.contains(&b)) {
                continue;
            }
            let error = cost(&vertices[i], &vertices[a], &vertices[b], plant_height);
            if error < limit && valid(fan, vertices, i, a, rigid) {
                best = Some((error, a));
                limit = error;
            }
        }
    }
    best
}

pub fn build(
    vertices: &[Vertex],
    indices: &mut Vec<u32>,
    plant: (Plant, f32),
    locked: &[bool],
) -> Levels {
    simplify(
        vertices,
        indices,
        locked,
        unit(plant.0, plant.1),
        Some(plant.1),
    )
}

fn simplify(
    vertices: &[Vertex],
    indices: &mut Vec<u32>,
    locked: &[bool],
    mut budget: f32,
    plant_height: Option<f32>,
) -> Levels {
    let base = 0..indices.len() as u32;
    let mut levels = std::array::from_fn(|_| base.clone());

    if indices
        .chunks_exact(3)
        .any(|t| t[0] == t[1] || t[1] == t[2] || t[2] == t[0])
    {
        return levels;
    }
    let mut fans = vec![Fan::new(); vertices.len()];
    let mut errors = vec![0_f32; vertices.len()];
    let mut triangles = indices.clone();
    let mut current = base;

    for level in &mut levels {
        fans.iter_mut().for_each(Vec::clear);
        for t in triangles.chunks_exact(3) {
            for r in 0..3 {
                fans[t[r] as usize].push([t[(r + 1) % 3] as usize, t[(r + 2) % 3] as usize]);
            }
        }
        let mut candidates = Vec::new();
        let mut possible = false;
        for i in 0..vertices.len() {
            if !locked[i]
                && let Some((step, a)) = candidate(i, &fans, vertices, plant_height)
            {
                possible = true;
                let error = errors[i] + step;
                if error <= budget {
                    candidates.push((error, i, a));
                }
            }
        }
        if !possible && current.start == 0 {
            // Common case for a whole canopy made of separate leaf cards.
            break;
        }
        candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut used = vec![false; vertices.len()];
        let mut remap: Vec<_> = (0..vertices.len() as u32).collect();
        // Independent collapses: at most one corner of each face changes.
        // Carry the local error into the next level on its surviving ring.
        for (error, i, a) in candidates {
            if used[i] {
                continue;
            }
            remap[i] = a as u32;
            for &j in fans[i].iter().flatten() {
                used[j] = true;
                errors[j] = errors[j].max(error);
            }
        }
        let mut next = Vec::with_capacity(triangles.len());
        for t in triangles.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|j| remap[j as usize]);
            if a != b && a != c && b != c {
                next.extend([a, b, c]);
            }
        }
        // Don't allocate another GPU range for negligible reductions.
        if !next.is_empty() && next.len() * 100 < current.len() * 98 {
            let start = indices.len() as u32;
            indices.extend_from_slice(&next);
            current = start..indices.len() as u32;
        }
        *level = current.clone();
        triangles = next;
        budget *= 2.;
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_depth_and_largest_scale_protect_closeups() {
        let px = pixel_scale(1920., 1080., 42.);
        assert!(pixel_scale(1920., 1080., 20.) > px);
        assert_eq!(pixel_scale(3840., 2160., 42.), 2. * px);
        assert!(pixel_scale(1920., 1080., 120.) >= 960.);
        let min = Vec3::splat(-1.);
        let max = Vec3::ONE;
        let model = Mat4::from_scale(Vec3::new(-1., 3., 2.));
        assert_eq!(scale(model), 3.);
        let depth = Vec4::new(0., 0., -2., 12.);
        assert_eq!(camera_density(depth, min, max, 1000.), 100.);
        assert!(camera_density(depth.with_w(1.), min, max, 1000.).is_infinite());
        let plant = (Plant::Tree, 17.);
        assert_eq!(select(plant, 100. * scale(model), 7, STEPS), 0);
        assert_eq!(select(plant, 10., 7, 0), STEPS);
    }

    #[test]
    fn small_camera_reversals_do_not_toggle_detail() {
        let plant = (Plant::Frond, 0.5);
        let level = |density, last| select(plant, density, 0, last);
        assert_eq!(level(380., 0), 0);
        assert_eq!(level(310., 0), 1);
        assert_eq!(level(380., 1), 1);
        assert_eq!(level(430., 1), 0);
        assert_eq!(select(plant, 380., 1, 0), 1);
    }

    #[test]
    fn material_boundaries_are_locked_on_both_sides() {
        let mut a = crate::mesh::ground();
        let mut b = crate::mesh::ground();
        a.vertices[0].position = [-0., 1., 0.];
        b.vertices[0].position = [0., 1., 0.];
        b.vertices[1].position[0] += 5.;
        let locks = seams(&[a, b]);
        assert!(locks[0][0] && locks[1][0]);
        assert!(!locks[1][1]);
    }

    fn components(indices: &[u32], vertices: usize) -> usize {
        let mut edges = vec![Vec::new(); vertices];
        for t in indices.chunks_exact(3) {
            for r in 0..3 {
                edges[t[r] as usize].push(t[(r + 1) % 3] as usize);
            }
        }
        let mut count = 0;
        let mut stack = Vec::new();
        for i in 0..vertices {
            if edges[i].is_empty() {
                continue;
            }
            count += 1;
            stack.push(i);
            while let Some(j) = stack.pop() {
                stack.append(&mut edges[j]);
            }
        }
        count
    }

    #[test]
    fn forest_levels_keep_cards_seams_and_connected_plants() {
        for name in ["pine", "grass", "fern", "flower"] {
            let path = format!("{}/assets/nature/{name}.glb", env!("CARGO_MANIFEST_DIR"));
            let parts = crate::mesh::load(&std::fs::read(&path).unwrap(), |_| None).unwrap();
            let height = parts
                .iter()
                .flat_map(|m| &m.vertices)
                .map(|v| v.position[1])
                .fold(0., f32::max);
            let locks = seams(&parts);
            for (mut mesh, locked) in parts.into_iter().zip(locks) {
                let original = mesh.indices.clone();
                let plant = (Plant::named(&path).unwrap(), height);
                let levels = build(&mesh.vertices, &mut mesh.indices, plant, &locked);
                println!(
                    "{name} {height:.4} {} -> {:?}",
                    original.len() / 3,
                    levels.each_ref().map(|s| s.len() / 3)
                );
                assert_eq!(original, &mesh.indices[..original.len()]);
                if name == "pine" && mesh.material.alpha_cutoff >= 0. {
                    assert_eq!(mesh.indices, original);
                    continue;
                }

                let islands = components(&original, mesh.vertices.len());
                let mut prev = original.len();
                for range in levels {
                    let tris = &mesh.indices[range.start as usize..range.end as usize];
                    assert!(tris.len() <= prev && !tris.is_empty() && tris.len().is_multiple_of(3));
                    assert_eq!(components(tris, mesh.vertices.len()), islands);
                    let mut present = vec![false; mesh.vertices.len()];
                    for t in tris.chunks_exact(3) {
                        assert!(t[0] != t[1] && t[0] != t[2] && t[1] != t[2]);
                        for &i in t {
                            present[i as usize] = true;
                        }
                    }
                    for &i in &original {
                        assert!(!locked[i as usize] || present[i as usize]);
                    }
                    prev = tris.len();
                }
                assert!(prev < original.len(), "{name}");
            }
        }
    }
}
