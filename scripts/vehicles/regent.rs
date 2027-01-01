// Regent LX · 2001. The main scene owns all geometry, six hinges, audio and lamps.
mod hints;
use luma_engine::{
    game::{
        CameraLook, CameraSettings, Commands, Drive, FrameInput, Game, Telemetry, VehicleId, World,
    },
    ui::{Action, Anchor, Kind::*, Node},
};

const SHOTS: [&str; 6] = ["Alan", "Takip", "Kabin", "Ön", "Yan", "Arka"];

fn title(id: &str) -> &str {
    match id {
        "hood" => "Kaput",
        "trunk" => "Bagaj",
        "front-left" => "Sol ön",
        "front-right" => "Sağ ön",
        "rear-left" => "Sol arka",
        "rear-right" => "Sağ arka",
        _ => id,
    }
}

#[derive(Default)]
pub struct Island {
    sedan: Option<VehicleId>,
    panels: Vec<String>,
    drawer: bool,
    camera: usize,
    mount: [f64; 3],
    yaw: f64,
    rise: f64,
    scale: f64,
    optics: CameraSettings,
    redline: f64,
    last_shot: Option<usize>,
    last_speed: String,
    last_rpm: i32,
    last_temp: i32,
}

impl Island {
    fn set_all(&self, c: &mut Commands, car: VehicleId, opening: f32) {
        for key in &self.panels {
            c.panel(car, key, f64::from(opening));
            c.ui().value(format!("leaf-{key}"), opening);
        }
    }

    fn cut(&mut self, camera: usize) {
        self.camera = camera;
        self.yaw = 0.;
        self.rise = 0.;
        self.scale = 1.;
    }

    fn reset(&mut self, c: &mut Commands, car: VehicleId) {
        c.reset_vehicle(car, None);
        self.set_all(c, car, 0.);
        self.cut(1);
    }

    fn lens(&self, car: VehicleId, t: &Telemetry, c: &mut Commands) {
        if self.camera == 2 {
            let [a, b, z] = self.mount;
            c.vehicle_camera(
                car,
                [a, b + 0.302, z + 0.557],
                [
                    a + self.yaw.sin(),
                    b + 0.138 - self.rise * 0.25,
                    z + 0.557 - self.yaw.cos(),
                ],
                (65. * self.scale).clamp(41., 83.) as f32,
                self.optics,
            );
            return;
        }
        let chase = self.camera == 1;
        let offset = match self.camera {
            3 => 2.51,
            4 => std::f64::consts::FRAC_PI_2,
            5 => -0.42,
            _ => 0.,
        };
        let orbit = self.yaw + offset;
        let (d, h, aim, fov) = if chase {
            (
                7.37,
                1.97,
                [2.14 * orbit.sin(), 0.38, -2.14 * orbit.cos()],
                41. + (t.speed.abs() * 0.25).min(9.),
            )
        } else {
            (8.64, 1.18, [0., 0.19, 0.], 24.)
        };
        let distance = d * self.scale;
        let eye = [
            -distance * orbit.sin(),
            h + self.rise,
            distance * orbit.cos(),
        ];
        c.vehicle_camera_horizon(car, eye, aim, fov as f32, self.optics);
    }
}

impl Game for Island {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        let main = scene.load("main")?;
        self.sedan = Some(main.vehicle("regent")?);
        let spec = main.node("regent")?.vehicle.as_ref().ok_or("vehicle")?;
        self.panels = spec
            .panels
            .iter()
            .filter(|p| p.angle_deg != 0.)
            .map(|p| p.id.clone())
            .collect();
        self.redline = spec.engine.max_rpm;
        self.mount = spec
            .instruments
            .as_ref()
            .and_then(|i| i.steering_wheel.as_ref())
            .map_or([-0.392, 0.262, -0.541], |wheel| wheel.pivot);
        self.optics = CameraSettings {
            manual: true,
            look: CameraLook::Natural,
            exposure_ev: main
                .node("camera")?
                .camera
                .as_ref()
                .map_or(0., |lens| lens.exposure_ev),
            ..Default::default()
        }
        .with_style(main.node("camera")?.camera.as_ref().and_then(|c| c.style));
        self.cut(0);
        self.last_rpm = -1;
        scene.claim_movement();
        scene.ui().mount(
            Node::new("dashboard", Panel)
                .anchor(Anchor::BottomLeft)
                .width(280.)
                .padding(12.)
                .gap(3.)
                .children([
                    Node::new("title", Text).text("REGENT LX    /    2001"),
                    Node::new("speed", Heading).text("0 km/sa     D1"),
                    Node::new("rev", Progress).text("675 rpm"),
                    Node::new("drive", Text),
                ]),
        );
        scene.ui().mount(
            Node::new("actions", Panel)
                .anchor(Anchor::BottomRight)
                .width(338.)
                .padding(9.)
                .children([Node::new("toolbar", Row).gap(6.).children([
                    Node::new("camera", Button).width(102.).text("Kamera"),
                    Node::new("panels", Button).width(102.).text("Paneller"),
                    Node::new("reset", Button).width(102.).text("Sıfırla"),
                ])]),
        );
        let mut controls = vec![Node::new("head", Text).text("GÖVDE    /    AÇIKLIK")];
        controls.extend(
            self.panels
                .iter()
                .map(|key| Node::new(format!("leaf-{key}"), Slider).text(title(key))),
        );
        controls.push(Node::new("all", Row).gap(6.).children([
            Node::new("open", Button).width(110.).text("Tümünü aç"),
            Node::new("close", Button).width(86.).text("Kapat"),
        ]));
        scene.ui().mount(
            Node::new("body", Panel)
                .anchor(Anchor::TopRight)
                .width(222.)
                .padding(10.)
                .gap(4.)
                .hidden(true)
                .children(controls),
        );
        Ok(())
    }

    fn ui_action(&mut self, event: &Action, scene: &mut Commands) -> Result<(), String> {
        let car = self.sedan.ok_or("main")?;
        let id = event.id.as_str();
        if let Some(key) = id.strip_prefix("leaf-") {
            scene.panel(car, key, event.value.into());
            scene.ui().value(id, event.value);
            return Ok(());
        }
        match id {
            "panels" => {
                self.drawer = !self.drawer;
                scene.ui().hidden("body", !self.drawer);
            }
            "camera" => self.cut(self.camera % (SHOTS.len() - 1) + 1),
            "open" | "close" => self.set_all(scene, car, f32::from(id == "open")),
            "reset" => self.reset(scene, car),
            _ => (),
        }
        Ok(())
    }

    fn update(
        &mut self,
        frame: FrameInput,
        world: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        if frame.frame == 0 {
            hints::show(&frame, scene, false);
        }
        for id in ["reset", "camera"] {
            if frame.pressed(id) {
                self.ui_action(
                    &Action {
                        id: id.into(),
                        value: 1.,
                    },
                    scene,
                )?;
            }
        }
        let car = self.sedan.ok_or("main")?;
        let x = frame.value("steer");
        let y = -frame.value("throttle");
        let brake = frame.value("brake");
        scene.drive_vehicle(
            car,
            Drive {
                throttle: if brake > 0. { 0. } else { -f64::from(y) },
                steer: x.into(),
                brake: f64::from(brake),
                handbrake: f64::from(frame.held("handbrake")),
                ..Default::default()
            },
        );
        // Camera zero is the document's orbit. Do not consume its drag twice.
        if self.camera == 0 && (x != 0. || y != 0.) {
            self.camera = 1;
        }
        if self.camera != 0 {
            self.yaw += f64::from(frame.orbit[0]) / 320.;
            self.rise = (self.rise + 3. * f64::from(frame.orbit[1]) / 320.).clamp(-0.84, 4.2);
            self.scale = (self.scale * (0.001 * f64::from(frame.zoom)).exp()).clamp(0.53, 1.6);
        }
        let Some(t) = world.vehicle(car) else {
            return Ok(());
        };
        if t.position[1] < -8. {
            self.reset(scene, car);
            return Ok(());
        }
        if self.camera != 0 {
            self.lens(car, t, scene);
        }
        let gear = match t.gear {
            -1 => "R".to_owned(),
            0 => "N".to_owned(),
            g => format!("D{g}"),
        };
        let speed = (t.speed.abs() * 3.6).round();
        let kmh = match &t.damage {
            Some(d) if d.disabled => "Motor durdu · Sıfırla".to_owned(),
            Some(d) if d.hits > 0 => format!("{speed} km/sa     {gear}   %{:.0}", d.amount * 100.),
            _ => format!("{speed} km/sa     {gear}"),
        };
        let rpm = 10 * (t.rpm / 10.).round() as i32;
        if self.last_shot.replace(self.camera) != Some(self.camera) {
            scene
                .ui()
                .text("title", format!("REGENT LX    /    {}", SHOTS[self.camera]));
        }
        if kmh != self.last_speed {
            scene.ui().text("speed", &kmh);
            self.last_speed = kmh;
        }
        let temp = t
            .damage
            .as_ref()
            .and_then(|d| d.systems.as_ref())
            .map_or(0, |m| m.temperature_c.floor() as i32);
        if rpm != self.last_rpm || temp != self.last_temp {
            self.last_temp = temp;
            let heat = match temp {
                0 => String::new(),
                108.. => format!("   ·   Hararet {temp} °C"),
                _ => format!("   ·   {temp} °C"),
            };
            scene.ui().text("rev", format!("{rpm} rpm{heat}"));
            scene
                .ui()
                .value("rev", (f64::from(rpm) / self.redline).min(1.) as f32);
            self.last_rpm = rpm;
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
