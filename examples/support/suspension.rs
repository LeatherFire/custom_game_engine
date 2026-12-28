//! Read the same vehicle state as a game. The camera rides the sprung body,
//! not the hub. At dt=1/120 the displayed interpolation starts at the state
//! that was just read, not the next step. Write one render for every step.
use super::{
    reel,
    support::{Capture, Result},
};
use glam::{DQuat, DVec3};
use luma_engine::game::{CameraLook, CameraSettings, Commands, Drive, VehicleId, VehicleSpec};
use serde_json::json;
use std::{fs, io::Write, path::Path};

pub fn record(
    target: &mut Capture,
    car: VehicleId,
    out: &Path,
    spec: &VehicleSpec,
    exposure: f32,
) -> Result<()> {
    let index = 3;
    let wheel = spec.wheels.get(index).ok_or("Missing rear wheel")?;
    let spring = wheel
        .links
        .iter()
        .find(|link| link.model.ends_with("-spring.glb"))
        .ok_or("Missing spring mounts")?;
    let fixed = DVec3::from_array(spring.chassis);
    let hub = DVec3::from_array(wheel.center);
    let foot = DVec3::from_array(spring.hub);
    let mut samples = Vec::new();
    let mut radius_error = 0_f64;
    let mut writer = reel::encoder(&out.join("travel.mp4"))?;
    let mut pipe = writer.stdin.take().ok_or("encoder")?;
    let result = (|| -> Result<()> {
        for tick in 0..1800 {
            let world = target.engine.world();
            let t = world.vehicle(car).ok_or("No vehicle")?;
            let z = t.position[2];
            let w = &t.wheels[index];
            let close = z < -76.;
            let capture = z < -90.;
            if capture {
                let arm = if spring.steer {
                    DQuat::from_rotation_y(-w.steer) * foot
                } else {
                    foot
                };
                let length = fixed.distance(hub + arm + w.compression * DVec3::Y);
                let contacts = t.wheels.iter().filter(|w| w.contact).count();
                if w.contact {
                    let center = DVec3::from_array(w.center);
                    let expected =
                        DVec3::from_array(w.point) + DVec3::from_array(w.normal) * wheel.radius;
                    radius_error = radius_error.max(center.distance(expected));
                }
                samples.push(json!({
                  "zMm":(z*1000.).round() as i32,
                  "speedCms":(t.speed*100.).round() as i32,
                  "travelMm":(w.compression*1000.).round() as i32,
                  "damperMm":(length*1000.).round() as i32,
                  "loadN":w.load.round() as i32,
                  "contact":w.contact,
                  "contacts":contacts
                }));
            }
            let mut cmd = Commands::default();
            cmd.drive_vehicle(
                car,
                Drive {
                    throttle: if tick > 12 && z > -185. { 1. } else { 0. },
                    brake: if tick <= 12 || z <= -185. { 1. } else { 0. },
                    ..Default::default()
                },
            );
            cmd.vehicle_camera(
                car,
                (hub + DVec3::new(0.083, 0.295, 2.157)).to_array(),
                (hub + DVec3::new(-0.384, 0.043, 0.074)).to_array(),
                39.3,
                CameraSettings {
                    manual: true,
                    look: CameraLook::Natural,
                    exposure_ev: exposure,
                    ..Default::default()
                },
            );
            target.engine.apply_commands(&mut cmd)?;
            target.engine.render(
                &target.view,
                &[],
                [0.; 4],
                if close { 1. / 120. } else { 1. / 15. },
            )?;
            if capture {
                pipe.write_all(&target.read()?)?;
                if samples.len() == 600 {
                    break;
                }
            }
        }
        Ok(())
    })();
    drop(pipe);
    let status = writer.wait()?;
    result?;
    if !status.success() || samples.len() != 600 {
        return Err("Incomplete suspension run".into());
    }
    if radius_error > 1e-5 {
        return Err(format!("Wheel and patch are out of sync by {radius_error} m").into());
    }
    let data = json!({
        "schema":1, "vehicle":"kora", "physicsHz":120, "playbackHz":30, "wheel":index+1,
        "maxContactErrorM":radius_error, "samples":samples
    });
    fs::write(
        out.join("travel.json"),
        serde_json::to_string(&data)? + "\n",
    )?;
    println!("{} frames · 120 Hz → 30 Hz", samples.len());
    Ok(())
}
