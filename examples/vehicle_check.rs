//! Replays native input frames on a readable Metal target. No test controls
//! enter a game bundle. Run from an isolated app's Contents/Resources folder.
#[cfg(target_os = "macos")]
#[path = "support/clip.rs"]
mod clip;
#[cfg(target_os = "macos")]
#[path = "../scripts/vehicles/game.rs"]
mod demo;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "support/driver.rs"]
mod driver;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::{Player, ProjectPlayer};
    use serde_json::{Value, json};
    use std::{fs, path::PathBuf};
    let mut args = std::env::args().skip(1);
    let lang = args.next().ok_or("ts | rust")?;
    let out = PathBuf::from(args.next().ok_or("Output directory")?);
    fs::create_dir_all(&out)?;
    let mut game = match lang.as_str() {
        "ts" => Some(ProjectPlayer::isolated(&out.join("private"))?),
        "rust" => None,
        _ => return Err("ts | rust".into()),
    };
    let mut rust = Player::new(demo::Island::default());
    if game.is_none() {
        rust.register_scene("main", &fs::read_to_string("scenes/main.luma.scene.json")?)?;
    }
    let mut target = support::Capture::new(1280, 720)?;
    target.engine.set_bindings(driver::bindings()?)?;
    target.engine.enable_offline_audio();
    let mut clip = clip::Clip::new(&out, args.next().as_deref() == Some("--movie"), true)?;
    let mut stats = Vec::new();
    let mut max = [0_f64; 2];
    let mut min_grip = 1_f64;
    let mut air = 0;
    let mut landed = false;
    let mut seen_abs = [false; 2];
    let mut braking = false;
    let mut angle = 0.;
    let mut air_frame = 0;
    let mut end = 0.;
    let mut steering = 0_f64;
    let mut shift = [0_i64; 2];
    let mut zero = 0.;
    let dt = 1. / 30.;
    for frame in 0..820 {
        let e = &mut target.engine;
        let pick = usize::from(frame >= 310);
        // UI events travel through the real UI02 hit test and public game handlers.
        let button = match frame {
            293 | 781 => Some("reset"),
            310 => Some("change"),
            800 => Some("camera"),
            _ => None,
        };
        if let Some(id) = button {
            clip::click(e, id)?;
            angle = 0.;
        }
        // Rotate the chase camera with the same yaw deltas as a drag.
        let desired = match frame {
            40..=173 => {
                0.89 * (std::f32::consts::PI * (frame - 40) as f32 / 133.)
                    .sin()
                    .powi(2)
            }
            523..=669 => {
                -1.28
                    * (std::f32::consts::PI * (frame - 523) as f32 / 146.)
                        .sin()
                        .powi(2)
            }
            _ => 0.,
        };
        let gas = (40..193).contains(&frame) || (334..781).contains(&frame) && !braking;
        let brake = (193..293).contains(&frame) || braking && frame < 781;
        if frame == 193 {
            assert!(!e.ui_key("ArrowLeft", false));
        }
        let camera = [
            (desired - angle) * 320.,
            0.,
            0.,
            if brake { -dt } else { 0. },
        ];
        angle = desired;
        let keys = u8::from(gas)
            + match frame {
                104..=105 => 8,
                106..=107 => 2,
                _ => 0,
            };
        let extra = [keys as f32, -1., -1., 0.];
        driver::set(e, keys as u8, brake);
        if let Some(ref mut player) = game {
            player.render(e, &target.view, camera, extra, dt)?;
        } else {
            rust.render(e, &target.view, camera, extra, dt)?;
        }
        // 30 Hz video and 48 kHz stereo share the simulation clock.
        // Include the ten warm-up frames in transport, trim both together.
        clip.sound(e, frame)?;
        let feedback: Value = serde_json::from_str(&e.character_frame().ok_or("Missing cars")?)?;
        let cars = feedback["vehicles"].as_object().ok_or("Missing vehicles")?;
        assert_eq!(cars.len(), 2);
        let car = &cars[if pick == 0 { "1" } else { "2" }];
        let wheels = car["wheels"].as_array().unwrap();
        assert_eq!(wheels.len(), 4);
        let contacts = wheels.iter().filter(|w| w["contact"] == true).count();
        let z = car["position"][2].as_f64().unwrap();
        let kmh = car["speed"].as_f64().unwrap() * 3.6;
        max[pick] = max[pick].max(kmh);
        shift[pick] = shift[pick].max(car["gear"].as_i64().unwrap());
        for w in wheels {
            seen_abs[pick] |= w["abs"] == true;
            steering = steering.max(w["steer"].as_f64().unwrap().abs());
            if w["contact"] == true {
                min_grip = min_grip.min(w["grip"].as_f64().unwrap());
            } else {
                assert_eq!(w["load"], 0.);
            }
        }
        if pick == 1 && contacts == 0 && z < -150. {
            if air == 0 {
                air_frame = frame;
            }
            air += 1;
        }
        if pick == 1 && air > 0 && contacts == 4 && !landed {
            assert!(!e.ui_key("ArrowLeft", false));
            landed = true;
            braking = true;
        }
        if frame == 292 {
            zero = kmh;
        }
        if frame == 780 {
            end = kmh;
        }
        if frame == 305 {
            assert!((z - 4.1).abs() < 0.01)
        }
        if frame == 799 {
            assert!((z - 5.64).abs() < 0.01)
        }
        let shot = match frame {
            38 => Some("start"),
            111 => Some("coupe"),
            327 => Some("kora"),
            817 => Some("camera"),
            _ if air == 18 && contacts == 0 => Some("jump"),
            _ => None,
        };
        if frame >= 10 && (clip.filming() || shot.is_some()) {
            let pixels = target.read()?;
            clip.submit(&pixels)?;
            if let Some(name) = shot {
                image::save_buffer(
                    out.join(format!("{lang}-metal-{name}.png")),
                    &pixels,
                    1280,
                    720,
                    image::ColorType::Rgba8,
                )?;
            }
        }
        if frame % 30 == 0 {
            stats.push(json!([
                frame,
                pick,
                car["position"],
                kmh,
                contacts,
                car["gear"],
                car["rpm"]
            ]));
        }
    }
    clip.finish(&out, &lang, "circuit.mp4")?;
    let log = json!({"frames":820,"stepHz":30,"language":lang,"peakKmh":max,"finalKmh":[zero,end],"abs":seen_abs,
        "steer":steering,"minGrip":min_grip,"gears":shift,"airFrame":air_frame,"airSeconds":air as f64/30.,"landed":landed,"samples":stats});
    fs::write(
        out.join(format!("{lang}-metal.json")),
        serde_json::to_vec_pretty(&log)?,
    )?;
    assert!(
        landed
            && air > 24
            && seen_abs == [true, true]
            && shift == [3, 3]
            && min_grip < 0.5
            && steering > 0.03,
        "air={air} landed={landed} abs={seen_abs:?} gears={shift:?} min_grip={min_grip} steer={steering}"
    );
    assert!(
        max[0] > 100. && max[1] > 93. && end.abs() < 0.4 && zero.abs() < 0.4,
        "peaks={max:?} end={end} first={zero}"
    );
    Ok(())
}
