//! Compare the editable DCC rig with the same parts loaded through a D1
//! document. No backplates, compositing or per-part renderer overrides.
use super::{
    stage::BodyView,
    support::{Capture, Result},
};
use luma_engine::game::{CameraLook, CameraSettings, Commands, Drive, VehicleSpec};
use std::{fs, path::Path};

struct View {
    name: &'static str,
    eye: [f64; 3],
    focus: [f64; 3],
    lens: f32,
}

fn poses() -> Vec<View> {
    [
        ("hero", [-7.84, 1.901, -9.76], [0., 0.802, -0.29], 88.),
        ("front", [-7.53, 1.718, -9.22], [0., 0.838, -0.289], 78.),
        (
            "lamps",
            [-1.356, 0.974, -3.833],
            [-0.498, 0.707, -2.431],
            56.,
        ),
        ("back", [7.3, 2.13, 9.07], [0., 0.78, 0.265], 81.),
        ("side", [-12.8, 1.014, 0.], [0., 0.807, 0.], 78.),
        ("right", [12.8, 1.014, 0.], [0., 0.807, 0.], 78.),
        ("nose", [0., 0.994, -11.91], [0., 0.774, 0.], 124.),
        ("tail", [0., 1.356, 11.888], [0., 0.82, 0.], 124.),
        ("rim", [-2.265, 0.571, -1.905], [-0.85, 0.381, -1.585], 44.),
        ("room", [0., 1.195, 0.198], [0., 0.942, -0.782], 15.62),
        (
            "dial",
            [-0.394, 1.074, -0.031],
            [-0.399, 0.917, -0.719],
            43.,
        ),
        (
            "door",
            [-1.893, 1.322, -0.118],
            [-0.328, 0.808, -0.279],
            28.,
        ),
        ("open", [-8.52, 3.74, -7.537], [0., 0.795, 0.], 56.),
        ("bay", [0., 2.872, -3.778], [0., 0.858, -1.764], 48.1),
        ("luggage", [1.668, 1.88, 4.204], [0., 0.819, 1.956], 43.),
        ("plan", [-0.72, 12., 0.], [0., 0.7, 0.], 71.),
        ("chassis", [-4.16, 4.118, -4.15], [0., 0.473, -0.226], 48.),
    ]
    .into_iter()
    .map(|(name, eye, focus, lens)| View {
        name,
        eye,
        focus,
        lens,
    })
    .collect()
}

pub fn record(
    target: &mut Capture,
    (width, height): (u32, u32),
    out: &Path,
    spec: VehicleSpec,
    names: &[String],
) -> Result<()> {
    fs::create_dir_all(out)?;
    let warm: u32 = std::env::var("VEHICLE_STUDIO_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);
    let ev = std::env::var("VEHICLE_STUDIO_EV")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.62);
    let mut shown = None;
    let mut vehicle = None;
    let mut prior = Vec::new();
    for view in poses() {
        let name = view.name;
        if names.len() > 1 && !names.iter().any(|k| k == name) {
            continue;
        }
        let mode = match name {
            "plan" => BodyView::Section,
            "chassis" => BodyView::Frame,
            _ => BodyView::Complete,
        };
        let mut commands = Commands::default();
        let sport = name == "front";
        if shown != Some((mode, sport)) {
            commands.reset();
            let mut trim = spec.clone();
            if sport {
                let panel = trim
                    .panels
                    .iter_mut()
                    .find(|p| p.id == "grille")
                    .ok_or_else(|| std::io::Error::other("Missing interchangeable grille"))?;
                panel.model = "assets/vehicles/regent/honeycomb.glb".into();
            }
            let doc = mode.setup(&trim, std::env::var_os("VEHICLE_STUDIO_DARK").is_none());
            commands.register_scene("subject", &serde_json::to_string(&doc)?)?;
            vehicle = Some(commands.load("subject")?.vehicle("subject")?);
            shown = Some((mode, sport));
            prior.clear();
        }
        let id = vehicle.unwrap();
        let mut travel = 0.0f64;
        if mode == BodyView::Complete {
            let mut active = Vec::new();
            for p in spec.panels.iter().filter(|p| p.angle_deg != 0.) {
                let open = match name {
                    "door" => p.id == "front-left",
                    "open" => true,
                    "bay" => p.id == "hood",
                    "luggage" => p.id == "trunk",
                    _ => false,
                };
                if open {
                    active.push(p.id.clone());
                }
                if open != prior.contains(&p.id) {
                    commands.panel(id, &p.id, f64::from(open));
                    travel = travel.max(p.seconds);
                }
            }
            prior = active;
        }
        commands.drive_vehicle(
            id,
            Drive {
                handbrake: 1.,
                ..Default::default()
            },
        );
        let fov = (2. * (18. * height as f32 / (view.lens * width as f32)).atan()).to_degrees();
        commands.camera_with(
            view.eye,
            view.focus,
            fov,
            CameraSettings {
                look: CameraLook::Natural,
                manual: true,
                exposure_ev: ev,
                ..Default::default()
            },
        );
        target.engine.apply_commands(&mut commands)?;
        target.engine.reset_frame_history();
        for _ in 0..(travel * 12.).ceil() as usize {
            target.engine.render(&target.view, &[], [0.; 4], 1. / 12.)?;
        }
        target.engine.reset_frame_history();
        for _ in 0..warm {
            target.tick(&[])?;
        }
        image::save_buffer(
            out.join(format!("metal-{name}.png")),
            &target.read()?,
            width,
            height,
            image::ColorType::Rgba8,
        )?;
        let world = target.engine.world();
        let state = world.vehicle(id).unwrap();
        assert!(state.wheels.iter().all(|w| w.contact) && state.speed.abs() < 0.05);
        println!(
            "{name}  {mode:?}  y={:.4} m, {fov:.1}°, panels {prior:?}",
            state.position[1]
        );
    }
    if shown.is_none() {
        return Err("No studio shot matched the request".into());
    }
    Ok(())
}
