//! Join draws of the same mesh part without changing its triangle stream.
//! Only cross disjoint footprints, including any wind envelopes. Overlapping
//! surfaces may tie in depth, so their original order must be preserved.
use super::{Batch, InstanceData};
use crate::wind::TreeBounds;
use glam::{Mat4, Vec4};

#[derive(Clone, Copy)]
struct Footprint(Vec4);

impl Footprint {
    fn new(bounds: &TreeBounds, model: Mat4) -> Self {
        let (left, right) = bounds.span(model.row(0));
        let (back, front) = bounds.span(model.row(2));
        Self::padded(Vec4::new(left, back, -right, -front))
    }

    fn rigid(mesh: &super::Geometry, model: Mat4) -> Self {
        let center = model.transform_point3((mesh.min + mesh.max) * 0.5);
        let half = (mesh.max - mesh.min) * 0.5;
        let x = model.row(0).truncate().abs().dot(half);
        let z = model.row(2).truncate().abs().dot(half);
        Self::padded(
            Vec4::new(x, z, x, z) * -1. + Vec4::new(center.x, center.z, -center.x, -center.z),
        )
    }

    fn padded(edges: Vec4) -> Self {
        // Cover rounding in world positions and rasterized depth ties.
        Self(edges - (0.05 + edges.abs().max_element() * 0.00001))
    }

    fn separate(self, other: Self) -> bool {
        use glam::Vec4Swizzles;
        (self.0 + other.0.zwxy()).cmpgt(Vec4::ZERO).any()
    }
}

// A bounded search keeps the amount of work linear in dense forests.
// Merge whole runs, never split an existing draw to create a new one.
const WINDOW: usize = 24;

pub(super) fn compact(list: &mut Vec<Batch>, instances: &mut [InstanceData]) {
    let mut footprints = Vec::new();
    for runs in list
        .chunk_by_mut(|a, b| std::ptr::eq(a.mesh, b.mesh) && a.instances.end == b.instances.start)
    {
        let mesh = runs[0].mesh;
        if runs.len() < 2 || mesh.blend || mesh.transmissive {
            continue;
        }
        let base = runs[0].instances.start as usize;
        let end = runs.last().unwrap().instances.end as usize;
        let items = &mut instances[base..end];
        footprints.clear();
        if let Some(bounds) = &mesh.tree_bounds
            && mesh.tree_ranges.is_some()
        {
            footprints.extend(items.iter().map(|item| Footprint::new(bounds, item.model)));
        } else if mesh.plant.is_none() && mesh.lod.is_some() {
            footprints.extend(items.iter().map(|item| Footprint::rigid(mesh, item.model)));
        } else {
            continue;
        }
        let mut written = 0_usize;
        for read in 0..runs.len() {
            let current = &runs[read];
            let start = current.instances.start as usize - base;
            let end = current.instances.end as usize - base;
            let target = (written.saturating_sub(WINDOW)..written)
                .rev()
                .find(|&k| runs[k].indices == current.indices);
            if let Some(k) = target {
                let begin = runs[k].instances.start as usize - base;
                let at = runs[k].instances.end as usize - base;
                let between = &footprints[at..start];
                if at == start
                    || (end - at <= WINDOW && can_cross(between, &footprints[start..end]))
                {
                    let n = end - start;
                    items[at..end].rotate_right(n);
                    footprints[at..end].rotate_right(n);
                    runs[k].instances.end += n as u32;
                    for skipped in &mut runs[k + 1..written] {
                        skipped.instances.start += n as u32;
                        skipped.instances.end += n as u32;
                    }
                    continue;
                }
                // A long run may be blocked, but the earlier run can
                // sometimes slide forward instead. Keep the pair in order.
                if start - begin <= WINDOW && can_cross(between, &footprints[begin..at]) {
                    let n = at - begin;
                    items[begin..start].rotate_left(n);
                    footprints[begin..start].rotate_left(n);
                    for skipped in &mut runs[k + 1..written] {
                        skipped.instances.start -= n as u32;
                        skipped.instances.end -= n as u32;
                    }
                    runs[k].instances = (base + start - n) as u32..(base + end) as u32;
                    runs[k..written].rotate_left(1);
                    continue;
                }
            }
            runs.swap(read, written);
            written += 1;
        }
        for old in &mut runs[written..] {
            old.instances = 0..0;
        }
    }
    list.retain(|batch| !batch.instances.is_empty());
}

fn can_cross(before: &[Footprint], moving: &[Footprint]) -> bool {
    moving.iter().all(|a| before.iter().all(|&b| a.separate(b)))
}

// Use a real mesh from the Metal test. Deliberately give many pairs
// the very same position but different ranges and instance identities.
#[cfg(test)]
pub(super) fn verify_runs(mesh: &super::Geometry) {
    use bytemuck::Zeroable;
    use glam::Vec3;
    let footprint = |model| match &mesh.tree_bounds {
        Some(bounds) => Footprint::new(bounds, model),
        None => Footprint::rigid(mesh, model),
    };
    let mut seed = 12345_u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let mut removed = 0;
    for _ in 0..32 {
        let mut draws: Vec<Batch> = Vec::new();
        let mut data = vec![InstanceData::zeroed(); 3];
        let mut original = Vec::new();
        for i in 3..131 {
            let indices = 0..(1 + random() % 5) * 192;
            let p = Vec3::new((random() % 8) as f32, 0., (random() % 4) as f32) * 8.;
            let mut item = InstanceData::zeroed();
            item.model = Mat4::from_translation(p);
            item.params.w = i as f32;
            original.push((indices.clone(), footprint(item.model)));
            data.push(item);
            if let Some(last) = draws.last_mut()
                && last.indices == indices
            {
                last.instances.end += 1;
            } else {
                draws.push(Batch {
                    mesh,
                    indices,
                    instances: i..i + 1,
                });
            }
        }
        let old = data.clone();
        let count = draws.len();
        compact(&mut draws, &mut data);
        removed += count - draws.len();
        let mut next = 3;
        let mut order = vec![usize::MAX; original.len()];
        for draw in draws {
            assert_eq!(draw.instances.start, next);
            next = draw.instances.end;
            for slot in draw.instances {
                let item = &data[slot as usize];
                let id = item.params.w as usize;
                assert_eq!(bytemuck::bytes_of(item), bytemuck::bytes_of(&old[id]));
                assert_eq!(original[id - 3].0, draw.indices);
                assert_eq!(order[id - 3], usize::MAX);
                order[id - 3] = slot as usize;
            }
        }
        assert_eq!(next as usize, old.len());
        for (i, (_, a)) in original.iter().enumerate() {
            for j in i + 1..original.len() {
                if !a.separate(original[j].1) {
                    assert!(
                        order[i] < order[j],
                        "reordered overlapping instances {i} and {j}"
                    );
                }
            }
        }
    }
    assert!(removed > 0);
}
