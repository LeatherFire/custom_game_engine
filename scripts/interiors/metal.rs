//! Same packaged assets, camera and UI events at a fixed timestep.
//! Built only by the room test. The two game packages keep diagnostics off.
#[allow(dead_code)]
mod support;

use luma_engine::{Player, ProjectPlayer};
use serde_json::{Value, json};
use std::{fs, path::Path};
use support::{Capture, Result};

const W: u32 = 768;
const H: u32 = 512;
const N: usize = 32;

fn button<'a>(data: &'a Value, id: &str) -> &'a Value {
    data["ui"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|widget| widget["id"] == id)
        .unwrap_or_else(|| panic!("missing button {id}"))
}

fn click(target: &mut Capture, id: &str) -> Result<()> {
    let data: Value = serde_json::from_str(&target.engine.diagnostic_inventory())?;
    let b = &button(&data, id)["bounds"];
    let center = |i: usize| (b[i].as_f64().unwrap() + b[i + 2].as_f64().unwrap() / 2.) as f32;
    for event in ["down", "up"] {
        target.engine.ui_pointer(event, center(0), center(1), 0.);
    }
    Ok(())
}

fn summary(target: &Capture) -> Result<Value> {
    let data: Value = serde_json::from_str(&target.engine.diagnostic_inventory())?;
    let lights = data["lights"].as_array().map_or(&[][..], Vec::as_slice);
    let sum = |field: &str| {
        lights
            .iter()
            .map(|l| l[field].as_u64().unwrap())
            .sum::<u64>()
    };
    Ok(json!({
        "objects":data["objects"].as_array().unwrap().len(),
        "lights":lights.len(),
        "active":lights.iter().filter(|l| l["active"] == true).count(),
        "owners":lights.iter().filter(|l| l["shadowFaces"].as_u64().unwrap()>0).count(),
        "faces":sum("shadowFaces"),
        "updated":sum("shadowFacesUpdated"),
        "enabled":button(&data,"shadow")["enabled"],
        "room":button(&data,"room")["text"],
    }))
}

fn tour(out: &Path, lang: &str) -> Result<Vec<Value>> {
    let mut target = Capture::new(W, H)?;
    let mut js = if lang == "ts" {
        Some(ProjectPlayer::isolated(&out.join("isolated"))?)
    } else {
        None
    };
    let mut game = (lang == "rust").then(|| Player::new(island::Island::default()));
    let mut step = |target: &mut Capture| -> Result<()> {
        let camera = [0.; 4];
        let input = [0., -1., -1., 0.];
        let dt = 1. / 60.;
        if let Some(player) = &mut js {
            player.render(&mut target.engine, &target.view, camera, input, dt)?;
        } else if let Some(player) = &mut game {
            player.render(&mut target.engine, &target.view, camera, input, dt)?;
        }
        Ok(())
    };
    let mut results = Vec::new();
    for (name, action) in [
        ("first", ""),
        ("english", "lang"),
        ("turned", "shadow"),
        ("evening", "other"),
        ("plain", "shadow"),
        ("shadows", "shadow"),
        ("detail", "angle"),
        ("dark", "light"),
        ("disabled", "shadow"),
        ("relit", "light"),
        ("return", "other"),
        ("wide", "reset"),
    ] {
        if !action.is_empty() {
            click(&mut target, action)?;
        }
        step(&mut target)?;
        let first = summary(&target)?;
        for _ in 1..N {
            step(&mut target)?;
        }
        let last = summary(&target)?;
        let pixels = target.read()?;
        image::save_buffer(
            out.join(format!("{lang}-{name}.png")),
            &pixels,
            W,
            H,
            image::ColorType::Rgba8,
        )?;
        println!("{lang} {name} {last}");
        results.push(json!({"name":name,"first":first,"last":last}));
    }
    // Do not give the renderer settling time between these switches.
    // Old lamps must disappear before the next frame's atlas allocation.
    for i in 0..12 {
        click(&mut target, "other")?;
        step(&mut target)?;
        let state = summary(&target)?;
        let night = i % 2 == 0;
        assert_eq!(state["objects"], if night { 24 } else { 40 });
        assert_eq!(state["lights"], if night { 18 } else { 0 });
        assert_eq!(state["faces"], if night { 16 } else { 0 });
    }
    target.read()?;
    Ok(results)
}

fn main() -> Result<()> {
    let dir = std::env::args_os()
        .nth(1)
        .ok_or("expected output directory")?;
    let out = Path::new(&dir);
    fs::create_dir_all(out)?;
    let ts = tour(out, "ts")?;
    let rust = tour(out, "rust")?;
    assert_eq!(ts, rust);
    fs::write(
        out.join("states.json"),
        serde_json::to_string_pretty(&ts)? + "\n",
    )?;
    Ok(())
}
