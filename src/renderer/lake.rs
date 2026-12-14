//! A horizontal, finite plane defined by an empty glTF node. The two horizontal
//! basis vectors are the half edges, so a rotated or translated basin works too.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Lake {
    pub center: Vec3,
    pub axes: Vec4,
}

impl Lake {
    pub fn new(transform: Mat4) -> Result<Self, String> {
        let x = transform.x_axis.truncate();
        let z = transform.z_axis.truncate();
        let area = x.cross(z).length();
        if !transform.is_finite()
            || !area.is_finite()
            || area < 1e-6
            || x.y.abs() > 0.00001
            || z.y.abs() > 0.00001
        {
            return Err("LumaLake needs a finite horizontal surface".into());
        }
        Ok(Self {
            center: transform.w_axis.truncate(),
            axes: Vec4::new(x.x, x.z, z.x, z.z),
        })
    }

    pub fn visible(self, clip: Mat4) -> bool {
        let [a, b, c, d] = self.axes.to_array();
        let plane = Mat4::from_cols(
            Vec4::new(a, 0., b, 0.),
            Vec4::Y,
            Vec4::new(c, 0., d, 0.),
            self.center.extend(1.),
        );
        let edge = Vec3::new(1., 0., 1.);
        super::visible(clip * plane, -edge, edge)
    }

    pub fn mirror(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            Vec3::new(1., -1., 1.),
            glam::Quat::IDENTITY,
            Vec3::Y * (2. * self.center.y),
        )
    }
}

// Allocate the only extra full-size color target on demand. The capture
// borrows the main G-buffer before it is filled for the viewer.
pub(super) struct Capture {
    pub radiance: TextureView,
    pub images: BindGroup,
}

impl Capture {
    pub fn new(device: &Device, pipes: &Pipelines, hdr: &TextureView) -> Self {
        let size = hdr.texture().size();
        let copies = if cfg!(test) {
            TextureUsages::COPY_SRC
        } else {
            TextureUsages::empty()
        };
        let radiance = copyable_target(
            device,
            "Lake mirror",
            size.width,
            size.height,
            1,
            HDR,
            copies,
        )
        .create_view(&Default::default());
        let images = bind(
            device,
            &pipes.background,
            &[R::TextureView(hdr), R::TextureView(&radiance)],
        );
        Self { radiance, images }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lake_reflects_about_authored_level_including_jitter() {
        let lake = Lake::new(Mat4::from_translation(Vec3::Y * 1.2)).unwrap();
        let m = lake.mirror();
        let camera = Camera::default();
        let clip = jittered_clip(camera, 1920., 1080., 7);
        let hit = Vec3::new(0.8, 1.2, 0.4);
        let above = hit + (hit - m.transform_point3(camera.eye)) * 4.;
        assert!(above.y > hit.y);
        let a = clip.project_point3(hit);
        let b = (clip * m).project_point3(above);
        assert!((a.truncate() - b.truncate()).length() < 1e-5);
        assert!((m * m).abs_diff_eq(Mat4::IDENTITY, 1e-5));
    }

    #[test]
    fn tilted_or_offscreen_lakes_do_not_render() {
        assert!(Lake::new(Mat4::from_rotation_x(0.1)).is_err());
        assert!(Lake::new(Mat4::ZERO).is_err());
        let clip = jittered_clip(Camera::default(), 1920., 1080., 2);
        let yaw = Mat4::from_rotation_y(0.6);
        assert!(Lake::new(yaw).unwrap().visible(clip));
        let away = Mat4::from_translation(Vec3::Z * 20.) * yaw;
        assert!(!Lake::new(away).unwrap().visible(clip));
    }
}
