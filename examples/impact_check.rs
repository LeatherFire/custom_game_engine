//! R08. Drive the ordinary editable impact document at the real fixed physics
//! step. Offscreen captures are evidence of visual state, not frame rates.
#[cfg(target_os = "macos")]
#[path = "../scripts/vehicles/game.rs"]
mod circuit;
#[cfg(target_os = "macos")]
#[path = "support/clip.rs"]
#[allow(dead_code)]
mod clip;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "support/driver.rs"]
mod driver;
#[cfg(target_os = "macos")]
#[path = "../scripts/vehicles/regent.rs"]
mod regent;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;
#[cfg(not(target_os = "macos"))]
fn main() {}

/// Freeze this exact simulation step. Only hide the barrier for inspection
/// angles looking through it. Its collider stays in the world.
#[cfg(target_os = "macos")]
fn inspect(
    capture: &mut support::Capture,
    path: std::path::PathBuf,
    target: glam::DVec3,
    eye: glam::DVec3,
    visible: Option<&[bool]>,
) -> support::Result<()> {
    let view = luma_engine::editor_scene::Viewpoint {
        eye: eye.to_array(),
        target: target.to_array(),
        fov: 39.,
    };
    let e = &mut capture.engine;
    if visible.is_some() {
        e.editor_isolate(visible);
    }
    e.editor_set_viewpoint(view, true)?;
    for _ in 0..16 {
        e.editor_render(&capture.view, &[], [0.; 4], 0., |_| {})?;
    }
    let pixels = capture.read()?;
    if visible.is_some() {
        capture.engine.editor_isolate(None);
    }
    image::save_buffer(path, &pixels, 1280, 720, image::ColorType::Rgba8)?;
    Ok(())
}

/// Frame the panel using its rendered
/// bounds (including its post-release rotation), not a predicted trajectory.
#[cfg(target_os = "macos")]
fn close_up(
    capture: &mut support::Capture,
    out: &std::path::Path,
    chassis: [f64; 3],
    car: &std::ffi::OsStr,
    mark: &str,
    without_barrier: &[bool],
) -> support::Result<()> {
    use glam::DVec3;
    use luma_engine::editor_scene::Snapshot;
    let e = &capture.engine;
    let mut snapshot = Snapshot::default();
    snapshot.sync(e);
    let suffix = if car == "kora" {
        "bonnet.glb"
    } else {
        "hood.glb"
    };
    let panel = snapshot
        .objects
        .iter()
        .find(|p| p.path.as_deref().is_some_and(|s| s.ends_with(suffix)))
        .ok_or("Missing hood")?;
    let corners = e
        .editor_bounds(panel.key())
        .ok_or("Missing hood bounds")?
        .map(|p| glam::Vec3::from(p).as_dvec3());
    let center = DVec3::from(e.editor_camera().1) + (corners[0] + corners[7]) * 0.5;
    let radius = corners[0].distance(corners[7]) * 0.5;
    let mut normal = (corners[2] - corners[0]).normalize();
    if normal.y < 0. {
        normal = -normal;
    }
    let front = (corners[0] - corners[4]).normalize();
    let panel_eye =
        center + (normal * 1.25 + front * 0.5 + DVec3::Y * 0.35).normalize() * radius * 2.9;
    let bay = DVec3::from(chassis) + DVec3::new(0., 0.16, -1.43);
    let nose = DVec3::from(chassis) + DVec3::new(0., 0.05, -1.94);
    // Inspection cameras only. These three models have different ride
    // heights and nose lengths. Vela and Kora carry the lamps on the
    // detachable nose, so keep the view in its rendered frame after impact.
    let origin = DVec3::from(chassis);
    let (glass, lamp, bumper) = if car == "regent" {
        (
            DVec3::new(0., 0.67, -0.80),
            DVec3::new(-0.60, 0.10, -2.42),
            DVec3::new(-0.48, -0.17, -2.34),
        )
    } else if car == "coupe" {
        (
            DVec3::new(0., 0.37, -0.91),
            DVec3::new(-0.67, 0.05, -2.18),
            DVec3::new(-0.51, -0.29, -2.16),
        )
    } else {
        (
            DVec3::new(0., 0.60, -0.83),
            DVec3::new(-0.68, 0.14, -2.10),
            DVec3::new(-0.40, -0.27, -1.95),
        )
    };
    let lamp_axes = if car == "regent" {
        glam::DMat3::IDENTITY
    } else {
        glam::DMat3::from_cols(
            (corners[1] - corners[0]).normalize(),
            (corners[2] - corners[0]).normalize(),
            -front,
        )
    };
    let lamp_origin = if car == "regent" {
        origin
    } else {
        DVec3::from(panel.position)
    };
    let lamp = lamp_origin + lamp_axes * lamp;
    let mut lamp_eye = lamp + lamp_axes * DVec3::new(-0.36, 0.20, -0.79);
    lamp_eye.y = lamp_eye.y.max(0.12);
    let glass = origin + glass;
    let bumper = origin + bumper;
    // A loose nose can come to rest across the roll cage. Look under
    // it from the front, with all of the vehicle geometry still present.
    let glass_eye = glass
        + if car == "kora" {
            DVec3::new(-0.28, -0.15, -1.38)
        } else {
            DVec3::new(-0.40, 1.16, -1.54)
        };
    let views = [
        ("panel", center, panel_eye),
        ("body", bay, bay + DVec3::new(-3.15, 2.32, 0.53)),
        ("front", nose, nose + DVec3::new(-1.05, 0.84, -2.94)),
        ("glass", glass, glass_eye),
        ("lamp", lamp, lamp_eye),
        ("bumper", bumper, bumper + DVec3::new(-1.68, 0.17, -1.18)),
    ];
    for (tag, target, eye) in views {
        let inspection = matches!(tag, "glass" | "lamp" | "bumper");
        if inspection && !matches!(mark, "before" | "76") {
            continue;
        }
        inspect(
            capture,
            out.join(format!("{tag}-{mark}.png")),
            target,
            eye,
            (tag == "front" || inspection).then_some(without_barrier),
        )?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use serde_json::json;
    use std::{env, fs, path::PathBuf};
    let mut args = env::args_os().skip(1);
    let out = PathBuf::from(args.next().ok_or("Output directory")?);
    fs::create_dir(&out)?;
    let car = args.next().ok_or("regent | coupe | kora")?;
    let kora = car == "kora";
    let mode = args.next();
    let side_movie = mode.as_deref() == Some(std::ffi::OsStr::new("--partial-movie"));
    let movie = side_movie || mode.as_deref() == Some(std::ffi::OsStr::new("--movie"));
    let detail = mode.as_deref() == Some(std::ffi::OsStr::new("--detail"));
    let wheel = mode.as_deref() == Some(std::ffi::OsStr::new("--wheel"));
    let driving_flat = mode.as_deref() == Some(std::ffi::OsStr::new("--wheel-bench"));
    let bench = driving_flat || mode.as_deref() == Some(std::ffi::OsStr::new("--bench"));
    let partial = side_movie
        || detail
        || wheel
        || driving_flat
        || mode.as_deref() == Some(std::ffi::OsStr::new("--partial"));
    let (width, height) = if bench { (1920, 1080) } else { (1280, 720) };
    let mut clip = clip::Clip::new(&out, movie, car != "regent")?;
    let mut previous = 0.;
    let mut player = if car == "regent" {
        luma_engine::Player::new(regent::Island::default())
    } else {
        luma_engine::Player::new(circuit::Island::default())
    };
    let doc = fs::read_to_string("scenes/impact.luma.scene.json")?;
    let mut without_barrier = Vec::new();
    let mut radii = None;
    if detail || wheel {
        let source: serde_json::Value = serde_json::from_str(&doc)?;
        for n in source["nodes"].as_array().ok_or("Missing nodes")? {
            without_barrier
                .push(n["parent"] != "run" || n["id"] == "run-left" || n["id"] == "run-right");
            if wheel && n["id"].as_str() == car.to_str() {
                let front = &n["vehicle"]["wheels"];
                radii = Some([
                    front[0]["radius"].as_f64().ok_or("Missing left radius")?,
                    front[1]["radius"].as_f64().ok_or("Missing right radius")?,
                ]);
            }
        }
        assert!(without_barrier.contains(&false));
        assert!(!wheel || radii.is_some());
    }
    player.register_scene("main", &doc)?;
    let mut capture = support::Capture::new(width, height)?;
    capture.engine.enable_offline_audio();
    capture.engine.set_bindings(driver::bindings()?)?;
    let mut trace = Vec::new();
    let mut start = None;
    let mut fastest = 0f64;
    let mut speed = 0f64;
    let mut samples = Vec::new();
    let mut clock = None;
    for frame in 0..540 {
        let since = start.map_or(-1, |first| frame - first);
        let gas = frame >= 12
            && (since > 95
                || if partial {
                    // Use the same 118m barrier but release the pedal near 50 km/h.
                    since < 0 && speed < 13.9
                } else {
                    since < 80
                });
        let e = &mut capture.engine;
        // Eight-frame batches drain the Metal queue at both boundaries.
        // Keep readback, PNG encoding and camera cuts out of the measurements.
        let sample = if since < 0 { frame - 48 } else { since - 1 };
        let measured = bench && (0..64).contains(&sample);
        if measured && sample % 8 == 0 {
            e.device.poll(wgpu::PollType::Wait)?;
            clock = Some(std::time::Instant::now());
        }
        e.action_key("KeyV", frame == 6 && kora);
        e.action_key("KeyR", since == 82);
        driver::set(e, u8::from(gas), false);
        // Normal orbit input, held long enough to show the panel leaving the
        // car. No cuts, interpolation or camera offsets in the renderer.
        let ease = |frames: i32, count: f32| {
            let p = (frames as f32 / count).clamp(0., 1.);
            p * p * (3. - 2. * p)
        };
        let angle = if side_movie || driving_flat {
            -1.48
        } else if kora {
            -1.18
        } else if car == "coupe" {
            1.32
        } else {
            0.53
        };
        let yaw = angle * (0.82 * ease(frame - 28, 134.) + 0.18 * ease(since, 70.));
        let orbit = if (movie || partial) && since < 82 {
            yaw - previous
        } else {
            0.
        };
        // Raise the chase camera with ordinary vertical orbit input. The
        // barrier stays visible throughout the partial-impact film.
        let rise = if side_movie { -0.31 * orbit } else { 0. };
        previous = yaw;
        player.render(
            e,
            &capture.view,
            [orbit * 320., rise * 320., 0., 0.],
            [f32::from(gas), -1., -1., 0.],
            1. / 30.,
        )?;
        clip.sound(e, frame as usize)?;
        if measured && sample % 8 == 7 {
            e.device.poll(wgpu::PollType::Wait)?;
            let ms = clock.take().unwrap().elapsed().as_secs_f64() * 125.;
            let camera = e.editor_viewpoint();
            samples.push(
                json!({"end":frame, "phase":if since < 0 {"drive"} else {"debris"},
                "msPerFrame":ms, "eye":camera.eye, "target":camera.target, "fov":camera.fov}),
            );
        }
        let id = e
            .editor_vehicle(if kora { 2 } else { 1 })
            .ok_or("No chassis")?;
        let world = e.world();
        let t = world.vehicle(id).unwrap();
        speed = t.speed;
        let d = t.damage.as_ref().ok_or("Missing vehicle.damage")?;
        if start.is_none() {
            fastest = fastest.max(t.speed);
            if d.hits > 0 {
                println!("impact at {frame} · {fastest:.2} m/s · {d:?}");
                start = Some(frame);
            }
        }
        let mut row =
            json!({"frame":frame,"speed":t.speed,"rpm":t.rpm,"pos":t.position,"damage":d});
        if wheel {
            row["rotation"] = json!(t.rotation);
            row["forward"] = json!(t.forward);
            row["wheels"] = json!(t.wheels);
        }
        trace.push(row);
        if since == 76 {
            if partial {
                assert!(d.smoking && !d.disabled && !d.exploded && t.rpm > 0.);
                assert_eq!(d.detached_wheels.len() + d.detached_panels.len(), 1);
            } else {
                assert!(d.disabled && d.exploded && d.smoking && t.rpm == 0.);
            }
            assert!(!d.detached_wheels.is_empty() || !d.detached_panels.is_empty());
        }
        if since == 120 {
            assert_eq!(d.hits, 0);
            assert!(d.detached_wheels.is_empty() && d.detached_panels.is_empty());
            assert!(t.speed > 1.);
        }
        let save = frame == 35 || matches!(since, 1 | 3 | 6 | 10 | 17 | 26 | 45 | 76 | 91);
        if wheel && (frame == 35 || matches!(since, 76 | 120)) {
            use glam::DVec3;
            let mark = match since {
                76 => "76",
                120 => "reset",
                _ => "before",
            };
            // Keep the camera offset in track space. Following steering or
            // spin would hide the alignment change. Zoom uses the intact
            // tyre radius, even after the car settles on a puncture.
            let chassis = DVec3::from(t.position);
            let [left, right] = radii.unwrap();
            for (index, tag, side, radius) in [(0, "wheel", -1., left), (1, "right", 1., right)] {
                let hub = capture
                    .engine
                    .editor_wheel_measure(id, index, 0)
                    .ok_or("Missing wheel")?;
                let target = DVec3::from(hub.center);
                let eye = target + DVec3::new(side * 3.55, -0.15, -1.55) * radius;
                inspect(
                    &mut capture,
                    out.join(format!("{tag}-{mark}.png")),
                    target,
                    eye,
                    Some(&without_barrier),
                )?;
            }
            inspect(
                &mut capture,
                out.join(format!("alignment-{mark}.png")),
                chassis,
                chassis + DVec3::new(-4.65, 4.1, -4.82),
                Some(&without_barrier),
            )?;
        } else if detail && (frame == 35 || matches!(since, 3 | 10 | 17 | 26 | 76)) {
            let chassis = t.position;
            let detached = !d.detached_panels.is_empty();
            let mark = if detached {
                format!("{since:02}")
            } else {
                "before".to_string()
            };
            close_up(&mut capture, &out, chassis, &car, &mark, &without_barrier)?;
        }
        if frame >= 10 && !bench && !detail && !wheel && (clip.filming() || save) {
            let pixels = capture.read()?;
            clip.submit(&pixels)?;
            if save {
                let name = if frame == 35 {
                    "before".to_string()
                } else {
                    format!("impact-{since:02}")
                };
                image::save_buffer(
                    out.join(format!("{name}.png")),
                    &pixels,
                    width,
                    height,
                    image::ColorType::Rgba8,
                )?;
            }
        }
        if since == 120 {
            break;
        }
    }
    clip.finish(&out, "rust", "impact.mp4")?;
    if bench {
        assert_eq!(samples.len(), 16);
        fs::write(
            out.join("timings.json"),
            serde_json::to_vec_pretty(&samples)?,
        )?;
    }
    fs::write(out.join("trace.json"), serde_json::to_vec(&trace)?)?;
    assert_eq!(start.unwrap() + 120, trace.len() as i32 - 1);
    Ok(())
}
