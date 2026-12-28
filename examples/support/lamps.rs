//! An unchanged camera on two copies of the exact same chassis. Only the
//! first receives drive inputs. The second is a control for shared batches.
use super::support::{Capture, Result};
use luma_engine::game::{
    Body, CameraLook, CameraSettings, Commands, Drive, Light, Object, Vehicle, VehicleSpec,
};
use serde_json::json;
use std::{fs, path::Path};

pub fn record(
    target: &mut Capture,
    (width, height): (u32, u32),
    out: &Path,
    spec: VehicleSpec,
    id: &str,
    ride: f64,
) -> Result<()> {
    fs::create_dir_all(out)?;
    let mut c = Commands::default();
    c.spawn(
        Object::ground()
            .color([82, 90, 101])
            .surface(0.16, 0.27)
            .body(Body::Fixed),
    );
    c.spawn(
        Object::cube()
            .at([0., 4., -4.4])
            .size([26., 8., 0.25])
            .color([62, 68, 79]),
    );
    c.sun([-0.5, 0.83, -0.44], 0.055);
    for x in [-2.7, 2.7] {
        c.spawn_light(
            Light::spot()
                .at([x, 4., 1.])
                .color([180, 212, 255])
                .intensity(18.)
                .aim_at([x * 0.6, ride, 0.])
                .range(12.)
                .angle_deg(50.)
                .shadow(true),
        );
    }
    let dx = if ride > 0.72 { 1.54 } else { 1.36 };
    let car = c.vehicle(Vehicle::new(spec.clone()).at([-dx, ride, 0.]))?;
    let other = c.vehicle(Vehicle::new(spec).at([dx, ride, 0.]))?;
    c.camera_with(
        [0., ride + 0.59, 9.5],
        [0., ride + 0.02, 0.8],
        25.8,
        CameraSettings {
            manual: true,
            look: CameraLook::Natural,
            exposure_ev: -0.38,
            ..Default::default()
        },
    );
    target.engine.apply_commands(&mut c)?;
    let mut rest = Vec::new();
    let mut results = Vec::new();
    for (name, brake, gear) in [
        ("off", false, 1),
        ("brake", true, 1),
        ("reverse", false, -1),
        ("both", true, -1),
        ("reset", false, 1),
    ] {
        if name == "reset" {
            c.reset_vehicle(car, None);
        }
        c.drive_vehicle(
            car,
            Drive {
                gear: Some(gear),
                brake: f64::from(brake),
                handbrake: 1.,
                ..Default::default()
            },
        );
        target.engine.apply_commands(&mut c)?;
        // No cut or history flush between changes.
        for _ in 0..38 {
            target.tick(&[])?;
        }
        let world = target.engine.world();
        let t = world.vehicle(car).unwrap();
        assert!(t.speed.abs() < 0.01 && t.gear == gear && !t.shifting);
        assert_eq!(world.vehicle(other).unwrap().gear, 1);
        let buf = target.read()?;
        if name == "off" {
            rest = buf.clone();
        }
        let mut red = [0usize; 2];
        let mut white = [0usize; 2];
        for (i, (p, q)) in rest.chunks_exact(4).zip(buf.chunks_exact(4)).enumerate() {
            let y = i / width as usize;
            if y < height as usize / 4 || y > height as usize * 2 / 3 {
                continue;
            }
            let half = usize::from(i % width as usize >= width as usize / 2);
            let [r, g, b] = [0, 1, 2].map(|c| q[c] as i32 - p[c] as i32);
            if r > 25 && r > g + 14 && r > b + 14 {
                red[half] += 1
            }
            if r.min(g).min(b) > 45 && q[2] > 160 && q[0].abs_diff(q[2]) < 28 {
                white[half] += 1
            }
        }
        image::save_buffer(
            out.join(format!("{id}-lamps-{name}.png")),
            &buf,
            width,
            height,
            image::ColorType::Rgba8,
        )?;
        println!("{id} {name} {red:?} {white:?}");
        results.push(json!({"case":name,"gear":t.gear,"brake":brake,"red":red,"white":white}));
    }
    fs::write(
        out.join(format!("{id}-lamps.json")),
        serde_json::to_vec_pretty(&results)?,
    )?;
    Ok(())
}
