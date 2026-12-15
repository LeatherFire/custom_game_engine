//! Only compiled for the cross-target diagnostic. Same command reader and integrator as Engine.
use crate::scene::{Object, Scene};
use glam::DVec3;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn physics_trace(packet: &[f32], hz: u32, shift: bool) -> Result<Vec<f64>, String> {
    if !matches!(hz, 30 | 60 | 120) {
        return Err("Unsupported diagnostic rate".into());
    }
    let mut scene = Scene::default();
    scene.apply(packet)?;
    let initial = scene.origin;
    let mut changes = 0;
    let mut out = Vec::new();
    for frame in 0..30 * hz {
        let old = scene.origin;
        if shift {
            // Cross the dead band during free fall, contacts and rest, both ways.
            if frame == hz / 4 || frame == 3 * hz {
                scene.camera.eye.x += 48.;
            }
            if frame == hz || frame == 4 * hz {
                scene.camera.eye.x -= 48.;
            }
        }
        scene.follow_viewer();
        changes += u32::from(old != scene.origin);
        scene.advance_physics(1. / hz as f32);
        if (frame + 1) % (hz / 30) != 0 {
            continue;
        }
        let p = scene.physics.as_ref().ok_or("No physics bodies")?;
        for (&entity, binding) in &p.bindings {
            let body = &p.world.bodies[binding.handle];
            if !body.is_dynamic() {
                continue;
            }
            let position = p.anchor + DVec3::from_array(body.translation().to_array());
            let object = scene
                .world
                .get::<&Object>(entity)
                .map_err(|e| e.to_string())?;
            let drawn = scene.origin + object.transform.w_axis.truncate().as_dvec3();
            out.extend(position.to_array());
            out.extend(body.rotation().to_array());
            out.extend(body.linvel().to_array());
            out.push(u8::from(body.is_sleeping()).into());
            out.extend(drawn.to_array());
        }
    }
    if scene.origin != initial || changes != if shift { 4 } else { 0 } {
        return Err("Unexpected render origin sequence".into());
    }
    scene.apply(&[0.; 16])?;
    if scene.physics.is_some() || !scene.world.is_empty() {
        return Err("Physics survived scene reset".into());
    }
    Ok(out)
}
