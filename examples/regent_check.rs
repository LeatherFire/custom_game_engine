//! Exercise both game entry points, using the files inside each signed bundle.
//! Read the same transforms that the native inspector shows. Movie output is
//! optional and never changes the fixed input sequence or the sound clock.
#[cfg(target_os = "macos")]
#[path = "support/clip.rs"]
mod clip;
#[cfg(target_os = "macos")]
#[path = "../scripts/vehicles/regent.rs"]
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
    use glam::{DQuat, DVec3, EulerRot};
    use luma_engine::{
        Player, ProjectPlayer,
        document::Document,
        editor_scene::{Pose, Snapshot},
    };
    use serde_json::json;
    use std::{collections::BTreeSet, fs, path::PathBuf};
    const STEPS: usize = 820;
    const DT: f32 = 1. / 30.;
    let mut args = std::env::args().skip(1);
    let lang = args.next().ok_or("ts | rust")?;
    let out = PathBuf::from(args.next().ok_or("Output directory")?);
    let mut clip = clip::Clip::new(&out, args.next().as_deref() == Some("--movie"), false)?;
    let scene = fs::read_to_string("scenes/main.luma.scene.json")?;
    let doc: Document = serde_json::from_str(&scene)?;
    let spec = doc
        .nodes
        .iter()
        .find(|n| n.id == "regent")
        .and_then(|n| n.vehicle.as_ref())
        .unwrap();
    let cluster = spec.instruments.as_ref().unwrap();
    let steering = cluster.steering_wheel.as_ref().unwrap();
    let needle = cluster.speedometer.as_ref().unwrap();
    let strip = cluster.selector.as_ref().unwrap();
    let mut native = Player::new(demo::Island::default());
    let mut js = match lang.as_str() {
        "ts" => Some(ProjectPlayer::isolated(&out.join("private"))?),
        "rust" => {
            native.register_scene("main", &scene)?;
            None
        }
        _ => return Err("ts | rust".into()),
    };
    let mut target = support::Capture::new(1280, 720)?;
    target.engine.set_bindings(driver::bindings()?)?;
    target.engine.enable_offline_audio();
    let mut snap = Snapshot::default();
    let mut positions = Vec::new();
    let mut gears = BTreeSet::new();
    let mut seen_abs = false;
    let mut needle_error = 0_f64;
    let mut seat_frames = 0;
    let mut seat_error = 0_f64;
    let mut aim_error = 0_f64;
    let mut top_speed = 0_f64;
    let mut turn = 0_f64;
    let mut strokes = Vec::new();
    let mut last = 0.;
    let rot = |p: Pose| {
        let [x, y, z] = p.rotation.map(|d| f64::from(d).to_radians());
        DQuat::from_euler(EulerRot::YXZ, y, x, z)
    };
    let angle = |a: DQuat, b: DQuat| a.angle_between(b).abs().to_degrees();
    let joint = |axis: [f64; 3], deg: f64| {
        DQuat::from_axis_angle(DVec3::from_array(axis).normalize(), deg.to_radians())
    };
    for frame in 0..STEPS {
        let e = &mut target.engine;
        if let Some(id) = match frame {
            33 | 164 => Some("panels"),
            45 => Some("leaf-hood"),
            78 => Some("open"),
            126 => Some("close"),
            179 | 224 | 305 | 447 | 492 | 541 | 653 | 760 | 783 => Some("camera"),
            270 => Some("reset"),
            _ => None,
        } {
            clip::click(e, id)?;
        }
        let keys = match frame {
            207..=257 => 4,
            365..=367 | 374..=376 => 9,
            368..=373 => 3,
            287..=604 => 1,
            _ => 0,
        };
        let brake = (605..753).contains(&frame);
        if frame == 605 {
            assert!(!e.ui_key("ArrowLeft", false));
        }
        let yaw = match frame {
            448..=490 => -0.005,
            493..=538 => -0.003,
            542..=596 => 0.006,
            784..=819 => -0.008,
            _ => 0.,
        };
        let camera = [yaw * 320., 0., 0., if brake { -DT } else { 0. }];
        let extra = [keys as f32, -1., -1., 0.];
        driver::set(e, keys as u8, brake);
        if let Some(ref mut player) = js {
            player.render(e, &target.view, camera, extra, DT)?;
        } else {
            native.render(e, &target.view, camera, extra, DT)?;
        }
        clip.sound(e, frame)?;
        let id = e.editor_vehicle(1).expect("single D1 vehicle");
        let world = e.world();
        let t = world.vehicle(id).unwrap();
        gears.insert(t.gear);
        seen_abs |= t.wheels.iter().any(|w| w.abs);
        let speed = t.speed * 3.6;
        top_speed = top_speed.max(speed);
        last = speed;
        snap.sync(e);
        let object = |path: &str| {
            snap.objects
                .iter()
                .find(|o| o.path.as_deref() == Some(path))
                .unwrap()
                .pose()
        };
        let chassis = object(spec.chassis.as_deref().unwrap());
        let body = rot(chassis);
        // The eye must match the interpolated body, not the newer telemetry.
        // Skip transitions and cover reverse, acceleration, steering and rest.
        if (230..265).contains(&frame) || (312..444).contains(&frame) || (765..782).contains(&frame)
        {
            let lens = e.editor_viewpoint();
            let local = |p: [f64; 3]| {
                body.inverse() * (DVec3::from_array(p) - DVec3::from_array(chassis.position))
            };
            let eye = DVec3::from_array(steering.pivot) + DVec3::new(0., 0.302, 0.557);
            let target = eye + DVec3::new(0., -0.164, -1.);
            seat_error = seat_error.max(local(lens.eye).distance(eye));
            aim_error = aim_error.max(local(lens.target).distance(target));
            seat_frames += 1;
        }
        let local = |path: &str| body.inverse() * rot(object(path));
        let mph = t.speed.abs() / cluster.full_scale_mps;
        let expected = joint(needle.axis, needle.angle_deg * mph.min(1.));
        let err = angle(local(&needle.model), expected);
        needle_error = needle_error.max(err);
        let hand = angle(local(&steering.model), DQuat::IDENTITY);
        turn = turn.max(hand);
        let marker = body.inverse()
            * (DVec3::from_array(object(&strip.model).position)
                - DVec3::from_array(chassis.position));
        let place = match t.gear {
            -1 => strip.reverse,
            0 => strip.neutral,
            _ => strip.drive,
        };
        assert!(
            (marker - DVec3::from_array(place)).length() < 0.00002,
            "selector {frame}"
        );
        if [26, 74, 121, 160, 285, 605].contains(&frame) {
            let mut values = vec![];
            for p in spec.panels.iter().filter(|p| p.angle_deg != 0.) {
                let value = match (frame, p.id.as_str()) {
                    (74, "hood") => 0.5,
                    (121, _) => 1.,
                    _ => 0.,
                };
                let actual = local(&p.model);
                let delta = angle(actual, joint(p.axis, p.angle_deg * value));
                assert!(delta < 0.25, "panel {frame} {} error {delta}", p.id);
                if let Some(sash) = &p.upper_model {
                    assert!(angle(local(sash), actual) < 0.01);
                }
                values.push(json!([p.id, angle(actual, DQuat::IDENTITY)]));
            }
            assert_eq!(values.len(), 6);
            strokes.push(json!({"frame":frame,"degrees":values}));
        }
        if frame % 15 == 0 || [73, 248, 367, 374].contains(&frame) {
            positions.push(json!([
                frame, t.position, speed, t.gear, t.rpm, hand, err, marker.x
            ]));
        }
        let (gear, rpm) = (t.gear, t.rpm);
        let shot = match frame {
            29 => Some("start"),
            74 => Some("half"),
            121 => Some("open"),
            160 => Some("shut"),
            196 => Some("coast"),
            221 => Some("reverse"),
            248 => Some("driver-r"),
            338 => Some("driver"),
            367 => Some("turn"),
            443 => Some("speed"),
            485 => Some("front"),
            534 => Some("side"),
            595 => Some("back"),
            634 => Some("brake"),
            747 => Some("stop"),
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
                println!(
                    "{lang} {frame} {name}  v {speed:.1} km/h  gear {}  rpm {:.0}  steering {hand:.1}°  dial error {err:.3}°",
                    gear, rpm
                );
            }
        }
    }
    clip.finish(&out, &lang, "regent.mp4")?;
    let log = json!({"frames":STEPS,"stepHz":30,"language":lang,"peakKmh":top_speed,"finalKmh":last,
        "abs":seen_abs,"gears":gears,"maxSteeringDeg":turn,"needleErrorDeg":needle_error,
        "seatFrames":seat_frames,"seatErrorMetres":seat_error,"aimErrorMetres":aim_error,
        "strokes":strokes,"samples":positions});
    assert!(
        seat_frames == 184 && seat_error < 0.00002 && aim_error < 0.00002,
        "seat {seat_error}, target {aim_error}"
    );
    fs::write(
        out.join(format!("{lang}-metal.json")),
        serde_json::to_vec_pretty(&log)?,
    )?;
    assert!(
        seen_abs
            && top_speed > 100.
            && last.abs() < 0.25
            && turn > 22.
            && needle_error < 0.7
            && gears.contains(&-1)
            && gears.contains(&2),
        "Peak {top_speed}, stopped {last}, steering {turn}, ABS {seen_abs}, dial {needle_error}, gears {gears:?}"
    );
    Ok(())
}
