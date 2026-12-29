//! R03 · Multi-view check of the actual vehicle and its freely mounted parts.
//! Run in a Circuit project, or pass its document after the output directory.
#[cfg(target_os = "macos")]
#[path = "support/lamps.rs"]
mod lamps;
#[cfg(target_os = "macos")]
#[path = "support/panels.rs"]
mod panels;
#[cfg(target_os = "macos")]
#[path = "support/reel.rs"]
mod reel;
#[cfg(target_os = "macos")]
#[path = "support/showcase.rs"]
mod showcase;
#[cfg(target_os = "macos")]
#[path = "../src/editor/level/vehicle/stage.rs"]
mod stage;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;
#[cfg(target_os = "macos")]
#[path = "support/suspension.rs"]
mod suspension;

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::game::{
        Body, CameraLook, CameraSettings, Commands, Drive, Light, Object, Vehicle, VehicleSpec,
    };
    use std::{fs, path::PathBuf};
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().ok_or("Output directory")?);
    let file = args
        .next()
        .unwrap_or_else(|| "scenes/main.luma.scene.json".into());
    let id = args.next().unwrap_or_else(|| "kora".into());
    let names = args.collect::<Vec<_>>();
    let text = fs::read_to_string(file)?;
    let doc: serde_json::Value = serde_json::from_str(&text)?;
    let node = doc["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == id)
        .ok_or("Missing vehicle")?;
    let spec: VehicleSpec = serde_json::from_value(node["vehicle"].clone())?;
    let at: [f64; 3] = serde_json::from_value(node["transform"]["position"].clone())?;
    let pit = names.iter().any(|k| k == "pit");
    let light = names.iter().any(|k| k == "soft");
    let studio = names.iter().any(|k| k == "studio");
    let low = spec.size[1] < 1.0;
    let tour = names.iter().any(|k| k == "showcase");
    let film = names.iter().any(|k| k == "reel");
    let moving = names.iter().any(|k| k == "travel");
    let panels = names.iter().any(|k| k == "panels");
    let (width, height) = if panels {
        (1536, 1024)
    } else if film || moving || tour {
        (1920, 1080)
    } else if names.iter().any(|k| k == "large") {
        (2560, 1440)
    } else {
        (1600, 900)
    };
    let mut target = support::Capture::new(width, height)?;
    // Isolate material-order and lighting differences between a single
    // model and an assembly in the same pose. No player options change.
    if names.iter().any(|name| name == "no-local") {
        target.engine.set_local_reflections(false);
    }
    if names.iter().any(|name| name == "no-probes") {
        target.engine.set_probe_gi(false);
    }
    if tour {
        return showcase::record(&mut target, spec, &out);
    }
    if panels {
        return panels::record(&mut target, (width, height), &out, spec, &names);
    }
    if names.iter().any(|s| s == "lamps") {
        return lamps::record(&mut target, (width, height), &out, spec, &id, at[1]);
    }
    if pit && names.iter().any(|s| s == "bend") {
        return bend(&mut target, (width, height), &out, doc, &id, &names);
    }
    let mut cmd = Commands::default();
    let vehicle = if pit {
        cmd.register_scene("main", &text)?;
        cmd.load("main")?.vehicle(&id)?
    } else if studio {
        cmd.register_scene("studio", &serde_json::to_string(&stage::set(&spec))?)?;
        cmd.load("studio")?.vehicle("subject")?
    } else {
        cmd.spawn(
            Object::ground()
                .body(Body::Fixed)
                .surface(0.22, 0.345)
                .color([124, 128, 132]),
        );
        cmd.sun([-0.62, 0.515, -0.58], if light { 0.16 } else { 1.06 });
        if light {
            for (p, c, h) in stage::SOURCES {
                cmd.spawn_light(
                    Light::spot()
                        .at(p)
                        .color(c)
                        .intensity(h)
                        .aim_at([0., 0.85, 0.])
                        .range(16.)
                        .angle_deg(54.)
                        .shadow(true),
                );
            }
        }
        cmd.vehicle(Vehicle::new(spec.clone()).at([0., at[1], 0.]))?
    };
    let offset = |[x, y, z]: [f64; 3]| {
        if pit {
            [x + at[0], y, z + at[2]]
        } else {
            [x, y, z]
        }
    };
    target.engine.apply_commands(&mut cmd)?;
    fs::create_dir_all(&out)?;
    let ev = std::env::var("VEHICLE_STUDIO_EV")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.);
    if moving {
        if !pit || studio || film {
            return Err("travel requires the pit track".into());
        }
        return suspension::record(&mut target, vehicle, &out, &spec, ev);
    }
    if film {
        if !studio || pit {
            return Err("reel requires the studio set".into());
        }
        return reel::film(
            &mut target,
            vehicle,
            &out.join(format!("{id}.mp4")),
            low,
            ev,
        );
    }
    let frames = std::env::var("VEHICLE_STUDIO_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(32);
    if pit && names.iter().any(|s| s == "driver") {
        let wheel = spec
            .instruments
            .as_ref()
            .and_then(|c| c.steering_wheel.as_ref())
            .ok_or("Missing steering mount")?;
        // Stationary, same camera as Play. Retain the gantry, road and horizon
        // in the shot to check transmission through the main windshield.
        let mut cmd = Commands::default();
        cmd.drive_vehicle(
            vehicle,
            Drive {
                handbrake: 1.,
                ..Default::default()
            },
        );
        target.engine.apply_commands(&mut cmd)?;
        for _ in 0..18 {
            target.tick(&[])?;
        }
        let (p, t) = stage::driver(wheel.pivot, 0., 0.);
        cmd.vehicle_camera(
            vehicle,
            p,
            t,
            65.,
            CameraSettings {
                manual: true,
                look: CameraLook::Natural,
                exposure_ev: ev,
                ..Default::default()
            },
        );
        target.engine.apply_commands(&mut cmd)?;
        target.engine.reset_frame_history();
        for _ in 0..frames {
            target.tick(&[])?;
        }
        image::save_buffer(
            out.join(format!("{id}-driver.png")),
            &target.read()?,
            width,
            height,
            image::ColorType::Rgba8,
        )?;
        return Ok(());
    }
    for (name, p, t, fov) in [
        ("front", [-4.85, 1.64, -7.56], [0., 0.944, -0.16], 19.),
        ("back", [4.94, 1.62, 7.67], [0., 0.93, 0.09], 19.),
        ("hero", [-5.23, 2.38, -6.76], [0., 0.9, -0.16], 20.),
        ("profile", [-12.35, 1.21, 0.], [0., 1.07, 0.], 16.15),
        ("rear", [0., 1.006, 7.94], [0., 0.925, 0.16], 19.55),
        ("nose", [0., 1.074, -8.47], [0., 0.919, -0.48], 19.55),
        ("top", [-3.3, 6., -4.], [0., 0.9, -0.23], 26.5),
        ("rim", [-2.99, 0.69, -2.144], [-1.03, 0.54, -1.43], 32.),
        ("eye", [-2.583, 1.419, -3.02], [-0.62, 1.01, -1.89], 21.),
        ("tail", [1.148, 1.6, 3.751], [0.08, 1.076, 1.86], 22.5),
        ("cab", [-1.83, 1.67, -0.38], [-0.1, 1.239, 0.133], 26.),
        ("shock", [0.82, 0.583, 2.99], [0.58, 0.754, 1.43], 29.),
        ("steer", [-4.17, 0.83, -5.58], [0., 0.761, -0.74], 26.),
        ("lock", [-3.73, 0.56, -1.96], [-1.04, 0.54, -1.43], 27.),
    ] {
        if !names.is_empty() && !names.iter().any(|s| s == name || s == "all") {
            continue;
        }
        let settings = CameraSettings {
            manual: true,
            look: if names.iter().any(|s| s == "default") {
                CameraLook::default()
            } else {
                CameraLook::Natural
            },
            exposure_ev: ev,
            ..Default::default()
        };
        let mut camera = Commands::default();
        let mut aim = offset(t);
        let mut eye = offset(p);
        if low {
            let dy = match name {
                "rim" | "steer" => 0.,
                "tail" | "shock" => 0.181,
                "eye" | "cab" => 0.39,
                _ => 0.329,
            };
            eye[1] -= dy * 0.56;
            aim[1] -= dy;
        }
        camera.camera_with(eye, aim, fov, settings);
        if name == "steer" || name == "lock" {
            camera.drive_vehicle(
                vehicle,
                Drive {
                    steer: if name == "steer" { 1. } else { -1. },
                    ..Default::default()
                },
            );
        }
        target.engine.apply_commands(&mut camera)?;
        target.engine.reset_frame_history();
        for _ in 0..frames {
            target.tick(&[])?;
        }
        image::save_buffer(
            out.join(format!("{id}-{name}.png")),
            &target.read()?,
            width,
            height,
            image::ColorType::Rgba8,
        )?;
        let w = target.engine.world().vehicle(vehicle).unwrap().wheels[0];
        println!(
            "{id} · {name} · left {:.1}° / {:.1}mm",
            w.steer.to_degrees(),
            w.compression * 1000.
        );
    }
    Ok(())
}

// Compare verge assets from the same turn without introducing a test camera
// into the project. Only the in-memory instance of the selected car is moved.
#[cfg(target_os = "macos")]
fn bend(
    target: &mut support::Capture,
    (width, height): (u32, u32),
    out: &std::path::Path,
    mut doc: serde_json::Value,
    id: &str,
    names: &[String],
) -> support::Result<()> {
    use luma_engine::game::{CameraSettings, Commands};
    use serde_json::json;
    let a = 0.395_f64;
    let (dx, dz) = (a.sin(), -a.cos());
    let (x, z) = (38. + 40. * dz, -210. - 40. * dx);
    let scene = doc["nodes"].as_array_mut().unwrap();
    let car = scene
        .iter_mut()
        .find(|n| n["id"] == id)
        .ok_or("Missing vehicle")?;
    let pos = &mut car["transform"]["position"];
    pos[0] = json!(x);
    pos[2] = json!(z);
    car["transform"]["rotation"] = json!([0., -a, 0.]);
    let mut setup = Commands::default();
    setup.register_scene("main", &serde_json::to_string(&doc)?)?;
    setup.load("main")?;
    target.engine.apply_commands(&mut setup)?;
    std::fs::create_dir_all(out)?;
    for (key, eye, aim, fov) in [
        (
            "bend",
            [x - 6.85 * dx, 2.67, z - 6.85 * dz],
            [x + 2.35 * dx, 1.23, z + 2.35 * dz],
            42.,
        ),
        ("verge", [x - 2., 1.47, z - 1.], [-26., 6.2, -242.], 52.),
        ("return", [77., 1.67, -168.], [74., 2.4, -119.], 43.),
        ("apex", [34., 1.75, -248.], [57., 2.37, -251.], 46.),
        ("high", [33., 24., -249.], [46., 1., -281.], 48.),
    ] {
        if !names.iter().any(|s| s == key) {
            continue;
        }
        let mut cmd = Commands::default();
        cmd.camera_with(
            eye,
            aim,
            fov,
            CameraSettings {
                manual: true,
                exposure_ev: -0.22,
                ..Default::default()
            },
        );
        target.engine.apply_commands(&mut cmd)?;
        target.engine.reset_frame_history();
        target.settle(&[])?;
        image::save_buffer(
            out.join(format!("{id}-{key}.png")),
            &target.read()?,
            width,
            height,
            image::ColorType::Rgba8,
        )?;
    }
    Ok(())
}
