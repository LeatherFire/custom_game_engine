//! Static glTF LODs share the plant index stream builder. Rigids have no
//! wind, and their open rims, creases and contact patches must stay put.
use super::{Levels, Mesh, simplify, step_for};
use glam::Vec3;

const FIRST_ERROR: f32 = 0.0014;

pub fn select(extent: f32, density: f32, previous: usize) -> usize {
    step_for(extent * FIRST_ERROR * density, 0.28, previous)
}

// A model is a single selection unit, including its ineligible material
// batches. Limit both the temporary working set and the worst-case upload.
pub fn extent(meshes: &[Mesh]) -> Option<f32> {
    if meshes
        .iter()
        .any(|m| m.terrain.is_some() || m.lake.is_some() || m.river.is_some() || m.sea.is_some())
        || !meshes.iter().any(eligible)
        || meshes.iter().map(|m| m.vertices.len()).sum::<usize>() > 250_000
    {
        return None;
    }
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    for v in meshes.iter().flat_map(|m| &m.vertices) {
        let p = Vec3::from(v.position);
        if !p.is_finite() {
            return None;
        }
        min = min.min(p);
        max = max.max(p);
    }
    let size = (max - min).max_element();
    (size > 0. && size.is_finite()).then_some(size)
}

fn eligible(m: &Mesh) -> bool {
    m.material.alpha_cutoff == -1.
        && m.material.transmission == 0.
        && m.material.diffuse_transmission == 0.
        && m.material.emissive == [0.; 3]
        && m.material.emissive_map.is_none()
        && m.vertices.len() >= 256
        && m.indices.len() >= 3 * 256
        && m.indices.len() <= 3 * 250_000
        && m.vertices.iter().all(|v| v.color == m.vertices[0].color)
}

// One material can contain several independent stones. Protect the bottom
// fifth and the crown of each connected island, not the batch as a whole.
fn anchors(m: &Mesh, locked: &mut [bool]) {
    let n = m.vertices.len();
    let mut parent: Vec<_> = (0..n).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while i != parent[i] {
            parent[i] = parent[parent[i]];
            i = parent[i]
        }
        i
    }
    for t in m.indices.chunks_exact(3) {
        let a = root(&mut parent, t[0] as usize);
        for &v in &t[1..] {
            let b = root(&mut parent, v as usize);
            parent[b] = a;
        }
        let [a, b, c] = [t[0], t[1], t[2]].map(|j| Vec3::from(m.vertices[j as usize].position));
        let normal = (b - a).cross(c - a).normalize_or_zero();
        if t.iter()
            .any(|&j| normal.dot(Vec3::from(m.vertices[j as usize].normal)) < 0.90)
        {
            for &j in t {
                locked[j as usize] = true;
            }
        }
    }
    let mut bounds = vec![(f32::INFINITY, f32::NEG_INFINITY); n];
    for (i, v) in m.vertices.iter().enumerate() {
        let (low, high) = &mut bounds[root(&mut parent, i)];
        *low = low.min(v.position[1]);
        *high = high.max(v.position[1]);
    }
    for (i, v) in m.vertices.iter().enumerate() {
        let (low, high) = bounds[root(&mut parent, i)];
        let y = v.position[1];
        locked[i] |= y <= low + 0.201 * (high - low) || y >= high - 0.001 * (high - low);
    }
}

pub fn build(m: &mut Mesh, extent: f32, seams: &[bool]) -> Option<Levels> {
    if !eligible(m) {
        return None;
    }
    let mut locked = seams.to_vec();
    anchors(m, &mut locked);
    let base = m.indices.len();
    let levels = simplify(
        &m.vertices,
        &mut m.indices,
        &locked,
        FIRST_ERROR * extent,
        None,
    );
    (m.indices.len() > base).then_some(levels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lod::seams, mesh};

    fn rim(indices: &[u32]) -> Vec<(u32, u32)> {
        let mut edges = std::collections::HashMap::new();
        for t in indices.chunks_exact(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        let mut rim: Vec<_> = edges
            .into_iter()
            .filter_map(|(edge, count)| (count == 1).then_some(edge))
            .collect();
        rim.sort_unstable();
        rim
    }

    #[test]
    fn closeups_and_small_camera_reversals_preserve_detail() {
        assert_eq!(select(1., f32::INFINITY, 4), 0);
        assert_eq!(select(1., 210., 0), 0);
        assert_eq!(select(1., 192., 0), 1);
        assert_eq!(select(1., 210., 1), 1);
        assert_eq!(select(1., 245., 1), 0);
        assert_eq!(select(2., 192., 1), 0);
        assert_eq!(select(1., 24., 0), 4);
    }

    #[test]
    fn uncertain_materials_keep_the_original_stream() {
        let mut parts =
            mesh::load(include_bytes!("../../assets/nature/stone.glb"), |_| None).unwrap();
        let m = &mut parts[0];
        assert!(eligible(m));
        for mode in [-2., 0., 0.5] {
            m.material.alpha_cutoff = mode;
            assert!(!eligible(m));
        }
        m.material.alpha_cutoff = -1.;
        m.material.transmission = 0.01;
        assert!(!eligible(m));
        m.material.transmission = 0.;
        m.material.diffuse_transmission = 0.3;
        assert!(!eligible(m));
        m.material.diffuse_transmission = 0.;
        m.material.emissive = [1., 0., 0.];
        assert!(!eligible(m));
        m.material.emissive = [0.; 3];
        m.vertices[0].color[0] ^= 1;
        assert!(extent(&parts).is_none());
    }

    #[test]
    fn rigid_models_preserve_boundaries() {
        for path in ["nature/stone", "car/concept"] {
            let mut parts = mesh::load(
                &std::fs::read(format!("{}/assets/{path}.glb", env!("CARGO_MANIFEST_DIR")))
                    .unwrap(),
                |_| None,
            )
            .unwrap();
            let extent = extent(&parts).unwrap();
            let locks = seams(&parts);
            let mut counts = [0; 5];
            let mut extra = 0;
            for (m, seams) in parts.iter_mut().zip(locks) {
                let mut locked = seams.clone();
                let original = m.indices.clone();
                let boundary = rim(&original);
                anchors(m, &mut locked);
                let points = m.vertices.iter().map(|v| Vec3::from(v.position));
                let min = points.clone().fold(Vec3::splat(f32::INFINITY), Vec3::min);
                let max = points.fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
                let blocked = crate::renderer::occlusion::Occluder::from_mesh(m, max - min)
                    .is_some()
                    || crate::renderer::lake_view::Basin::new(m).is_some();
                let begin = std::time::Instant::now();
                let levels = if blocked {
                    None
                } else {
                    build(m, extent, &seams)
                }
                .unwrap_or_else(|| std::array::from_fn(|_| 0..original.len() as u32));
                let bytes = if m.indices.iter().all(|&i| i <= u16::MAX as u32) {
                    2
                } else {
                    4
                };
                extra += (m.indices.len() - original.len()) * bytes;
                if m.indices.len() != original.len() {
                    println!(
                        "{path} · {} → {:?} · {:?}",
                        original.len() / 3,
                        levels.each_ref().map(|r| r.len() / 3),
                        begin.elapsed()
                    );
                }
                assert_eq!(&m.indices[..original.len()], &original);
                let mut previous = original.len();
                let mut streams = Vec::new();
                for (k, r) in std::iter::once(0..original.len() as u32)
                    .chain(levels)
                    .enumerate()
                {
                    let indices = &m.indices[r.start as usize..r.end as usize];
                    assert!(!indices.is_empty() && indices.len() <= previous);
                    if r.start > 0 {
                        assert!(rim(indices) == boundary, "{path} · open edges at LOD {k}");
                    }
                    previous = indices.len();
                    counts[k] += indices.len() / 3;
                    let mut kept = vec![false; m.vertices.len()];
                    for &j in indices {
                        kept[j as usize] = true;
                    }
                    assert!(
                        original
                            .iter()
                            .all(|&j| !locked[j as usize] || kept[j as usize])
                    );
                    if path == "nature/stone" {
                        streams.push(indices.len() as u32);
                        streams.extend_from_slice(indices);
                    }
                }
                if path == "nature/stone"
                    && let Some(file) = std::env::var_os("LUMA_STONE_STREAMS")
                {
                    let data: Vec<_> = std::iter::once(5u32)
                        .chain(streams)
                        .flat_map(u32::to_le_bytes)
                        .collect();
                    std::fs::write(file, data).unwrap();
                }
            }
            assert!(counts[4] < counts[0]);
            println!("{path} · extent {extent:.4} · {counts:?} · {extra} extra bytes");
        }
    }
}
