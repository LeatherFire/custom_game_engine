//! Uploaded once for all materials sharing the same encoded image. Compare
//! actual file bytes, so edits at the same path cannot reuse obsolete data.
use super::*;
use std::sync::{Arc, Weak};

#[derive(Default)]
pub(super) struct Charts {
    views: HashMap<Arc<[u8]>, Weak<TextureView>>,
    // One encoded allocation per texture within a GLB. Compare its identity
    // first to avoid hashing a multi-megabyte PNG for every primitive.
    last: Option<(Arc<[u8]>, Weak<TextureView>)>,
    blank: Option<Buffer>,
}

pub(crate) struct Chart {
    pub anchor: glam::Mat4,
    pub view: Arc<TextureView>,
    uv: Buffer,
}
impl Chart {
    pub fn uv_bytes(&self) -> u64 {
        self.uv.size()
    }

    pub fn applies(&self, model: glam::Mat4, origin: glam::DVec3) -> bool {
        anchored(self.anchor, model, origin)
    }
}
fn anchored(mut expected: glam::Mat4, model: glam::Mat4, origin: glam::DVec3) -> bool {
    let local = expected.w_axis.truncate().as_dvec3() - origin;
    expected.w_axis = local.as_vec3().extend(1.);
    expected.abs_diff_eq(model, 0.00001)
}
impl Charts {
    pub fn end_batch(&mut self) {
        self.last = None;
    }

    fn find(&mut self, image: &Arc<[u8]>) -> Option<Arc<TextureView>> {
        if let Some((previous, view)) = &self.last
            && Arc::ptr_eq(previous, image)
        {
            return view.upgrade();
        }
        self.views.retain(|_, old| old.strong_count() > 0);
        // A new allocation (different GLB, or a reload) must match every
        // byte, including when a path or an image index is reused.
        self.views.get(image).and_then(Weak::upgrade)
    }

    pub fn coordinates<'a>(
        &'a mut self,
        device: &Device,
        chart: Option<&'a Chart>,
    ) -> BindingResource<'a> {
        let buffer = match chart {
            Some(mapped) => &mapped.uv,
            None => self.blank.get_or_insert_with(|| {
                device.create_buffer(&BufferDescriptor {
                    label: Some("Empty UV1"),
                    usage: BufferUsages::STORAGE,
                    size: 4,
                    mapped_at_creation: false,
                })
            }),
        };
        buffer.as_entire_binding()
    }
    pub fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        chart: crate::mesh::lightmap::Lightmap,
    ) -> Result<(Box<Chart>, u64), String> {
        let uv_bytes = bytemuck::cast_slice(&chart.uv);
        if uv_bytes.is_empty()
            || uv_bytes.len() > device.limits().max_storage_buffer_binding_size as usize
        {
            return Err("Invalid LUMA_lightmap coordinate buffer".into());
        }
        let uv = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Unorm16 UV1"),
            usage: BufferUsages::STORAGE,
            contents: uv_bytes,
        });
        let mut allocated = 0;
        let view = if let Some(view) = self.find(&chart.image) {
            view
        } else {
            let img = image::load_from_memory(&chart.image)
                .map_err(|e| format!("LUMA_lightmap: {e}"))?
                .into_rgba8();
            let (width, height) = img.dimensions();
            if width.max(height) > device.limits().max_texture_dimension_2d
                || width.min(height) == 0
            {
                return Err("Invalid LUMA_lightmap dimensions".into());
            }
            allocated = u64::from(width) * u64::from(height) * 4;
            let texture = device.create_texture_with_data(
                queue,
                &TextureDescriptor {
                    label: Some("LUMA_lightmap"),
                    size: Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8UnormSrgb,
                    usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                &img,
            );
            let view = Arc::new(texture.create_view(&Default::default()));
            self.views
                .insert(chart.image.clone(), Arc::downgrade(&view));
            view
        };
        self.last = Some((chart.image, Arc::downgrade(&view)));
        Ok((
            Box::new(Chart {
                uv,
                anchor: chart.anchor,
                view,
            }),
            allocated,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::anchored;
    use glam::{DVec3, Mat4, Vec3};
    #[test]
    fn lightmap_anchor_tracks_rebasing_but_rejects_translation_rotation_or_scale() {
        let a = Mat4::from_translation(Vec3::new(100_003., 1.25, 2.)) * Mat4::from_rotation_y(0.72);
        let local = Mat4::from_translation(Vec3::new(3., 1.25, 2.)) * Mat4::from_rotation_y(0.72);
        let origin = DVec3::new(100_000., 0., 0.);
        assert!(anchored(a, a, DVec3::ZERO));
        assert!(anchored(a, local, origin));
        assert!(!anchored(a, a, origin));
        for moved in [
            Mat4::from_translation(Vec3::Y * 0.001),
            Mat4::from_rotation_y(0.001),
            Mat4::from_scale(Vec3::new(1., 1.001, 1.)),
        ] {
            assert!(!anchored(a, local * moved, origin));
        }
    }
}
