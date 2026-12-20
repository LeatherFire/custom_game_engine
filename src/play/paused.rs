//! Gerçek Metal çizimi ve sessiz CoreAudio çıkışı. Görünürlük değişimini
//! oyuncunun kullandığı pause_audio çağrılarıyla taklit eder.
use super::{Game, Player};
use crate::{
    Engine,
    game::{Animation, Body, Commands, Object, Sound},
    scene::{self, Playback, Shape},
    ui::{Action, Kind, Node},
};
use std::{
    thread,
    time::{Duration, Instant},
};
use wgpu::*;

struct Trial {
    paused: bool,
}

impl Game for Trial {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        scene.spawn(Object::ground().body(Body::Fixed));
        scene.spawn(Object::sphere().at([1., 3., 0.]).body(Body::Dynamic));
        let crane = scene.spawn(Object::model("assets/animation/crane.glb").at([-1., 1., 0.]));
        scene.animate(crane, Animation::new("Flight"));
        scene.sound(Sound::new("wings.wav").follow(crane).clip("Flight"));
        scene.sound(Sound::new("water.wav").looping(true));
        scene
            .ui()
            .mount(Node::new("toggle", Kind::Button).text("Duraklat"));
        Ok(())
    }

    fn ui_action(&mut self, action: &Action, scene: &mut Commands) -> Result<(), String> {
        assert_eq!(action.id, "$escape");
        self.paused = !self.paused;
        let mut ui = scene.ui();
        ui.pause(self.paused);
        ui.text("toggle", if self.paused { "Devam" } else { "Duraklat" });
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
struct Sample {
    updates: u64,
    time: f64,
    height: f64,
    phase: f64,
    eye: glam::Vec3,
}

fn sample(engine: &Engine, player: &Player) -> Sample {
    let scene = &engine.game;
    let height = scene
        .world
        .query::<&scene::Object>()
        .iter()
        .find(|(_, o)| o.shape == Shape::Sphere)
        .unwrap()
        .1
        .position
        .y;
    let phase = scene
        .world
        .query::<&Playback>()
        .iter()
        .next()
        .unwrap()
        .1
        .audio("Flight")
        .unwrap()
        .0;
    Sample {
        updates: player.frame,
        time: player.time,
        height,
        phase,
        eye: scene.camera.eye,
    }
}

// Aygıtın açılması, dosya okuma ve Kira'nın ses geçişleri eşzamansız.
// Hazırlık bekleyişinde oyun güncellemesi veya benzetim adımı ekleme.
fn wait_for_voices(engine: &mut Engine, view: &TextureView, count: usize) {
    let end = Instant::now() + Duration::from_secs(8);
    while engine.playing_sources() != count {
        assert!(
            Instant::now() < end,
            "CoreAudio · beklenen {count}, etkin {}",
            engine.playing_sources()
        );
        thread::sleep(Duration::from_millis(10));
        engine.render(view, &[], [0.; 4], 0.).unwrap();
        engine.device.poll(PollType::Wait).unwrap();
    }
}

#[test]
#[ignore = "Metal ve sessiz CoreAudio çıkışı gerekir"]
fn menu_visibility() {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let (width, height) = (320, 200);
    let mut engine = pollster::block_on(Engine::new(&instance, None, width, height)).unwrap();
    let target = engine.device.create_texture(&TextureDescriptor {
        label: Some("UI02 · Duraklatma"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        dimension: TextureDimension::D2,
        format: engine.format,
        mip_level_count: 1,
        sample_count: 1,
        view_formats: &[],
        usage: TextureUsages::RENDER_ATTACHMENT,
    });
    let view = target.create_view(&Default::default());
    engine.enable_audio_check();
    let mut player = Player::new(Trial { paused: false });
    let draw = |engine: &mut Engine, player: &mut Player, camera, dt| {
        player
            .render(engine, &view, camera, [0., -1., -1., 0.], dt)
            .unwrap();
        engine.device.poll(PollType::Wait).unwrap();
    };
    const DT: f32 = 1. / 60.;
    let orbit = [4., 0., 0., 0.];
    draw(&mut engine, &mut player, [0.; 4], DT);
    wait_for_voices(&mut engine, &view, 2);
    let first = sample(&engine, &player);
    draw(&mut engine, &mut player, orbit, DT);
    let live = sample(&engine, &player);
    assert!(live.height < first.height && live.phase > first.phase && live.eye != first.eye);
    assert!(engine.ui_key("Escape", false));
    draw(&mut engine, &mut player, orbit, DT);
    assert!(engine.ui_paused());
    wait_for_voices(&mut engine, &view, 0);
    assert_eq!(sample(&engine, &player), live);
    // Menü açıkken pencere gizlenip dönsün. Tek başına görünürlük değişimi
    // oyunu veya sesleri başlatmamalı. Girdi ve sıfırdan büyük dt kasıtlı.
    engine.pause_audio(true);
    thread::sleep(Duration::from_millis(60));
    engine.pause_audio(false);
    for _ in 0..12 {
        draw(&mut engine, &mut player, orbit, 0.1);
        assert_eq!(sample(&engine, &player), live);
        assert_eq!(engine.playing_sources(), 0);
    }
    assert!(engine.ui_key("Escape", false));
    draw(&mut engine, &mut player, [0.; 4], 0.);
    assert!(!engine.ui_paused());
    wait_for_voices(&mut engine, &view, 2);
    let resumed = sample(&engine, &player);
    assert_eq!(
        resumed,
        Sample {
            updates: live.updates + 1,
            ..live
        }
    );
    draw(&mut engine, &mut player, orbit, DT);
    let next = sample(&engine, &player);
    assert_eq!(next.time, resumed.time + f64::from(DT));
    assert!(next.height < resumed.height && next.phase > resumed.phase && next.eye != resumed.eye);
    eprintln!("UI02 · 12 duraklatılmış adım · etkin ses 2 → 0 → 0 → 2 · {resumed:?} → {next:?}");
}
