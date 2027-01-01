//! Exact, ordered draw inputs shared by local reflections and diffuse probes.
use super::{Batch, InstanceData, Mat4, Vec3, Vec4};
use std::{collections::HashMap, ops::Range};
use wgpu::{BindGroup, Buffer};

#[derive(Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Surface {
    model: Mat4,
    tint: Vec4,
    params: Vec4,
}

impl From<&InstanceData> for Surface {
    fn from(i: &InstanceData) -> Self {
        // Plant wind and motion history do not affect a stored surface.
        // Permanent folds in the same slots are tracked separately below.
        debug_assert_eq!(i.tint.w, 0.);
        Self {
            model: i.model,
            tint: i.tint,
            params: i.params,
        }
    }
}

// Keep the common 96-byte key unchanged. Only damaged instances need a
// second key and the local displacement bounds of the *previous* capture.
#[derive(PartialEq, Debug)]
struct Dent {
    index: usize,
    marks: [[u32; 4]; 2],
    block: Option<[[u32; 4]; 12]>,
    flex: u32,
    pad: Vec3,
}

impl Dent {
    fn marks(item: &InstanceData) -> Option<[&[u32; 4]; 2]> {
        (item.wind.w < 0.).then(|| {
            [
                bytemuck::cast_ref(&item.wind),
                if item.previous_wind.w < 0. {
                    bytemuck::cast_ref(&item.previous_wind)
                } else {
                    &[0; 4]
                },
            ]
        })
    }

    fn read(index: usize, item: &InstanceData, instances: &[InstanceData]) -> Option<Self> {
        Self::marks(item).map(|marks| Self {
            index,
            marks: marks.map(|m| *m),
            block: item.mark_block(instances).map(|b| bytemuck::cast(*b)),
            flex: item.previous.y_axis.w.to_bits(),
            pad: item.dent_padding(),
        })
    }
}

// Strong handles avoid address reuse after asset replacement. There is no
// additional texture or mesh upload. Mutable skin/stream buffers bypass this.
struct Draw {
    vertices: Buffer,
    indices: Buffer,
    material: BindGroup,
    range: Range<u32>,
    count: usize,
    min: Vec3,
    max: Vec3,
}

#[derive(Default)]
pub(super) struct SurfaceList {
    draws: Vec<Draw>,
    items: Vec<Surface>,
    dents: Vec<Dent>,
}

impl SurfaceList {
    pub(super) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(super) fn matches(&self, batches: &[Batch], instances: &[InstanceData]) -> bool {
        if self.draws.len() != batches.len() {
            return false;
        }
        let mut items = self.items.iter().enumerate();
        let mut dents = self.dents.iter();
        self.draws.iter().zip(batches).all(|(old, b)| {
            old.vertices == b.mesh.vertex.storage
                && old.indices == b.mesh.index
                && old.material == b.mesh.material
                && old.range == b.indices
                && old.count == b.instances.len()
                && b.instances.clone().all(|n| {
                    let item = &instances[n as usize];
                    let (index, old) = items.next().unwrap();
                    *old == Surface::from(item)
                        && Dent::marks(item).is_none_or(|marks| {
                            dents.next().is_some_and(|d| {
                                d.index == index
                                    && d.marks.each_ref() == marks
                                    && d.flex == item.previous.y_axis.w.to_bits()
                                    && d.block.as_ref()
                                        == item.mark_block(instances).map(bytemuck::cast_ref)
                            })
                        })
                })
        }) && dents.next().is_none()
    }

    // GI reduces candidates with atomicMax, so only there can draw order and
    // batch boundaries be ignored. A changed crop may split a batch or remove
    // any of its instances. Match exact keys (including duplicate counts) and
    // visit *both* footprints of edits. Never allocate on a normal cache hit.
    pub(super) fn visit_changes(
        &self,
        batches: &[Batch],
        instances: &[InstanceData],
        mut visit: impl FnMut(Mat4, Vec3, Vec3),
    ) {
        // No padding in Surface. Integer bits give exact equality for all
        // fields, even when two different keys have the same hash.
        let bits = bytemuck::cast::<Surface, [u32; 24]>;
        let mut prior = HashMap::with_capacity(self.items.len());
        let mut items = self.items.iter().enumerate();
        let mut dents = self.dents.iter().peekable();
        for draw in &self.draws {
            for (index, item) in items.by_ref().take(draw.count) {
                let dent = dents.next_if(|d| d.index == index);
                let key = (
                    &draw.vertices,
                    &draw.indices,
                    &draw.material,
                    &draw.range,
                    bits(*item),
                    dent.map(|d| (d.marks.each_ref(), d.flex, d.block.as_ref())),
                );
                prior.entry(key).or_insert((0usize, draw, item, dent)).0 += 1;
            }
        }
        for batch in batches {
            let mesh = batch.mesh;
            for i in batch.instances.clone() {
                let instance = &instances[i as usize];
                let item = Surface::from(instance);
                // Draw order is immaterial here. Only match the actual folds.
                let key = (
                    &mesh.vertex.storage,
                    &mesh.index,
                    &mesh.material,
                    &batch.indices,
                    bits(item),
                    Dent::marks(instance).map(|m| {
                        (
                            m,
                            instance.previous.y_axis.w.to_bits(),
                            instance.mark_block(instances).map(bytemuck::cast_ref),
                        )
                    }),
                );
                if let Some((count, ..)) = prior.get_mut(&key)
                    && *count > 0
                {
                    *count -= 1;
                } else {
                    let pad = instance.dent_padding();
                    visit(item.model, mesh.min - pad, mesh.max + pad);
                }
            }
        }
        for (count, draw, item, dent) in prior.into_values() {
            if count > 0 {
                let pad = dent.map_or(Vec3::ZERO, |d| d.pad);
                visit(item.model, draw.min - pad, draw.max + pad);
            }
        }
    }

    pub(super) fn clear(&mut self) {
        self.draws.clear();
        self.items.clear();
        self.dents.clear();
    }

    pub(super) fn store(&mut self, batches: &[Batch], instances: &[InstanceData]) {
        self.clear();
        for b in batches {
            self.draws.push(Draw {
                vertices: b.mesh.vertex.storage.clone(),
                indices: b.mesh.index.clone(),
                material: b.mesh.material.clone(),
                range: b.indices.clone(),
                count: b.instances.len(),
                min: b.mesh.min,
                max: b.mesh.max,
            });
            self.items.reserve(b.instances.len());
            for i in b.instances.clone() {
                let item = &instances[i as usize];
                if let Some(dent) = Dent::read(self.items.len(), item, instances) {
                    self.dents.push(dent);
                }
                self.items.push(Surface::from(item));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn surface_key_tracks_material_and_model_but_not_motion_history() {
        let mut item = InstanceData::zeroed();
        let base = Surface::from(&item);
        item.previous = Mat4::IDENTITY;
        item.previous_wind = Vec4::ONE;
        item.wind = Vec4::ONE;
        assert!(base == Surface::from(&item));
        item.model = Mat4::IDENTITY;
        assert!(base != Surface::from(&item));
        item.model = Mat4::ZERO;
        item.tint.x = 0.25;
        assert!(base != Surface::from(&item));
        item.tint.x = 0.;
        item.params.y = 0.01;
        assert!(base != Surface::from(&item));
    }

    #[test]
    fn permanent_dents_keep_both_marks_and_their_surface_index() {
        let mut item = InstanceData::zeroed();
        item.model = Mat4::IDENTITY;
        item.wind = Vec4::ONE;
        item.previous_wind = Vec4::ONE;
        assert!(Dent::read(0, &item, &[]).is_none());
        item.wind.w = -(100. * 8. + 0.75);
        item.previous_wind = Vec4::ZERO;
        let first = Dent::read(0, &item, &[]).unwrap();
        assert!(first.pad.max_element() > 0.);
        assert_ne!(first, Dent::read(1, &item, &[]).unwrap());
        item.previous.z_axis.w = 0.7;
        assert_eq!(first, Dent::read(0, &item, &[]).unwrap());
        item.previous.y_axis.w = 0.7;
        assert_ne!(first, Dent::read(0, &item, &[]).unwrap());
        item.previous_wind = Vec4::new(0., 1., 0., -(50. * 8. + 2.5));
        let both = Dent::read(0, &item, &[]).unwrap();
        assert!(both.pad.cmpgt(first.pad).all());
        assert_ne!(first.marks, both.marks);
        item.previous_wind.x = 1.;
        assert_ne!(both.marks, Dent::read(0, &item, &[]).unwrap().marks);
    }

    #[test]
    fn permanent_dents_track_content_instead_of_temporary_buffer_indices() {
        let mut item = InstanceData::zeroed();
        item.model = Mat4::IDENTITY;
        let mut records = Vec::new();
        let mut marks = [Vec4::ZERO; crate::vehicle::MAX_BODY_MARKS];
        marks[..2].fill(Vec4::new(0.1, 0.2, 0.3, -800.5));
        item.set_marks(marks, true, &mut records);
        assert_eq!(item.previous.w_axis.w, 0.);
        assert!(records.is_empty());
        for (i, mark) in marks.iter_mut().enumerate() {
            *mark = Vec4::new(0.1 * i as f32, 0.2, 0.3, -800.5);
        }
        item.set_marks(marks, true, &mut records);
        assert_eq!(item.previous.w_axis.w, -12.);
        let a = Dent::read(1, &item, &records).unwrap();
        item.set_marks(marks, false, &mut records);
        assert_eq!(item.previous.w_axis.w, 28.);
        assert_eq!(item.mark_block(&records), Some(&marks));
        assert_eq!(Dent::read(1, &item, &records).unwrap(), a);
        marks[11].y += 0.1;
        item.set_marks(marks, false, &mut records);
        assert_ne!(Dent::read(1, &item, &records).unwrap(), a);
    }
}
