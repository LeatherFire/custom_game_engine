//! Oyun girişleri kamerayı, sahne kurallarını ve çiziciyi paylaşır.
use crate::{
    Engine,
    game::{Commands, World},
};

/// Giriş verisi tek kare için geçerlidir. Dünya konumları metre, zaman saniye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameInput {
    pub frame: u64,
    pub time: f64,
    pub dt: f32,
    /// +X sağa, -Z ileri. Çapraz hareket normalize edilir.
    pub movement: [f32; 2],
    pub orbit: [f32; 2],
    pub zoom: f32,
    pub axis: f32,
    /// Sol üst [0,0], sağ alt [1,1]. Görüş alanının dışında None.
    pub pointer: Option<[f32; 2]>,
    pub clicked: bool,
    pub dragging: bool,
}

impl FrameInput {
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
    commands: Commands,
    frame: u64,
    time: f64,
}

impl Player {
    pub fn new(game: impl Game + 'static) -> Self {
        Self {
            game: Box::new(game),
            commands: Commands::default(),
            frame: 0,
            time: 0.,
        }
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
        let input = FrameInput::sample(self.frame, self.time, dt, camera, extra)?;
        self.prepare_step(engine.world(), input)
    }

    fn prepare_step(
        &mut self,
        prior: World<'_>,
        input: FrameInput,
    ) -> Result<&mut Commands, String> {
        if !self.commands.is_empty() {
            return Err("Önceki oyun komutları uygulanmadı".into());
        }
        let empty;
        let world = if self.frame == 0 {
            self.commands.reset();
            self.game
                .start(&mut self.commands)
                .map_err(|e| format!("Oyun kurulumu · {e}"))?;
            // Sıfırlama henüz kuyrukta. Aynı motor önceki oyunun kimliklerini taşıyabilir.
            empty = crate::scene::Scene::default();
            World(&empty)
        } else {
            prior
        };
        self.game
            .update(input, world, &mut self.commands)
            .map_err(|e| format!("Rust oyun karesi {} · {e}", self.frame))?;
        self.frame += 1;
        self.time += f64::from(input.dt);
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
