//! UI02 · İki oyunu gerçek Metal yüzeyi yerine okunabilen bir GPU hedefine çiz.
//! Giriş doğrudan oyuncudaki arayüz işlevlerine iletilir. Fiziksel klavye testi değildir.
#[cfg(target_os = "macos")]
#[path = "../scripts/ui/demo.rs"]
mod demo;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use luma_engine::{Player, script::Script};
    use serde_json::{Value, json};
    use std::{fs, path::PathBuf};
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Kanıt klasörü gerekiyor")?,
    );
    fs::create_dir_all(&out)?;
    struct Run {
        target: support::Capture,
        rust: Option<Player>,
        ts: Option<Script>,
        time: f32,
        bytes: Vec<usize>,
    }
    impl Run {
        fn step(&mut self, keys: u8) -> support::Result<()> {
            let e = &mut self.target.engine;
            let dt = if e.ui_paused() { 0. } else { 1. / 60. };
            let extra = [keys as f32, -1., -1., 0.];
            if let Some(player) = &mut self.rust {
                player.render(e, &self.target.view, [0.; 4], extra, dt)?;
            } else {
                let events = e.ui_events();
                let packet = self.ts.as_mut().unwrap().frame_with_ui(
                    dt,
                    self.time,
                    [0.; 4],
                    extra,
                    None,
                    events.as_deref(),
                )?;
                self.bytes.push(packet.len() * 4);
                e.render(&self.target.view, &packet, [0.; 4], dt)?;
            }
            if !e.ui_paused() {
                self.time += dt;
            }
            Ok(())
        }
        fn inventory(&self) -> Value {
            serde_json::from_str(&self.target.engine.diagnostic_inventory()).unwrap()
        }
        fn key(&mut self, key: &str) -> support::Result<()> {
            assert!(self.target.engine.ui_key(key, false), "{key}");
            self.step(0)
        }
        fn click(&mut self, id: &str) -> support::Result<()> {
            let data = self.inventory();
            let ui = &data["ui"];
            let row = ui["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["id"] == id)
                .unwrap();
            let b = &row["bounds"];
            let mid = |i: usize| (b[i].as_f64().unwrap() + b[i + 2].as_f64().unwrap() / 2.) as f32;
            for event in ["down", "up"] {
                assert!(self.target.engine.ui_pointer(event, mid(0), mid(1), 0.));
            }
            self.step(0)
        }
    }

    for lang in ["ts", "rust"] {
        let mut g = Run {
            target: support::Capture::new(960, 600)?,
            rust: (lang == "rust").then(|| Player::new(demo::Island::default())),
            ts: if lang == "ts" {
                Some(Script::new()?)
            } else {
                None
            },
            time: 0.,
            bytes: vec![],
        };
        let mut snaps = Value::Null;
        let mut shot = |g: &Run, name: &str| -> support::Result<()> {
            let scene = g.inventory();
            snaps[name] = scene["ui"].clone();
            image::save_buffer(
                out.join(format!("{lang}-metal-{name}.png")),
                &g.target.read()?,
                960,
                600,
                image::ColorType::Rgba8,
            )?;
            Ok(())
        };
        g.step(0)?;
        let before = g.inventory();
        assert_eq!(before["ui"]["focus"], "play");
        for _ in 0..12 {
            g.step(8)?;
        }
        assert_eq!(before, g.inventory());
        assert!(g.bytes.iter().skip(1).all(|&b| b == 0));
        shot(&g, "menu")?;
        g.key("Tab")?;
        assert_eq!(g.inventory()["ui"]["focus"], "settings");
        g.key("Enter")?;
        assert_eq!(g.inventory()["ui"]["focus"], "light");
        g.key("Space")?;
        assert_eq!(g.inventory()["ui"]["theme"], "light");
        g.key("Tab")?;
        g.key("ArrowRight")?;
        shot(&g, "options")?;
        for _ in 0..8 {
            g.key("Tab")?;
        }
        let last = g.inventory();
        assert_eq!(last["ui"]["focus"], "route7");
        assert!(
            last["ui"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["id"] == "route7")
        );
        g.key("Escape")?;
        assert_eq!(g.inventory()["ui"]["focus"], "settings");
        g.click("play")?;
        assert!(!g.target.engine.ui_paused());
        for _ in 0..27 {
            g.step(8)?;
        }
        let play = g.inventory();
        assert!(
            play["ui"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["id"] == "progress" && r["value"].as_f64().unwrap() > 0.3)
        );
        shot(&g, "play")?;
        g.click("pause")?;
        assert!(g.target.engine.ui_paused());
        let still = g.inventory();
        for _ in 0..12 {
            g.step(8)?;
        }
        assert_eq!(still, g.inventory());
        g.key("Escape")?;
        assert!(!g.target.engine.ui_paused());
        for scale in [1.5, 2.] {
            g.target.engine.ui_scale(scale);
            g.step(0)?;
            assert_eq!(g.inventory()["ui"]["scale"], scale);
            shot(&g, if scale == 1.5 { "zoom150" } else { "zoom200" })?;
        }
        let log = json!({"language":lang,"scale":[1,1.5,2],"frozenSteps":24,"time":g.time,
            "tsBytes":g.bytes,"screens":snaps,"finalFocus":g.inventory()["ui"]["focus"]});
        fs::write(
            out.join(format!("{lang}-metal.json")),
            serde_json::to_string_pretty(&log)? + "\n",
        )?;
        println!("{lang} · Menü, tema, kaydırma, oyun, mola, devam ve ölçek doğrulandı.");
    }
    Ok(())
}
