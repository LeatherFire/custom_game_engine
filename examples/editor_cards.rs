//! Build the native content browser's contact sheet from the same renderer
//! as the viewport. Only run on an explicit list of trusted repository assets.
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use glam::Vec3;
    use image::{RgbaImage, codecs::jpeg::JpegEncoder, imageops};
    use luma_engine::{
        editor_scene::Snapshot,
        game::{Commands, Light, Object},
    };
    use std::{env, fs, path::PathBuf};
    let dir = PathBuf::from(env::args_os().nth(1).ok_or("Expected staging directory")?);
    #[derive(serde::Deserialize)]
    struct Camera {
        position: [f64; 3],
        target: [f64; 3],
        fov: f32,
        #[serde(default)]
        detail: bool,
    }
    #[derive(serde::Deserialize)]
    struct Model {
        path: String,
        view: Option<Camera>,
    }
    let files: Vec<Model> = serde_json::from_slice(&fs::read(dir.join("list.json"))?)?;
    const W: u32 = 256;
    const H: u32 = 160;
    const COLS: u32 = 6;
    let rows = (files.len() as u32).div_ceil(COLS);
    let mut sheet = image::RgbImage::new(W * COLS, H * rows);
    let mut metrics = vec![];
    let mut capture = support::Capture::new(W * 2, H * 2)?;
    capture.engine.set_wind(false);
    for (i, Model { path, view }) in files.iter().enumerate() {
        let object = Object::model(path);
        let mut cmd = Commands::default();
        cmd.reset();
        cmd.spawn(object.clone());
        capture.engine.apply_commands(&mut cmd)?;
        capture.engine.editor_prepare()?;
        let mut snapshot = Snapshot::default();
        snapshot.sync(&capture.engine);
        let item = snapshot.objects.first().ok_or("Missing mesh")?;
        if !item.editable() {
            return Err(format!("Not a rigid object · {path}").into());
        }
        let points = capture
            .engine
            .editor_bounds(item.key())
            .ok_or("No bounds")?
            .map(Vec3::from);
        let low = points.into_iter().reduce(Vec3::min).unwrap();
        let high = points.into_iter().reduce(Vec3::max).unwrap();
        let span = high - low;
        cmd.reset();
        if let Some(view) = view.as_ref().filter(|v| v.detail) {
            cmd.spawn(
                Object::ground()
                    .color([108, 118, 133])
                    .surface(0., 0.86)
                    .at([0., low.y as f64, 0.]),
            );
            cmd.spawn(object);
            let eye = glam::DVec3::from_array(view.position) - glam::DVec3::from_array(view.target);
            let light =
                glam::DVec3::new(eye.x - eye.z * 0.6, 0., eye.z + eye.x * 0.6).normalize_or_zero();
            cmd.sun([light.x as f32, 1.13, light.z as f32], 1.18);
            cmd.camera(view.position, view.target, view.fov);
        } else if let Some(view) = view {
            // An empty interior, separately lit for this asset browser.
            // Only the selected GLB is present, no furniture or scene code.
            cmd.spawn(object);
            let middle = (low + high) * 0.5;
            let radius = span.length().max(1.);
            cmd.spawn_light(
                Light::point()
                    .at(middle.as_dvec3().to_array())
                    .color([255, 230, 198])
                    .range(radius)
                    .intensity(radius * 0.9),
            );
            cmd.sun([-1., 0.48, 0.64], 1.2);
            cmd.camera(view.position, view.target, view.fov);
        } else {
            let scale = 2.0 / span.max_element();
            let shift = Vec3::new(-(low.x + high.x) * 0.5, -low.y, -(low.z + high.z) * 0.5) * scale;
            if !scale.is_finite() || scale <= 0. || !shift.is_finite() {
                return Err(format!("Invalid extents · {path}").into());
            }
            // The same physical framing for exterior views. Raise the eye for flatter
            // objects and fit all corners, including those closest to the camera.
            let flat = (span.y / span.x.max(span.z)).clamp(0., 1.);
            let back = Vec3::new(0.47, 0.31 + 0.76 * (1. - flat).powi(2), 1.).normalize();
            let right = Vec3::Y.cross(back).normalize();
            let up = back.cross(right);
            let center = Vec3::Y * span.y * scale * 0.5;
            let fov = 28_f32;
            let slope = (0.5 * fov.to_radians()).tan();
            let dist = points
                .into_iter()
                .map(|p| {
                    let v = p * scale + shift - center;
                    v.dot(back)
                        + 1.11 * (v.dot(right).abs() * (H as f32 / W as f32)).max(v.dot(up).abs())
                            / slope
                })
                .fold(0.1, f32::max);
            cmd.spawn(Object::ground().color([108, 118, 133]).surface(0., 0.86));
            cmd.spawn(object.size([scale; 3]).at(shift.as_dvec3().to_array()));
            cmd.sun([-1.55, 2.3, 1.18], 1.18);
            cmd.camera(
                (center + back * dist).as_dvec3().to_array(),
                center.as_dvec3().to_array(),
                fov,
            );
        }
        capture.engine.apply_commands(&mut cmd)?;
        capture.settle(&[])?;
        let pixels =
            RgbaImage::from_raw(W * 2, H * 2, capture.read()?).ok_or("Invalid readback")?;
        let tile = imageops::resize(&pixels, W, H, imageops::FilterType::Lanczos3);
        let rgb = image::DynamicImage::ImageRgba8(tile).to_rgb8();
        imageops::replace(
            &mut sheet,
            &rgb,
            (i as u32 % COLS * W).into(),
            (i as u32 / COLS * H).into(),
        );
        metrics.push(serde_json::json!({"size":span.to_array(),"triangles":item.triangles}));
        println!("{path} · {:.2} × {:.2} × {:.2} m", span.x, span.y, span.z);
    }
    JpegEncoder::new_with_quality(fs::File::create_new(dir.join("models.jpg"))?, 92)
        .encode_image(&sheet)?;
    fs::write(dir.join("sizes.json"), serde_json::to_vec(&metrics)?)?;
    Ok(())
}
