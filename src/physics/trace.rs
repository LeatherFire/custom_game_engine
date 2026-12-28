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

/// Drive a real D1 document without a graphics adapter. The test client sets
/// inputs at 30 Hz. The engine still integrates at its regular 120 Hz.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn vehicle_trace(document: &str, key: &str, hz: u32, inputs: &str) -> Result<String, String> {
    let actions: Vec<crate::vehicle::Drive> =
        serde_json::from_str(inputs).map_err(|e| e.to_string())?;
    vehicle_trial(document, key, hz, actions.len(), |i, _| actions[i])
}

pub fn vehicle_trial(
    document: &str,
    key: &str,
    hz: u32,
    count: usize,
    mut sample_input: impl FnMut(usize, &crate::vehicle::Telemetry) -> crate::vehicle::Drive,
) -> Result<String, String> {
    use crate::game::Commands;
    if !matches!(hz, 30 | 60 | 120) {
        return Err("Unsupported rate".into());
    }
    if count > 3600 {
        return Err("Trace too long".into());
    }
    let mut scene = Scene::default();
    let mut commands = Commands::default();
    commands.register_scene("test", document)?;
    let level = commands.load("test")?;
    let car = level.vehicle(key)?;
    scene.apply_commands(&mut commands)?;
    let mut trace = Vec::new();
    for i in 0..count {
        let input = sample_input(i, scene.vehicle(car.get()).ok_or("Missing vehicle")?);
        commands.drive_vehicle(car, input);
        scene.apply_commands(&mut commands)?;
        for _ in 0..hz / 30 {
            scene.advance_physics(1. / hz as f32);
        }
        let state = scene.vehicle(car.get()).ok_or("Missing vehicle")?;
        let mut sample = vec![
            state.position[0],
            state.position[1],
            state.position[2],
            state.speed,
            state.rpm,
            f64::from(state.gear),
            state.forward[0],
            state.forward[1],
            state.forward[2],
            state.velocity[1],
        ];
        for w in &state.wheels {
            sample.extend([
                f64::from(w.contact),
                w.compression,
                w.load,
                w.grip,
                w.longitudinal,
                w.lateral,
                w.slip,
                w.slip_angle,
                w.angular_speed,
                w.drive_torque,
                w.brake_torque,
                f64::from(w.abs),
                f64::from(w.traction_control),
                w.steer,
            ]);
        }
        if sample.iter().any(|x| !x.is_finite()) {
            return Err("Nonfinite vehicle output".into());
        }
        trace.push(sample);
    }
    level.unload(&mut commands);
    scene.apply_commands(&mut commands)?;
    if scene.physics.is_some() || !scene.world.is_empty() {
        return Err("Incomplete unload".into());
    }
    serde_json::to_string(&trace).map_err(|e| e.to_string())
}
