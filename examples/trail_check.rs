//! U05 · Paketlenmiş JS, varlıklar ve üretim oyuncusu. Yalnız giriş kaynağı,
//! yalıtılmış kayıt dizini, sessiz ana ses çıkışı ve okunabilir Metal hedefi deneye özgü.
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;
#[cfg(target_os = "macos")]
use {
    luma_engine::ProjectPlayer,
    serde_json::{Value, json},
    std::{
        fs,
        path::PathBuf,
        time::{Duration, Instant},
    },
    support::Result,
};

#[cfg(not(target_os = "macos"))]
fn main() {}
#[cfg(target_os = "macos")]
const W: u32 = 1280;
#[cfg(target_os = "macos")]
const H: u32 = 800;

#[cfg(target_os = "macos")]
struct Walk {
    target: support::Capture,
    player: ProjectPlayer,
    out: PathBuf,
    record: PathBuf,
    start: Instant,
    previous: Instant,
    frames: u32,
    active: f64,
    metres: f64,
    max_gap: f64,
    max_voices: usize,
    drops: u32,
    step_reads: u32,
    photos: bool,
    trace: Vec<Value>,
    pose: (f64, f64, f64, f64, bool),
}

#[cfg(target_os = "macos")]
impl Walk {
    fn step(&mut self, keys: u8, click: Option<[f32; 2]>) -> Result<()> {
        let e = &mut self.target.engine;
        // Cap the headless pace at the display's 60 Hz. Always measure wall time.
        let period = Duration::from_secs_f64(1. / 60.);
        if let Some(gap) = period.checked_sub(self.previous.elapsed()) {
            std::thread::sleep(gap);
        }
        let now = Instant::now();
        let delta = (now - self.previous).as_secs_f64();
        let dt = if e.ui_paused() {
            0.
        } else {
            delta.min(0.1) as f32
        };
        self.previous = now;
        if dt > 0. {
            self.max_gap = self.max_gap.max(delta * 1000.);
        }
        let [x, y] = click.unwrap_or([-1.; 2]);
        let extra = if e.ui_modal() {
            [0., -1., -1., 0.]
        } else {
            [keys as f32, x, y, u8::from(click.is_some()) as f32]
        };
        self.player
            .render(e, &self.target.view, [0.; 4], extra, dt)?;
        e.device.poll(wgpu::PollType::Wait)?;
        let before = self.pose.3;
        self.pose = serde_json::from_str(&e.character_frame().ok_or("Karakter bulunamadı")?)?;
        self.metres += (self.pose.3 - before).max(0.);
        self.frames += 1;
        if !e.ui_paused() {
            self.active += dt as f64;
            if !self.pose.4 && dt > 0. && self.pose.3 > 0. {
                self.drops += 1;
            }
            self.max_voices = self.max_voices.max(e.playing_sources());
        }
        Ok(())
    }
    fn wait(&mut self, n: u32) -> Result<()> {
        for _ in 0..n {
            self.step(0, None)?;
        }
        Ok(())
    }
    fn key(&mut self, code: &str) -> Result<()> {
        assert!(self.target.engine.ui_key(code, false), "{code}");
        self.wait(4)
    }
    fn shot(&mut self, part: &str) -> Result<()> {
        if self.photos {
            self.wait(4)?;
            image::save_buffer(
                self.out.join(format!("metal-{part}.png")),
                &self.target.read()?,
                W,
                H,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(())
    }
    fn ui(&self, id: &str) -> Value {
        let scene: Value =
            serde_json::from_str(&self.target.engine.diagnostic_inventory()).unwrap();
        assert!(
            !scene["objects"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.get("animationError").is_some())
        );
        scene["ui"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("UI: {id}"))
            .clone()
    }
    fn press(&mut self, id: &str) -> Result<()> {
        let b = &self.ui(id)["bounds"];
        let mid = |i: usize| (b[i].as_f64().unwrap() + b[i + 2].as_f64().unwrap() / 2.) as f32;
        for event in ["down", "up"] {
            assert!(self.target.engine.ui_pointer(event, mid(0), mid(1), 0.));
        }
        self.wait(4)
    }
    fn position(&self, key: u8) -> f64 {
        if key == 1 || key == 4 {
            self.pose.2
        } else {
            self.pose.0
        }
    }
    fn walk(&mut self, key: u8, target: f64) -> Result<()> {
        let limit = Instant::now() + Duration::from_secs(20);
        let dir = if key == 1 || key == 2 { -1. } else { 1. };
        while (self.position(key) - target) * dir < 0. {
            assert!(Instant::now() < limit, "{key} → {target}, {:?}", self.pose);
            self.step(key, None)?;
        }
        self.wait(10)?;
        assert!(
            (self.position(key) - target).abs() < 0.85 && self.pose.4,
            "{:?}",
            self.pose
        );
        Ok(())
    }
    fn sign(&mut self, name: &str) -> Result<()> {
        let side = if name == "Dalga" { -1. } else { 1. };
        let suffix = format!(":{name}");
        for y in [0.4, 0.35, 0.45, 0.3, 0.5, 0.55, 0.6, 0.65, 0.25, 0.7] {
            for i in 1..=16 {
                let x =
                    0.5 + side * (0.15 + if i % 2 == 1 { 1. } else { -1. } * (i / 2) as f32 * 0.02);
                if self
                    .target
                    .engine
                    .pick(x, y)
                    .is_some_and(|h| h.ends_with(&suffix))
                {
                    self.step(0, Some([x, y]))?;
                    return self.wait(5);
                }
            }
        }
        Err(format!("{name} seçilemedi · {:?}", self.pose).into())
    }
    fn count(&self) -> u32 {
        self.target
            .engine
            .diagnostic_sound_count()
            .checked_sub(2)
            .unwrap()
    }
    fn snapshot(&mut self, part: &str, stop: u8) -> Result<()> {
        let stored = if stop == 0 {
            assert!(!self.record.exists());
            None
        } else {
            let data = fs::read_to_string(&self.record)?;
            assert_eq!(
                serde_json::from_str::<Value>(&data)?,
                json!({"version":1,"stop":stop,"english":false})
            );
            Some(data)
        };
        let steps = self.count() + self.step_reads;
        self.trace.push(json!({"part":part,"size":[W,H],"frames":self.frames,"active":self.active,"wall":self.start.elapsed().as_secs_f64(),
            "metres":self.metres,"steps":steps,"drops":self.drops,"maxGapMs":self.max_gap,"maxVoices":self.max_voices,
            "pose":self.pose,"paused":self.target.engine.ui_paused(),"modal":self.target.engine.ui_modal(),"stored":stored}));
        fs::write(
            self.out.join("metal.json"),
            serde_json::to_string_pretty(&self.trace)? + "\n",
        )?;
        eprintln!(
            "Metal {part} · {:.2} m · {steps} adım · {:.1} s",
            self.metres, self.active
        );
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn main() -> Result<()> {
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Kanıt klasörü gerekiyor")?,
    );
    let seconds = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "0".into())
        .parse::<u32>()? as f64;
    fs::create_dir_all(&out)?;
    let root = out.canonicalize()?.join("isolated");
    fs::create_dir(&root)?;
    let player = ProjectPlayer::isolated(&root)?;
    let record = root
        .join("Luma")
        .join(fs::read_to_string("game-id.txt")?)
        .join("save.json");
    let mut target = support::Capture::new(W, H)?;
    target.engine.enable_audio_check();
    let mut g = Walk {
        target,
        player,
        out,
        record,
        start: Instant::now(),
        previous: Instant::now(),
        frames: 0,
        active: 0.,
        metres: 0.,
        max_gap: 0.,
        max_voices: 0,
        drops: 0,
        step_reads: 0,
        photos: true,
        trace: Vec::new(),
        pose: (0., 0., 0., 0., false),
    };
    g.wait(26)?;
    assert!(g.target.engine.ui_paused());
    assert!((g.pose.2 - 25.).abs() < 1e-6);
    g.shot("menu")?;
    g.key("Tab")?;
    g.key("Enter")?;
    assert_eq!(g.ui("title")["text"], "Shore Watch");
    g.shot("english")?;
    g.key("Enter")?;
    g.press("play")?;
    assert!(!g.target.engine.ui_paused());
    g.sign("Çam")?;
    assert_eq!(g.ui("note")["text"], "İşarete yaklaş");
    g.shot("far")?;
    g.key("Escape")?;
    assert!(g.target.engine.ui_paused());
    for _ in 0..8 {
        g.step(1, None)?;
    }
    assert_eq!(g.pose.3, 0.);
    g.shot("pause")?;
    g.key("Escape")?;
    let limit = Instant::now() + Duration::from_secs(9);
    while g.pose.2 < 27.2 {
        assert!(Instant::now() < limit, "{:?}", g.pose);
        g.step(4, None)?;
    }
    for _ in 0..15 {
        g.step(4, None)?;
    }
    let edge = (g.pose.3, g.count());
    for _ in 0..34 {
        g.step(4, None)?;
    }
    assert!(g.pose.2 < 28. && (g.pose.3 - edge.0).abs() < 0.003);
    assert_eq!(edge.1, g.count());
    g.shot("wall")?;
    g.walk(1, 25.12)?;
    g.snapshot("open", 0)?;
    let mut loaded_at = 0.;
    let pause_button = g.ui("pause")["bounds"].clone();
    loop {
        g.walk(1, 16.75)?;
        g.shot("pine")?;
        g.sign("Çam")?;
        if g.photos {
            assert_eq!(g.ui("pause")["bounds"], pause_button);
        }
        g.shot("checked")?;
        g.snapshot("pine", 1)?;
        if g.photos {
            g.step_reads = g.count();
            g.player = ProjectPlayer::isolated(&root)?;
            g.wait(20)?;
            assert!(g.target.engine.ui_paused());
            assert!((g.pose.2 - 17.).abs() < 1e-6);
            assert_eq!(g.pose.3, 0.);
            g.shot("load")?;
            g.key("Enter")?;
            g.snapshot("reload", 1)?;
            loaded_at = g.active;
        }
        g.walk(2, -7.8)?;
        g.walk(1, 4.65)?;
        g.shot("wave")?;
        g.sign("Dalga")?;
        if g.photos {
            assert_eq!(g.ui("pause")["bounds"], pause_button);
        }
        g.snapshot("wave", 2)?;
        g.walk(8, 1.8)?;
        g.walk(1, -4.1)?;
        g.shot("sun")?;
        g.sign("Güneş")?;
        assert!(g.target.engine.ui_modal());
        assert!(!g.target.engine.ui_paused());
        let start = g.active;
        let mut captured = false;
        while !g.target.engine.ui_paused() {
            assert!(g.active - start < 4.);
            if !captured && g.active - start > 1.2 {
                g.shot("salute")?;
                captured = true;
            }
            g.step(1, None)?;
        }
        assert_eq!(g.pose.3, 0.);
        assert_eq!(g.ui("title")["text"], "Nöbet tamam");
        g.shot("finish")?;
        g.snapshot("sun", 3)?;
        g.key("Enter")?;
        g.shot("confirm")?;
        if g.photos {
            g.key("Escape")?;
            assert!(g.record.is_file());
            g.key("Enter")?;
        }
        g.key("Tab")?;
        g.key("Enter")?;
        assert!(!g.target.engine.ui_paused());
        assert!((g.pose.2 - 25.).abs() < 1e-6);
        assert_eq!(g.pose.3, 0.);
        g.snapshot("reset", 0)?;
        g.photos = false;
        if g.active - loaded_at >= seconds {
            break;
        }
    }
    assert!(
        g.max_voices >= 3,
        "İki ortam sesi ve bir adım birlikte çalmadı"
    );
    assert!(g.count() > 20);
    g.photos = true;
    fs::write(&g.record, "{bad")?;
    g.player = ProjectPlayer::isolated(&root)?;
    g.wait(12)?;
    assert!(g.ui("notes")["text"].as_str().unwrap().contains("korundu"));
    g.shot("invalid")?;
    g.key("Enter")?;
    g.walk(1, 16.75)?;
    g.press("activate")?;
    assert!(g.ui("name")["text"].as_str().unwrap().starts_with("Dalga"));
    assert_eq!(fs::read_to_string(&g.record)?, "{bad");
    g.shot("protected")?;
    // Deliberately block the creation of the temporary sibling. Keep the old save.
    let previous = r#"{"version":1,"stop":2,"english":true}"#;
    fs::write(&g.record, previous)?;
    let tmp = g
        .record
        .with_file_name(format!(".save-{}.tmp", std::process::id()));
    fs::write(&tmp, "busy")?;
    g.player = ProjectPlayer::isolated(&root)?;
    g.wait(12)?;
    assert_eq!(g.ui("title")["text"], "Shore Watch");
    g.key("Enter")?;
    g.walk(8, 1.8)?;
    g.walk(1, -4.1)?;
    g.sign("Güneş")?;
    let stop = g.active;
    while !g.target.engine.ui_paused() {
        assert!(g.active - stop < 4.);
        g.wait(1)?;
    }
    assert_eq!(fs::read_to_string(&g.record)?, previous);
    assert_eq!(fs::read_to_string(&tmp)?, "busy");
    assert!(
        g.ui("notes")["text"]
            .as_str()
            .unwrap()
            .contains("Save failed")
    );
    g.shot("quota")?;
    Ok(())
}
