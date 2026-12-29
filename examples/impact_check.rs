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

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use serde_json::json;
    use std::{env, fs, path::PathBuf};
    const W: u32 = 1280;
    const H: u32 = 720;
    let mut args = env::args_os().skip(1);
    let out = PathBuf::from(args.next().ok_or("Output directory")?);
    fs::create_dir(&out)?;
    let car = args.next().ok_or("regent | coupe | kora")?;
    let kora = car == "kora";
    let mode = args.next();
    let movie = mode.as_deref() == Some(std::ffi::OsStr::new("--movie"));
    let partial = mode.as_deref() == Some(std::ffi::OsStr::new("--partial"));
    let mut clip = clip::Clip::new(&out, movie, car != "regent")?;
    let mut previous = 0.;
    let mut player = if car == "regent" {
        luma_engine::Player::new(regent::Island::default())
    } else {
        luma_engine::Player::new(circuit::Island::default())
    };
    let doc = fs::read_to_string("scenes/impact.luma.scene.json")?;
    player.register_scene("main", &doc)?;
    let mut capture = support::Capture::new(W, H)?;
    capture.engine.enable_offline_audio();
    capture.engine.set_bindings(driver::bindings()?)?;
    let mut trace = Vec::new();
    let mut start = None;
    let mut fastest = 0f64;
    let mut speed = 0f64;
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
        e.action_key("KeyV", frame == 6 && kora);
        e.action_key("KeyR", since == 82);
        driver::set(e, u8::from(gas), false);
        // Normal orbit input, held long enough to show the panel leaving the
        // car. No cuts, interpolation or camera offsets in the renderer.
        let ease = |frames: i32, count: f32| {
            let p = (frames as f32 / count).clamp(0., 1.);
            p * p * (3. - 2. * p)
        };
        let angle = if kora {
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
        previous = yaw;
        player.render(
            e,
            &capture.view,
            [orbit * 320., 0., 0., 0.],
            [f32::from(gas), -1., -1., 0.],
            1. / 30.,
        )?;
        clip.sound(e, frame as usize)?;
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
        trace.push(json!({"frame":frame,"speed":t.speed,"rpm":t.rpm,"pos":t.position,"damage":d}));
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
        if frame >= 10 && (clip.filming() || save) {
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
                    W,
                    H,
                    image::ColorType::Rgba8,
                )?;
            }
        }
        if since == 120 {
            break;
        }
    }
    clip.finish(&out, "rust", "impact.mp4")?;
    fs::write(out.join("trace.json"), serde_json::to_vec(&trace)?)?;
    assert_eq!(start.unwrap() + 120, trace.len() as i32 - 1);
    Ok(())
}
