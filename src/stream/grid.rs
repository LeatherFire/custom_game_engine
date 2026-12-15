//! The compact base owns every height, including the shared borders.
//! Full pages refine shading only. Terrain tests and depth stay exact.
use super::{COUNT, EDGE, Hashes, SAMPLES, SIDE};
use crate::mesh::{self, Mesh, Vertex};
use glam::{Vec2, Vec3};

const WIDTH: usize = 8 * EDGE + 1;
const N: usize = WIDTH * WIDTH;
const SEAMS: usize = N - (WIDTH - 9) * (WIDTH - 9);

fn float(bytes: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

pub(super) fn hash(data: &[u8]) -> u32 {
    data.iter().fold(2166136261, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(16777619)
    })
}

pub(super) fn point(id: usize, k: usize) -> usize {
    ((id / 8) * EDGE + k / SIDE) * WIDTH + (id % 8) * EDGE + k % SIDE
}

pub(super) fn bounds(mesh: &Mesh) -> [(Vec2, Vec2); COUNT] {
    std::array::from_fn(|id| {
        let corner = |k| {
            let [x, _, z] = mesh.vertices[point(id, k)].position;
            Vec2::new(x, z)
        };
        (corner(0), corner(SAMPLES - 1))
    })
}

pub(crate) fn decode(data: &[u8]) -> Result<Vec<Mesh>, String> {
    let prefix = 8 + COUNT * 4 + WIDTH * 8 + N * 12 + SEAMS * 8;
    if data.len() <= prefix || &data[..4] != b"LV01" || hash(&data[8..]) != word(data, 4) {
        return Err("Invalid valley base or checksum".into());
    }
    let hashes: Hashes = std::array::from_fn(|i| word(data, 8 + i * 4));
    let mut meshes = mesh::load(&data[prefix..], |_| None)?;
    if meshes.len() != 1 || meshes[0].lake.is_none() || meshes[0].terrain.is_none() {
        return Err("Missing valley material or lake".into());
    }
    let mesh = &mut meshes[0];
    let axes = &data[8 + COUNT * 4..];
    let axis = |dim: usize, i: usize| float(axes, (dim * WIDTH + i) * 4);
    for dim in 0..2 {
        for i in 0..WIDTH {
            let x = axis(dim, i);
            if !x.is_finite() || i > 0 && x <= axis(dim, i - 1) {
                return Err("Invalid valley axis".into());
            }
        }
    }
    let grid = &axes[WIDTH * 8..];
    let mut seam = N * 12;
    mesh.vertices.clear();
    mesh.vertices.reserve_exact(N);
    for j in 0..WIDTH {
        for i in 0..WIDTH {
            let p = (j * WIDTH + i) * 12;
            let x = axis(0, i);
            let z = axis(1, j);
            let y = float(grid, p);
            let uv = if i % EDGE == 0 || j % EDGE == 0 {
                seam += 8;
                [float(grid, seam - 8), float(grid, seam - 4)]
            } else {
                let residual = |offset: usize| {
                    f64::from(i16::from_le_bytes(
                        grid[p + offset..p + offset + 2].try_into().unwrap(),
                    )) / 8192.
                };
                [
                    (0.53 * f64::from(x) + residual(8)) as f32,
                    (0.57 * f64::from(z) + residual(10)) as f32,
                ]
            };
            if !y.is_finite() || !Vec2::from(uv).is_finite() || grid[p + 7] != 255 {
                return Err("Invalid valley sample".into());
            }
            // Match the generator's central differences across region edges.
            let slope = |dim: usize, k: usize, stride: usize| {
                let a = k.saturating_sub(1);
                let b = (k + 1).min(WIDTH - 1);
                ((float(grid, p + (b - k) * stride) as f64
                    - float(grid, p - (k - a) * stride) as f64)
                    / (axis(dim, b) as f64 - axis(dim, a) as f64)) as f32
            };
            let dx = slope(0, i, 12);
            let dz = slope(1, j, 12 * WIDTH);
            mesh.vertices.push(Vertex {
                position: [x, y, z],
                uv,
                color: grid[p + 4..p + 8].try_into().unwrap(),
                normal: Vec3::new(-dx, 1., -dz).normalize().to_array(),
                tangent: Vec3::new(1., dx, 0.).normalize().extend(-1.).to_array(),
            });
        }
    }
    mesh.indices.clear();
    mesh.indices.reserve_exact((WIDTH - 1) * (WIDTH - 1) * 6);
    for z in 0..16 {
        for x in 0..16 {
            for j in 0..32 {
                for i in 0..32 {
                    let a = ((32 * z + j) * WIDTH + 32 * x + i) as u32;
                    let c = a + WIDTH as u32;
                    mesh.indices.extend([a, c, a + 1, a + 1, c, c + 1]);
                }
            }
        }
    }
    let mut tiles = crate::renderer::terrain_tiles::Tiles::new(mesh, 32 * 32 * 6)?;
    tiles.pages = Some(hashes);
    mesh.terrain = Some(tiles);
    Ok(meshes)
}

// One reusable pair of tile rows fits 16-bit indices.
pub(super) fn strip() -> Vec<u16> {
    let mut indices = Vec::with_capacity(32 * 32 * 32 * 6);
    for t in 0..32 {
        let tile = (t % 16 / 2) * SAMPLES + (t / 16) * 32 * SIDE + (t % 2) * 32;
        for j in 0..32 {
            for i in 0..32 {
                let a = (j * SIDE + tile + i) as u16;
                let c = a + SIDE as u16;
                indices.extend([a, c, a + 1, a + 1, c, c + 1]);
            }
        }
    }
    indices
}

pub(super) fn precise(data: &[u8], id: usize, checksum: u32) -> Option<Vec<u32>> {
    if data.len() != 8 + SAMPLES * 32
        || &data[..4] != b"LR01"
        || word(data, 4) != id as u32
        || hash(data) != checksum
    {
        return None;
    }
    let mut out = vec![0; SAMPLES * 10];
    let (coverage, basis) = out.split_at_mut(SAMPLES * 3);
    for (k, v) in data[8..].chunks_exact(32).enumerate() {
        // Include the same identity basis multiply as the GLB loader. This
        // also canonicalizes signed zeros on flat shelves.
        let normal = (glam::Mat3::IDENTITY * Vec3::new(float(v, 12), float(v, 16), float(v, 20)))
            .try_normalize()?;
        let tangent =
            (glam::Mat3::IDENTITY * Vec3::new(float(v, 24), float(v, 28), 0.)).try_normalize()?;
        if !float(v, 0).is_finite() || !float(v, 4).is_finite() || v[11] != 255 {
            return None;
        }
        coverage[k * 3..][..3].copy_from_slice(&[word(v, 0), word(v, 4), word(v, 8)]);
        basis[k * 7..][..7].copy_from_slice(&[
            normal.x.to_bits(),
            normal.y.to_bits(),
            normal.z.to_bits(),
            tangent.x.to_bits(),
            tangent.y.to_bits(),
            0,
            (-1f32).to_bits(),
        ]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::{BASE, SOURCE};
    use std::fs::read;

    #[test]
    fn compact_grid_and_all_resident_pages_reconstruct_the_source() {
        let base = decode(&read(BASE).unwrap()).unwrap().remove(0);
        let original = mesh::load(&read(SOURCE).unwrap(), |_| None)
            .unwrap()
            .remove(0);
        assert_eq!(base.indices, original.indices);
        assert_eq!(base.vertices.len(), original.vertices.len());
        let hashes = base.terrain.unwrap().pages.unwrap();
        for (id, hash) in hashes.into_iter().enumerate() {
            let name = format!("assets/nature/valley/{id:02}.lum");
            let data = read(name).unwrap();
            let buffer = precise(&data, id, hash).unwrap();
            let (cov, basis) = buffer.split_at(3 * SAMPLES);
            for k in 0..SAMPLES {
                let p = point(id, k);
                let a = base.vertices[p];
                let b = original.vertices[p];
                assert_eq!(a.position, b.position);
                assert_eq!(a.color, b.color);
                assert!((Vec2::from(a.uv) - Vec2::from(b.uv)).abs().max_element() <= 1. / 16384.);
                assert_eq!(cov[3 * k..3 * k + 2], b.uv.map(f32::to_bits));
                assert_eq!(cov[3 * k + 2], u32::from_le_bytes(b.color));
                assert_eq!(basis[7 * k..7 * k + 3], b.normal.map(f32::to_bits));
                assert_eq!(basis[7 * k + 3..7 * k + 7], b.tangent.map(f32::to_bits));
            }
        }
    }

    #[test]
    fn all_index_template_offsets_preserve_order() {
        let template = strip();
        let mesh = decode(&read(BASE).unwrap()).unwrap().remove(0);
        for (tile, indices) in mesh.indices.chunks_exact(6144).enumerate() {
            let row = tile / 32;
            let region = row * 8 + (tile % 16) / 2;
            for (j, &index) in indices.iter().enumerate() {
                let slot = template[(tile % 32) * 6144 + j] as usize;
                let detail = template[((tile % 32) / 16 * 16 + tile % 2) * 6144 + j] as usize;
                assert_eq!(
                    point(row * 8 + slot / SAMPLES, slot % SAMPLES),
                    index as usize
                );
                assert_eq!(point(region, detail), index as usize);
            }
        }
    }

    #[test]
    fn stale_or_damaged_data_never_replaces_the_surface() {
        let mut data = read("assets/nature/valley/00.lum").unwrap();
        let checksum = hash(&data);
        assert!(precise(&data, 1, checksum).is_none());
        assert!(precise(&data[..data.len() - 1], 0, checksum).is_none());
        data[50] ^= 1;
        assert!(precise(&data, 0, checksum).is_none());
        let mut base = read(BASE).unwrap();
        base[101] ^= 1;
        assert!(decode(&base).is_err());
        assert!(decode(&[]).is_err());
    }
}
