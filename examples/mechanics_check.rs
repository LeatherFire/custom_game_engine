//! R15. From a disposable Regent playground's Mac resources, with the mechanics
//! station copied to main before packaging. Reuse the same D1 for both games.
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
    use luma_engine::{Player, ProjectPlayer};
    use serde_json::{Value, json};
    use std::{fs, path::PathBuf};
    let mut args = std::env::args_os().skip(1);
    let lang = args.next().ok_or("ts | rust")?;
    let out = PathBuf::from(args.next().ok_or("Output directory")?);
    fs::create_dir(&out)?;
    #[cfg(feature = "physics-check")]
    if lang == "--cost" {
        return measure(&out);
    }
    let mut runs = Vec::new();
    for idle in [true, false] {
        let mut ts = if lang == "ts" {
            Some(ProjectPlayer::isolated(&out.join("private"))?)
        } else {
            assert_eq!(lang, "rust");
            None
        };
        let mut rust = Player::new(regent::Island::default());
        if ts.is_none() {
            rust.register_scene("main", &fs::read_to_string("scenes/main.luma.scene.json")?)?;
        }
        let mut target = support::Capture::new(1280, 720)?;
        target.engine.set_bindings(driver::bindings()?)?;
        target.engine.enable_offline_audio();
        let mut hit = None;
        let mut warning = None;
        let mut stop = None;
        let mut peak = 0_f64;
        let mut samples = Vec::new();
        let mut original = None;
        for tick in 1..=475 {
            let e = &mut target.engine;
            let gas = tick > 30 && tick <= if idle { 130 } else { 460 };
            driver::set(e, u8::from(gas), false);
            e.action_key("KeyR", tick == 461);
            let extra = [f32::from(gas), -1., -1., 0.];
            if let Some(game) = ts.as_mut() {
                game.render(e, &target.view, [0.; 4], extra, 1. / 30.)?;
            } else {
                rust.render(e, &target.view, [0.; 4], extra, 1. / 30.)?;
            }
            let feedback: Value =
                serde_json::from_str(&e.character_frame().ok_or("No telemetry")?)?;
            let d = &feedback["vehicles"]["1"]["damage"];
            let temp = d["systems"]["temperatureC"]
                .as_f64()
                .ok_or("No cooling system")?;
            if tick == 30 {
                original = Some(d.clone());
            }
            if tick == 475 {
                assert_eq!(Some(d), original.as_ref());
            }
            if tick <= 460 {
                if d["hits"] == 1 {
                    hit.get_or_insert(tick);
                }
                if temp >= 108. {
                    warning.get_or_insert(tick);
                }
                if d["disabled"] == true {
                    stop.get_or_insert(tick);
                }
                if tick >= 130 {
                    assert_eq!(d["hits"], 1);
                }
                assert_eq!(d["exploded"], false);
                peak = peak.max(temp);
            }
            if matches!(tick, 30 | 130 | 280 | 460 | 475) {
                samples.push(json!({"tick":tick,"damage":d}));
            }
            if tick == 280 && !idle {
                image::save_buffer(
                    out.join("hot.png"),
                    &target.read()?,
                    1280,
                    720,
                    image::ColorType::Rgba8,
                )?;
            }
        }
        let hit = hit.ok_or("Missing impact")?;
        assert!((111..=130).contains(&hit));
        if idle {
            assert!(peak < 108. && stop.is_none() && warning.is_none());
        } else {
            assert!(warning.is_some_and(|t| t > hit && t < 280));
            assert!(stop.is_some_and(|t| t > 280 && t <= 460));
            assert_eq!(samples[3]["damage"]["systems"]["power"], 0.);
        }
        runs.push(json!({"idle":idle,"hz":30,"hit":hit,"warning":warning,"stop":stop,"peak":peak,"samples":samples}));
    }
    assert_eq!(runs[0]["samples"][1], runs[1]["samples"][1]);
    fs::write(out.join("runs.json"), serde_json::to_string_pretty(&runs)?)?;
    Ok(())
}

// Use the existing input replay. The interval between two input callbacks
// includes four fixed steps plus command dispatch and a small telemetry copy.
// Scene load, JSON output, file I/O, rendering and GPU waits are outside it.
#[cfg(all(target_os = "macos", feature = "physics-check"))]
fn measure(out: &std::path::Path) -> support::Result<()> {
    use luma_engine::{vehicle::Drive, vehicle_trial};
    use serde_json::{Value, json};
    use std::{fs, time::Instant};
    let mut rows = vec![];
    for station in ["mechanics", "multi"] {
        let enabled = fs::read_to_string(format!("scenes/{station}.luma.scene.json"))?;
        let mut config: Value = serde_json::from_str(&enabled)?;
        let spec = config["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["id"] == "regent")
            .unwrap();
        assert!(
            spec["vehicle"]["damage"]
                .as_object_mut()
                .unwrap()
                .remove("mechanics")
                .is_some()
        );
        let disabled = serde_json::to_string(&config)?;
        for round in 0..14 {
            for active in [round % 2 == 0, round % 2 != 0] {
                let mut intervals = Vec::with_capacity(460);
                let mut last = None;
                let mut hits = 0;
                vehicle_trial(
                    if active { &enabled } else { &disabled },
                    "regent",
                    120,
                    461,
                    |frame, t| {
                        let now = Instant::now();
                        if let Some(start) = last {
                            intervals.push(now.duration_since(start).as_nanos() as u64);
                        }
                        let d = t.damage.as_ref().unwrap();
                        assert_eq!(d.systems.is_some(), active);
                        hits = d.hits;
                        last = Some(now);
                        Drive {
                            throttle: f64::from(
                                station == "mechanics" && (30..130).contains(&frame),
                            ),
                            ..Default::default()
                        }
                    },
                )?;
                assert_eq!(hits, u32::from(station == "mechanics"));
                if round < 2 {
                    continue;
                }
                intervals.sort_unstable();
                rows.push(json!({"station":station,"round":round-1,"active":active,"count":intervals.len(),
                "sumNs":intervals.iter().sum::<u64>(),"p95Ns":intervals[436],"maxNs":intervals[459]}));
            }
        }
    }
    fs::write(out.join("cpu.json"), serde_json::to_string_pretty(&rows)?)?;
    Ok(())
}
