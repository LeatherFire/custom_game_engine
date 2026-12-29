//! Oyun girişleri kamerayı, sahne kurallarını ve çiziciyi paylaşır.
use crate::{
    Engine,
    game::{Commands, World},
};

/// Giriş verisi tek kare için geçerlidir. Dünya konumları metre, zaman saniye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameInput<'a> {
    pub frame: u64,
    pub time: f64,
    pub dt: f32,
    /// +X sağa, -Z ileri. Çapraz hareket normalize edilir.
    pub movement: [f32; 2],
    /// Physical pixel deltas accumulated for this frame, independent of dt.
    pub orbit: [f32; 2],
    /// Wheel travel in pixels. Positive zooms out.
    pub zoom: f32,
    pub axis: f32,
    /// Sol üst [0,0], sağ alt [1,1]. Görüş alanının dışında None.
    pub pointer: Option<[f32; 2]>,
    pub clicked: bool,
    pub dragging: bool,
    pub actions: crate::actions::Snapshot,
    bindings: Option<&'a crate::actions::Bindings>,
}

impl FrameInput<'_> {
    /// Effective Game.json bindings in project order. Unbound actions return an empty slice.
    pub fn bindings(&self, name: &str) -> &[crate::actions::Binding] {
        self.bindings
            .and_then(|map| map.get(name))
            .map_or(&[], Vec::as_slice)
    }
    pub fn value(&self, name: &str) -> f32 {
        self.actions.value(name)
    }
    pub fn held(&self, name: &str) -> bool {
        self.actions.held(name)
    }
    pub fn pressed(&self, name: &str) -> bool {
        self.actions.pressed(name)
    }
    pub fn released(&self, name: &str) -> bool {
        self.actions.released(name)
    }
    fn sample(
        frame: u64,
        time: f64,
        dt: f32,
        camera: [f32; 4],
        extra: [f32; 4],
    ) -> Result<Self, String> {
        let [keys, x, y, flags] = extra;
        if !(dt.is_finite()
            && dt >= 0.
            && camera.iter().chain(&extra).all(|v| v.is_finite())
            && (0.0..=15.).contains(&keys)
            && keys.fract() == 0.
            && (0.0..=3.).contains(&flags)
            && flags.fract() == 0.)
        {
            return Err("Geçersiz kare süresi veya oyun girdisi".into());
        }
        let bit = |n: u8| f32::from((keys as u8 >> n) & 1);
        let move_dir = glam::Vec2::new(bit(3) - bit(1), bit(2) - bit(0)).normalize_or_zero();
        Ok(Self {
            frame,
            time,
            dt,
            movement: move_dir.to_array(),
            orbit: [camera[0], camera[1]],
            zoom: camera[2],
            axis: camera[3],
            pointer: ((0.0..=1.).contains(&x) && (0.0..=1.).contains(&y)).then_some([x, y]),
            actions: Default::default(),
            bindings: None,
            clicked: flags as u8 & 1 != 0,
            dragging: flags as u8 & 2 != 0,
        })
    }
}

/// Rust oyununun durumu bu nesnede tutulur. İlk güncelleme ve kurulum
/// aynı toplu işleme girer. İlk sorgu boş bir dünya görür. Sonraki sorgular
/// bu oyunun son tamamlanmış karesini görür.
pub trait Game {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String>;
    /// Duraklatma sırasında da çalışır. Düğme ve seçim sonuçlarını oyun kabul eder.
    fn ui_action(
        &mut self,
        _action: &crate::ui::Action,
        _scene: &mut Commands,
    ) -> Result<(), String> {
        Ok(())
    }
    fn update(
        &mut self,
        _input: FrameInput,
        _world: World<'_>,
        _scene: &mut Commands,
    ) -> Result<(), String> {
        Ok(())
    }
}

/// Oyun başına bir yürütücü. Özel oynatıcılar için de aynı kare yolunu kullanır.
pub struct Player {
    game: Box<dyn Game>,
    started: bool,
    commands: Commands,
    frame: u64,
    time: f64,
}

impl Player {
    pub fn new(game: impl Game + 'static) -> Self {
        Self {
            game: Box::new(game),
            started: false,
            commands: Commands::default(),
            frame: 0,
            time: 0.,
        }
    }

    pub fn register_scene(&mut self, name: &str, text: &str) -> Result<(), String> {
        self.commands.register_scene(name, text)
    }

    /// Ölçüm ve özel ana döngüler için tek adım. Bir sonraki adımdan önce
    /// dönen tamponu Engine::apply_commands ile tüketin. Hata oyunu durdurur.
    pub fn prepare(
        &mut self,
        engine: &Engine,
        camera: [f32; 4],
        extra: [f32; 4],
        dt: f32,
    ) -> Result<&mut Commands, String> {
        let mut input = FrameInput::sample(self.frame, self.time, dt, camera, extra)?;
        input.actions = engine.input_actions();
        input.bindings = Some(&engine.actions.bindings);
        let actions = engine.ui.take_actions();
        self.step(engine.world(), input, &actions)
    }

    #[cfg(test)]
    fn prepare_step(
        &mut self,
        prior: World<'_>,
        input: FrameInput,
    ) -> Result<&mut Commands, String> {
        self.step(prior, input, &[])
    }

    fn step(
        &mut self,
        prior: World<'_>,
        input: FrameInput,
        actions: &[crate::ui::Action],
    ) -> Result<&mut Commands, String> {
        if !self.commands.is_empty() {
            return Err("Önceki oyun komutları uygulanmadı".into());
        }
        let empty;
        let world = if !self.started {
            self.commands.reset();
            self.game
                .start(&mut self.commands)
                .map_err(|e| format!("Oyun kurulumu · {e}"))?;
            // Sıfırlama henüz kuyrukta. Aynı motor önceki oyunun kimliklerini taşıyabilir.
            self.commands.setup_complete = true;
            self.started = true;
            empty = crate::scene::Scene::default();
            World(&empty)
        } else {
            for action in actions {
                if prior.0.ui.accepts_action(&action.id, &self.commands) {
                    self.game.ui_action(action, &mut self.commands)?;
                }
            }
            prior
        };
        if self.commands.ui_pause(world.0.ui.paused) {
            return Ok(&mut self.commands);
        }
        self.game
            .update(input, world, &mut self.commands)
            .map_err(|e| format!("Rust oyun karesi {} · {e}", self.frame))?;
        self.frame += 1;
        // TS oyuncusuyla aynı kural. Güncelleme içinde duraklatılan kare
        // işlendi, ama çizim ve benzetim zamanı o karede ilerlemedi.
        if !self.commands.ui_pause(world.0.ui.paused) {
            self.time += f64::from(input.dt);
        }
        Ok(&mut self.commands)
    }

    /// Kamera, tuşlar ve işaretçi dışında platformlar arası oyun paketi yok.
    pub fn render(
        &mut self,
        engine: &mut Engine,
        output: &wgpu::TextureView,
        camera: [f32; 4],
        extra: [f32; 4],
        dt: f32,
    ) -> Result<(), String> {
        let index = self.frame;
        let batch = self.prepare(engine, camera, extra, dt)?;
        engine
            .apply_commands(batch)
            .map_err(|e| format!("Rust sahne karesi {index} · {e}"))?;
        engine.render_applied(output, camera, dt)
    }
}

#[cfg(all(test, target_os = "macos", feature = "audio-check"))]
mod paused;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_view_borrows_the_validated_configuration_in_order() {
        let map = crate::actions::read(&serde_json::json!({"input":{
            "steer":[{"source":"KeyJ","scale":-1},{"source":"PadLeftX","deadZone":0.13}]
        }}))
        .unwrap();
        let mut input = FrameInput::sample(0, 0., 0.016, [0.; 4], [0.; 4]).unwrap();
        assert!(input.bindings("steer").is_empty());
        input.bindings = Some(&map);
        assert_eq!(input.bindings("steer"), map["steer"]);
        assert_eq!(input.bindings("steer")[0].dead_zone, 0.);
        assert_eq!(input.bindings("steer")[1].scale, 1.);
        assert!(input.bindings("absent").is_empty());
    }

    #[test]
    fn new_player_cannot_see_the_previous_game_on_the_same_engine() {
        use crate::{
            game::{Id, Object, Sound},
            scene::Scene,
        };

        struct NewGame(Option<Id>);
        impl Game for NewGame {
            fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
                self.0 = Some(scene.spawn(Object::sphere().at([2.; 3])));
                Ok(())
            }
            fn update(
                &mut self,
                input: FrameInput,
                world: World<'_>,
                _: &mut Commands,
            ) -> Result<(), String> {
                let id = self.0.unwrap();
                if input.frame == 0 {
                    assert!(world.is_empty());
                    assert_eq!(world.position(id), None);
                    world.for_each(|_, _| panic!("Previous game object"));
                } else {
                    assert_eq!(world.len(), 1);
                    assert_eq!(world.position(id), Some([2.; 3]));
                }
                assert_eq!(world.sound_events(), 0);
                assert_eq!(world.sound_count(), 0);
                Ok(())
            }
        }

        let mut scene = Scene::default();
        let mut old = Commands::default();
        let id = old.spawn(Object::cube().at([1.; 3]));
        old.sound(Sound::new("wings.wav").follow(id));
        scene.apply_commands(&mut old).unwrap();
        let mut player = Player::new(NewGame(None));
        let input = FrameInput::sample(0, 0., 0.016, [0.; 4], [0.; 4]).unwrap();
        let batch = player.prepare_step(World(&scene), input).unwrap();
        assert_eq!(World(&scene).sound_events(), 1);
        scene.apply_commands(batch).unwrap();
        player
            .prepare_step(World(&scene), FrameInput { frame: 1, ..input })
            .unwrap();
    }

    #[test]
    fn input_matches_ts() {
        for k in 0..16 {
            let sample =
                FrameInput::sample(0, 0., 0.016, [3., 2., 1., 0.], [k as f32, 0.2, 0.3, 3.])
                    .unwrap();
            let [x, y] = sample.movement;
            assert!((x * x + y * y) <= 1.000001);
            assert!(sample.clicked && sample.dragging);
            assert_eq!(sample.pointer, Some([0.2, 0.3]));
            if k == 9 {
                assert_eq!(x, -y);
                assert!(x > 0.7);
            }
            if k == 15 {
                assert_eq!([x, y], [0., 0.]);
            }
        }
        assert!(FrameInput::sample(0, 0., f32::NAN, [0.; 4], [0.; 4]).is_err());
        assert!(FrameInput::sample(0, 0., 0., [0.; 4], [16., 0., 0., 0.]).is_err());
    }
    #[test]
    fn typed_game_pause_skips_update_and_does_not_accumulate_time() {
        use crate::{
            scene::Scene,
            ui::{Action, Kind, Node},
        };
        struct Test;
        impl Game for Test {
            fn start(&mut self, c: &mut Commands) -> Result<(), String> {
                c.ui().mount(Node::new("play", Kind::Button));
                c.ui().mount(Node::new("stop", Kind::Button));
                c.ui().pause(true);
                Ok(())
            }
            fn ui_action(&mut self, a: &Action, c: &mut Commands) -> Result<(), String> {
                c.ui().pause(a.id != "play");
                Ok(())
            }
            fn update(
                &mut self,
                input: FrameInput,
                _: World<'_>,
                _: &mut Commands,
            ) -> Result<(), String> {
                assert_eq!(input.time, input.frame as f64 * 0.25);
                Ok(())
            }
        }
        let mut player = Player::new(Test);
        let mut scene = Scene::default();
        for (event, count) in [
            (None, 0),
            (None, 0),
            (Some("play"), 1),
            (Some("stop"), 1),
            (None, 1),
            (Some("play"), 2),
        ] {
            let actions = event.map(|id| Action {
                id: id.to_string(),
                value: 1.,
            });
            let input =
                FrameInput::sample(player.frame, player.time, 0.25, [0.; 4], [0.; 4]).unwrap();
            let cmds = player
                .step(World(&scene), input, actions.as_slice())
                .unwrap();
            scene.apply_commands(cmds).unwrap();
            assert_eq!(player.frame, count);
            assert_eq!(player.time, count as f64 * 0.25);
        }
    }

    #[test]
    fn stale_actions_cannot_cross_modals_or_reused_ids() {
        use crate::{
            scene::Scene,
            ui::{Action, Kind, Node, Patch},
        };
        use std::{cell::RefCell, rc::Rc};
        #[derive(Default)]
        struct Test(Rc<RefCell<Vec<String>>>);
        impl Game for Test {
            fn start(&mut self, c: &mut Commands) -> Result<(), String> {
                let button = |id| Node::new(id, Kind::Button);
                let mut ui = c.ui();
                ui.mount(Node::new("menü", Kind::Panel).modal(true).children([
                    button("ayarlar"),
                    button("oyna"),
                    button("sil"),
                    Node::new("liste", Kind::List).children([button("ses")]),
                    Node::new("kutu", Kind::Row).children([button("pasif")]),
                    Node::new("grup", Kind::Column).children([button("gizli")]),
                ]));
                ui.mount(
                    Node::new("pencere", Kind::Panel)
                        .modal(true)
                        .hidden(true)
                        .children([button("kapat")]),
                );
                Ok(())
            }
            fn ui_action(&mut self, a: &Action, c: &mut Commands) -> Result<(), String> {
                self.0.borrow_mut().push(a.id.clone());
                let mut ui = c.ui();
                match a.id.as_str() {
                    "ayarlar" => ui.hidden("pencere", false),
                    "kapat" => ui.hidden("pencere", true),
                    "sil" => {
                        ui.remove("liste");
                        ui.mount(Node::new("ses", Kind::Button));
                        ui.hidden("grup", true);
                        ui.set(
                            "kutu",
                            Patch {
                                disabled: Some(true),
                                ..Default::default()
                            },
                        );
                    }
                    "oyna" => ui.pause(true),
                    _ => {}
                }
                Ok(())
            }
        }

        let test = Test::default();
        let seen = test.0.clone();
        let mut player = Player::new(test);
        let mut scene = Scene::default();
        let mut step = |ids: &[&str]| {
            let input =
                FrameInput::sample(player.frame, player.time, 0.25, [0.; 4], [0.; 4]).unwrap();
            let actions: Vec<_> = ids
                .iter()
                .map(|id| Action {
                    id: (*id).into(),
                    value: 1.,
                })
                .collect();
            let cmds = player.step(World(&scene), input, &actions).unwrap();
            scene.apply_commands(cmds).unwrap();
        };
        step(&[]);
        step(&["ayarlar", "oyna", "$escape"]);
        step(&["oyna", "kapat", "$escape"]);
        step(&["sil", "ses", "pasif", "gizli", "oyna", "$escape"]);
        assert_eq!(
            seen.borrow().as_slice(),
            ["ayarlar", "kapat", "sil", "oyna"]
        );
    }

    #[test]
    fn pausing_inside_update_freezes_the_clock_immediately() {
        use crate::scene::Scene;
        struct Test;
        impl Game for Test {
            fn start(&mut self, _: &mut Commands) -> Result<(), String> {
                Ok(())
            }
            fn update(
                &mut self,
                _: FrameInput,
                _: World<'_>,
                commands: &mut Commands,
            ) -> Result<(), String> {
                commands.ui().pause(true);
                Ok(())
            }
        }
        let scene = Scene::default();
        let mut player = Player::new(Test);
        let input = FrameInput::sample(0, 0., 0.25, [0.; 4], [0.; 4]).unwrap();
        player.step(World(&scene), input, &[]).unwrap();
        assert_eq!(player.frame, 1);
        assert_eq!(player.time, 0.);
    }
}
