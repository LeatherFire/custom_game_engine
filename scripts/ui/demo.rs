use luma_engine::{
    game::{Commands, FrameInput, Game, Id, Object, Transform, World},
    ui::{Action, Anchor, Kind::*, Node, Theme},
};

const ROUTES: [&str; 8] = [
    "Poyraz",
    "Gündoğusu",
    "Keşişleme",
    "Kıble",
    "Lodos",
    "Günbatısı",
    "Karayel",
    "Yıldız",
];
const STOPS: [[f64; 2]; 8] = [
    [-0.1, 0.7],
    [0.8, 1.2],
    [1.8, 0.4],
    [1.6, -0.9],
    [0.4, -1.1],
    [-0.4, -0.4],
    [-1.1, -0.9],
    [-1.9, 0.],
];
const START: [f64; 2] = [-1.5, 0.7];

#[derive(Default)]
pub struct Island {
    pieces: Option<(Id, Id, Id)>,
    position: [f64; 2],
    score: usize,
    route: usize,
    speed: f32,
    playing: bool,
    began: bool,
    options: bool,
}

fn button(id: impl Into<String>, text: &str) -> Node {
    Node::new(id, Button).text(text)
}

fn pier(scene: &mut Commands) {
    scene.sun([-3.2, 4., 2.4], 1.);
    scene.camera([0.32, 4.55, 7.5], [0.32, 0.76, 0.], 37.);
    scene.spawn(Object::ground().color([36, 88, 102]).surface(0.16, 0.33));
    scene.spawn(
        Object::cube()
            .at([0., 0.11, 0.])
            .size([5.6, 0.22, 3.92])
            .color([83, 61, 49]),
    );
    for i in 0..12 {
        let wood = if i % 2 == 1 {
            [214, 181, 134]
        } else {
            [222, 192, 146]
        };
        scene.spawn(
            Object::cube()
                .at([0., 0.265, (f64::from(i) - 5.5) * 0.32])
                .size([5.52, 0.09, 0.308])
                .color(wood),
        );
    }
    for x in [-2.71, 2.71] {
        for z in [-1.9, 1.9] {
            scene.spawn(
                Object::cube()
                    .at([x, 0.25, z])
                    .size([0.24, 0.5, 0.24])
                    .color([101, 69, 54]),
            );
            scene.spawn(
                Object::cube()
                    .at([x, 0.52, z])
                    .size([0.26, 0.04, 0.26])
                    .color([223, 174, 89])
                    .surface(0.76, 0.39),
            );
        }
    }
    scene.spawn(
        Object::model("assets/lamp.gltf")
            .at([-1.85, 0.31, -1.55])
            .size([0.074; 3]),
    );
}

fn cube(scene: &mut Commands) -> Id {
    scene.spawn(
        Object::cube()
            .size([0.33; 3])
            .color([255, 187, 50])
            .surface(0.68, 0.24),
    )
}

impl Island {
    fn target(&self) -> [f64; 2] {
        STOPS[(self.route + self.score.min(2) * 3) % STOPS.len()]
    }

    fn counter(&self) -> String {
        format!("Küpler   {} / 3", self.score)
    }

    fn route_name(&self) -> String {
        format!("Rota  ·  {}", ROUTES[self.route])
    }

    fn place(&self, scene: &mut Commands) {
        let (_, tile, coin) = self.pieces.unwrap();
        let [x, z] = self.target();
        scene.set(
            tile,
            Transform {
                position: [x, 0.328, z],
                size: [0.77, 0.035, 0.77],
                yaw: std::f32::consts::FRAC_PI_4,
            },
        );
        scene.set(
            coin,
            Transform {
                position: [x, 0.67, z],
                size: [0.33; 3],
                yaw: 0.55,
            },
        );
    }

    fn show_game(&mut self, scene: &mut Commands, run: bool) {
        self.playing = run;
        let mut ui = scene.ui();
        ui.pause(!run);
        ui.hidden("menu", run);
        ui.hidden("hud", !run);
        if !run {
            let won = self.score == 3;
            ui.text("title", if won { "Rota tamamlandı" } else { "Mola" });
            ui.text("play", if won { "Tekrar oyna" } else { "Devam et" });
        }
    }

    fn record(&mut self, scene: &mut Commands, n: usize) {
        self.score = n;
        let mut ui = scene.ui();
        ui.text("counter", self.counter());
        ui.value("progress", n as f32 / 3.);
    }
}

impl Game for Island {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        self.position = START;
        self.speed = 0.5;
        pier(scene);
        let ball = scene.spawn(
            Object::sphere()
                .at([START[0], 0.67, START[1]])
                .size([0.72; 3]),
        );
        let tile = scene.spawn(Object::cube().color([5, 127, 145]));
        self.pieces = Some((ball, tile, cube(scene)));
        self.place(scene);

        // Üç ekran bir kez kurulur. Eylemlerde yalnız farklılaşan alanlar yazılır.
        let mut ui = scene.ui();
        ui.mount(
            Node::new("menu", Panel)
                .width(352.)
                .gap(14.)
                .anchor(Anchor::BottomRight)
                .modal(true)
                .children([
                    Node::new("title", Heading).text("Fener Rotası"),
                    Node::new("task", Text).text("WASD ile küreyi sür, üç altın küpü topla."),
                    Node::new("routeName", Text).text(self.route_name()),
                    Node::new("buttons", Grid)
                        .columns(2)
                        .gap(10.)
                        .children([button("play", "Başla"), button("settings", "Ayarlar")]),
                ]),
        );
        ui.mount(
            Node::new("hud", Panel)
                .width(212.)
                .anchor(Anchor::TopRight)
                .padding(16.)
                .hidden(true)
                .children([
                    Node::new("counter", Heading).text(self.counter()),
                    Node::new("progress", Progress).text(ROUTES[self.route]),
                    button("pause", "Duraklat"),
                ]),
        );
        ui.mount(
            Node::new("options", Panel)
                .width(360.)
                .padding(20.)
                .modal(true)
                .hidden(true)
                .children([
                    Node::new("settingsTitle", Heading).text("Ayarlar"),
                    Node::new("light", Checkbox).text("Açık tema"),
                    Node::new("speed", Slider)
                        .text("Küre hızı")
                        .value(self.speed),
                    Node::new("chosen", Text).text(self.route_name()),
                    Node::new("routes", List).height(148.).children(
                        ROUTES
                            .iter()
                            .enumerate()
                            .map(|(i, name)| button(format!("route{i}"), name)),
                    ),
                    button("back", "Kapat"),
                ]),
        );
        ui.pause(true);
        Ok(())
    }

    fn ui_action(&mut self, event: &Action, scene: &mut Commands) -> Result<(), String> {
        let id = event.id.as_str();
        match id {
            "settings" | "back" | "$escape" if id != "$escape" || self.options => {
                self.options = id == "settings";
                scene.ui().hidden("options", !self.options);
            }
            "light" => {
                let mut ui = scene.ui();
                ui.value(id, event.value);
                ui.theme(if event.value == 1. {
                    Theme::Light
                } else {
                    Theme::Dark
                });
            }
            "speed" => {
                self.speed = event.value;
                scene.ui().value(id, self.speed);
            }
            "play" => {
                if self.score == 3 {
                    self.record(scene, 0);
                    self.position = START;
                    self.pieces.as_mut().unwrap().2 = cube(scene);
                    self.place(scene);
                }
                self.began = true;
                self.show_game(scene, true);
            }
            "pause" | "$escape" if self.began && self.score < 3 => {
                self.show_game(scene, !self.playing);
            }
            _ => {
                if let Some(route) = id
                    .strip_prefix("route")
                    .and_then(|s| s.parse::<usize>().ok())
                    && route < ROUTES.len()
                    && self.route != route
                {
                    self.route = route;
                    let mut ui = scene.ui();
                    ui.text("chosen", self.route_name());
                    ui.text("routeName", self.route_name());
                    ui.text("progress", ROUTES[route]);
                    if self.score < 3 {
                        self.place(scene);
                    }
                }
            }
        }
        Ok(())
    }

    fn update(
        &mut self,
        input: FrameInput,
        _world: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        let (ball, _, coin) = self.pieces.unwrap();
        let [dx, dz] = input
            .movement
            .map(|v| f64::from(v * input.dt) * (1.5 + f64::from(self.speed) * 3.));
        let x = (self.position[0] + dx).clamp(-2.33, 2.33);
        let z = (self.position[1] + dz).clamp(-1.04, 1.48);
        self.position = [x, z];
        scene.set(
            ball,
            Transform {
                position: [x, 0.67, z],
                size: [0.72; 3],
                yaw: 0.,
            },
        );
        let [tx, tz] = self.target();
        scene.set(
            coin,
            Transform {
                position: [tx, 0.67, tz],
                size: [0.33; 3],
                yaw: (input.time * 1.8 + 0.55) as f32,
            },
        );
        if (x - tx).hypot(z - tz) <= 0.43 {
            self.record(scene, self.score + 1);
            if self.score < 3 {
                self.place(scene);
            } else {
                scene.remove(coin);
                self.show_game(scene, false);
            }
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
) -> Result<luma_engine::WebEngine, wasm_bindgen::JsValue> {
    luma_engine::create_game(canvas, Island::default()).await
}
