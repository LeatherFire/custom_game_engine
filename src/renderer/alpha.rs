//! Rigid glTF panes sharing one material can be on opposite sides of a
//! model. Keep a single GPU mesh and sort its original node ranges against
//! one another and against the other visible transparent surfaces.
use super::{Batch, InstanceData};
use glam::Vec3;

pub(super) fn order(list: &mut Vec<Batch<'_>>, instances: &[InstanceData], eye: Vec3) {
    let start = list.partition_point(|b| !b.mesh.blend);
    if !list[start..]
        .iter()
        .any(|b| b.mesh.pick.as_ref().is_some_and(|s| s.parts.len() > 1))
    {
        return;
    }
    let mut panes = Vec::new();
    for b in list.drain(start..) {
        let mesh = b.mesh;
        let parts = mesh.pick.as_ref().map_or(&[][..], |s| s.parts.as_slice());
        for i in b.instances {
            let model = instances[i as usize].model;
            let mut push = |center, indices| {
                let d = model.transform_point3(center).distance_squared(eye);
                panes.push((
                    d,
                    Batch {
                        mesh,
                        indices,
                        instances: i..i + 1,
                    },
                ));
            };
            // A painted batch may contain only some nodes. Source spans
            // never describe skinned surfaces or an appended LOD.
            if parts.len() > 1 && b.indices.end <= mesh.count {
                let first = parts.partition_point(|p| p.indices.end <= b.indices.start);
                for part in &parts[first..] {
                    if part.indices.start >= b.indices.end {
                        break;
                    }
                    push(
                        part.center(),
                        part.indices.start.max(b.indices.start)
                            ..part.indices.end.min(b.indices.end),
                    );
                }
            } else {
                push((mesh.min + mesh.max) * 0.5, b.indices.clone());
            }
        }
    }
    // Stable depth ties preserve the original triangle and object order.
    panes.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, b) in panes {
        if let Some(last) = list.last_mut()
            && std::ptr::eq(last.mesh, b.mesh)
        {
            if last.instances == b.instances && last.indices.end == b.indices.start {
                last.indices.end = b.indices.end;
                continue;
            }
            if last.indices == b.indices && last.instances.end == b.instances.start {
                last.instances.end = b.instances.end;
                continue;
            }
        }
        list.push(b);
    }
}
