//! Kehribar. Oyun durumu bütünüyle bu pakete ait.
use luma_engine::game::{Commands, FrameInput, Game, Id, Object, Sound, Transform, World};

const STONES: [[f64; 2]; 5] = [
    [1.1, 0.],
    [2.65, -1.35],
    [0., -1.8],
    [-2.65, -0.75],
    [-1.95, 1.35],
];
const RADIUS: f64 = 0.46;

pub struct Amber {
    origin: [f64; 3],
    ball: Option<Id>,
    position: [f64; 2],
    stones: Vec<Id>,
    restart: Option<f64>,
}

impl Amber {
    pub fn new(distance: f64) -> Self {
        Self {
            origin: [distance * 0.6, 0., distance * (-0.8)],
            ball: None,
            position: [0.; 2],
            stones: Vec::with_capacity(STONES.len()),
            restart: None,
        }
    }
    fn at(&self, x: f64, y: f64, z: f64) -> [f64; 3] {
        [self.origin[0] + x, y, self.origin[2] + z]
    }
    fn place_stones(&mut self, scene: &mut Commands) {
        for [x, z] in STONES {
            let id = scene.spawn(
                Object::cube()
                    .at(self.at(x, 0.28, z))
                    .size([0.36, 0.56, 0.36])
                    .yaw(0.7)
                    .color([255, 182, 52])
                    .surface(0.72, 0.23),
            );
            self.stones.push(id);
        }
    }
}

impl Game for Amber {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        scene.spawn(
            Object::ground()
                .at(self.origin)
                .color([48, 88, 95])
                .surface(0.18, 0.34),
        );
        self.ball = Some(
            scene.spawn(
                Object::sphere()
                    .at(self.at(0., 0.36, 0.))
                    .size([0.72; 3])
                    .color([229, 73, 38])
                    .surface(0.32, 0.19),
            ),
        );
        scene.sun([-3.2, 3.5, 2.], 1.);
        scene.camera(self.at(0., 6.4, 8.6), self.at(0., 0., -0.2), 35.);
        self.place_stones(scene);
        // Taş kenar, pirinç şerit ve gölgeli revak.
        for side in [-1., 1.] {
            for (x, z, w, d) in [(side * 3.85, 0., 0.28, 6.), (0., side * 2.9, 7.5, 0.25)] {
                scene.spawn(
                    Object::cube()
                        .at(self.at(x, 0.12, z))
                        .size([w, 0.24, d])
                        .color([222, 199, 165]),
                );
                scene.spawn(
                    Object::cube()
                        .at(self.at(x, 0.14, z))
                        .size([w + 0.012, 0.025, d + 0.012])
                        .color([220, 157, 64])
                        .surface(0.81, 0.28),
                );
            }
        }
        for i in -4..=4 {
            scene.spawn(
                Object::cube()
                    .at(self.at(i as f64 * 1.45, 2.4, -4.2))
                    .size([0.38, 4.8, 0.58])
                    .color([211, 174, 133]),
            );
        }
        scene.spawn(
            Object::cube()
                .at(self.at(0., 4.9, -4.2))
                .size([13., 0.3, 1.1])
                .color([141, 68, 39]),
        );
        Ok(())
    }

    fn update(
        &mut self,
        input: FrameInput,
        world: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        if self.restart.is_some_and(|at| input.time >= at) {
            self.position = [0.; 2];
            self.place_stones(scene);
            self.restart = None;
        }
        for (i, limit) in [3.34, 2.4].into_iter().enumerate() {
            let travel = f64::from(input.movement[i]) * 3. * f64::from(input.dt);
            self.position[i] = (self.position[i] + travel).clamp(-limit, limit);
        }
        let [x, z] = self.position;
        let p = self.at(x, 0.36, z);
        let ball = self.ball.ok_or("Top kurulmadı")?;
        if world.position(ball) != Some(p) {
            scene.set(
                ball,
                Transform {
                    position: p,
                    size: [0.72; 3],
                    yaw: 0.,
                },
            );
        }
        // Tek bir sorgu geçişi. Önceki karenin nesneleri, yeni komutlardan etkilenmez.
        world.for_each(|id, q| {
            if (q[0] - p[0]).hypot(q[2] - p[2]) <= RADIUS
                && let Some(idx) = self.stones.iter().position(|&stone| stone == id)
            {
                self.stones.swap_remove(idx);
                scene.remove(id);
                scene.sound(Sound::new("amber.wav").follow(ball));
            }
        });
        if self.stones.is_empty() && self.restart.is_none() {
            self.restart = Some(input.time + 1.);
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
    distance: f64,
) -> Result<luma_engine::WebEngine, JsValue> {
    luma_engine::create_game(canvas, Amber::new(distance)).await
}
