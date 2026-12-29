//! Reproduce a changing presentation rate, full acceleration and a brake hold.
//! GPU timestamps and readbacks are for diagnosis, never reported as live FPS.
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
    use serde_json::{Value, json};
    use std::{env, fs, path::PathBuf};
    const W: u32 = 1280;
    const H: u32 = 720;
    let out = PathBuf::from(env::args_os().nth(1).ok_or("Output directory")?);
    fs::create_dir(&out)?;
    let plain = env::args().any(|s| s == "--plain");
    let mut player = if plain {
        luma_engine::Player::new(strip::Fixed::default())
    } else {
        luma_engine::Player::new(demo::Island::default())
    };
    let mut doc = fs::read_to_string("scenes/main.luma.scene.json")?;
    if plain {
        let mut data: Value = serde_json::from_str(&doc)?;
        let grid = data["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["id"] == "grid")
            .ok_or("checker")?;
        grid["mesh"] = json!("box");
        grid["transform"]["scale"] = json!([512.0, 0.25, 512.0]);
        grid["body"] = json!({});
        grid["material"] = json!({"color":"#808080","roughness":0.92});
        doc = data.to_string();
    }
    player.register_scene("main", &doc)?;
    let mut capture = support::Capture::new(W, H)?;
    capture.engine.enable_offline_audio();
    capture.engine.set_bindings(driver::bindings()?)?;
    capture.engine.set_gpu_profiling(true);
    capture.engine.set_gpu_profile_detail(true);
    let mut trace = Vec::new();
    for frame in 0..360 {
        let dt = [
            1. / 60.,
            1. / 60.,
            1. / 24.,
            1. / 20.,
            1. / 90.,
            1. / 30.,
            1. / 16.,
            1. / 30.,
        ][frame % 8];
        let gas = (8..184).contains(&frame);
        let brake = (184..300).contains(&frame);
        let e = &mut capture.engine;
        driver::set(e, u8::from(gas), brake);
        player.render(
            e,
            &capture.view,
            [0., 0., 0., if brake { -dt } else { 0. }],
            [if gas { 1. } else { 0. }, -1., -1., 0.],
            dt,
        )?;
        e.finish_gpu_profile()?;
        if frame == 165 || frame == 350 {
            if let Some(report) = e.gpu_profile() {
                println!(
                    "frame {} mean window {:.2} ms over {} samples",
                    frame, report.span_ms, report.frames
                );
                for row in &report.rows {
                    println!("{} {:.3} {:.3}", row.label, row.mean_ms, row.window_ms);
                }
            }
            e.set_gpu_profiling(false);
        }
        let id = e.editor_vehicle(1).ok_or("No chassis")?;
        let speed = e.world().vehicle(id).unwrap().speed;
        if speed.abs() < 0.05 && brake && !e.gpu_profiling() && frame > 200 {
            e.set_gpu_profiling(true);
        }
        let data: Value = serde_json::from_str(&e.diagnostic_inventory())?;
        let mut row = json!({"frame":frame,"dt":dt,"speed":speed,"input":[gas,brake],"camera":data["camera"],
            "gi":e.gi_work(),"reflection":e.reflection_work(),"lod":e.static_lod_work()});
        if frame >= 20 {
            let pixels = capture.read()?;
            if matches!(
                frame,
                24 | 99
                    | 149
                    | 183
                    | 187
                    | 198
                    | 212
                    | 224
                    | 236
                    | 248
                    | 264
                    | 297
                    | 305
                    | 320
                    | 350
            ) {
                image::save_buffer(
                    out.join(format!("f{frame}.png")),
                    &pixels,
                    W,
                    H,
                    image::ColorType::Rgba8,
                )?;
            }
            // Record only a small strip across the back of the chassis and
            // nearby ground. This keeps per-frame temporal analysis repeatable.
            let strip: Vec<u8> = pixels
                .chunks_exact(W as usize * 4)
                .skip(326)
                .take(265)
                .flat_map(|r| r[(422 * 4)..(858 * 4)].iter().copied())
                .collect();
            if plain && frame >= 110 {
                let region: Vec<u8> = pixels
                    .chunks_exact(W as usize * 4)
                    .skip(474)
                    .take(232)
                    .flat_map(|r| r[424 * 4..950 * 4].chunks_exact(4).map(|c| c[1]))
                    .collect();
                fs::write(out.join(format!("green{frame}.bin")), region)?;
            }
            if !plain && frame >= 145 {
                image::save_buffer(
                    out.join(format!("crop{frame}.png")),
                    &strip,
                    436,
                    265,
                    image::ColorType::Rgba8,
                )?;
            }
            let sample = |x: usize, y: usize| {
                let mut sum = [0u32; 3];
                for j in y..y + 12 {
                    for i in x..x + 12 {
                        for c in 0..3 {
                            sum[c] += u32::from(pixels[(j * W as usize + i) * 4 + c]);
                        }
                    }
                }
                sum.map(|n| n / 144)
            };
            row["patches"] = json!([
                sample(596, 389),
                sample(635, 399),
                sample(607, 436),
                sample(652, 455),
                sample(653, 508),
                sample(682, 542)
            ]);
        }
        trace.push(row);
    }
    fs::write(out.join("trace.json"), serde_json::to_string(&trace)?)?;
    Ok(())
}

// Fixed optics and a plain box matching the original floor height remove
// checker crossings and acceleration zoom from the shadow measurement.
// The real suspension, drive, lights, exposure, GI and TAA stay on.
#[cfg(target_os = "macos")]
mod strip {
    use luma_engine::game::{
        CameraLook, CameraSettings, Commands, Drive, FrameInput, Game, VehicleId, World,
    };
    #[derive(Default)]
    pub struct Fixed(pub Option<VehicleId>);
    impl Game for Fixed {
        fn start(&mut self, c: &mut Commands) -> Result<(), String> {
            let id = c.load("main")?.vehicle("regent")?;
            self.0 = Some(id);
            c.claim_movement();
            c.vehicle_camera_horizon(
                id,
                [0., 1.97, 7.37],
                [0., 0.38, -2.14],
                44.,
                CameraSettings {
                    manual: true,
                    look: CameraLook::Natural,
                    exposure_ev: -0.14,
                    ..Default::default()
                },
            );
            Ok(())
        }
        fn update(
            &mut self,
            input: FrameInput,
            _world: World<'_>,
            c: &mut Commands,
        ) -> Result<(), String> {
            c.drive_vehicle(
                self.0.unwrap(),
                Drive {
                    throttle: f64::from(input.value("throttle")),
                    brake: f64::from(input.value("brake")),
                    ..Default::default()
                },
            );
            Ok(())
        }
    }
}
