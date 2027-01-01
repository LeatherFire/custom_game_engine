mod hints;
use luma_engine::{
    game::{
        CameraLook, CameraSettings, Commands, Drive, FrameInput, Game, Telemetry, VehicleId, Wheel,
        World,
    },
    ui::{Action, Anchor, Kind::*, Node},
};

const NAMES: [&str; 2] = ["Vela GT", "Kora 4×4"];
const VIEWS: [&str; 6] = ["Grid", "Takip", "Kaput", "Yukarıdan", "Teker", "Dış çekim"];

#[derive(Default)]
pub struct Island {
    cars: Option<[VehicleId; 2]>,
    parking: Option<VehicleId>,
    size: [[f64; 3]; 2],
    wheel: [Wheel; 2],
    last_view: Option<(usize, u8)>,
    limits: [i8; 2],
    redline: [f64; 2],
    optics: CameraSettings,
    last_rpm: i32,
    last_temp: i32,
    gears: [i8; 2],
    pick: usize,
    camera: u8,
    yaw: f64,
    height: f64,
    distance: f64,
    last: String,
}

impl Island {
    fn center_view(&mut self) {
        self.yaw = 0.;
        self.height = 1.86;
        self.distance = 6.85;
    }
    fn view(&self, car: VehicleId, t: &Telemetry, c: &mut Commands) {
        let [_, height, length] = self.size[self.pick];
        let angle = self.yaw + if self.camera == 5 { 2.46 } else { 0. };
        let (dx, dz) = (angle.sin(), -angle.cos());
        let (d, h, look, fov) = match self.camera {
            2 => (
                -length * 0.24,
                height * 0.78,
                22.,
                (65. * self.distance / 6.85).clamp(41., 83.) as f32,
            ),
            3 => (
                10.3 * self.distance / 6.85,
                13.7 + 3. * (self.height - 1.86),
                2.35,
                48.,
            ),
            4 => (self.distance, self.height, 0., 38.),
            5 => (self.distance * length / 3.83, self.height - 0.64, 0., 23.5),
            _ => (
                self.distance,
                self.height,
                2.35,
                42. + (t.speed.abs() as f32 * 0.237).min(10.),
            ),
        };
        let (eye, aim) = if self.camera == 4 {
            // The wheel moves relative to this fixed camera mount.
            let w = &self.wheel[self.pick];
            let [a, b, q] = w.center;
            let side = if a < 0. { -1. } else { 1. };
            let end = if q < 0. { -1. } else { 1. };
            let open = w.drop > w.radius * 0.4;
            let azimuth = self.yaw + if open { 0.118 } else { 1.104 };
            let range = d / 6.85 * w.radius * 4.51;
            (
                [
                    a + side * range * azimuth.sin(),
                    b + w.radius * (0.37 + (h - 1.86) * 0.85),
                    q + end * range * azimuth.cos(),
                ],
                [
                    a + if open { -side * 0.76 * w.radius } else { 0. },
                    b + 0.31 * w.radius,
                    q,
                ],
            )
        } else if self.camera == 2 {
            (
                [0., h, d],
                [
                    look * self.yaw.sin(),
                    h - look * (0.06 + (self.height - 1.86) * 0.25),
                    d - look * self.yaw.cos(),
                ],
            )
        } else {
            (
                [-d * dx, h, -d * dz],
                [
                    look * dx,
                    if self.camera == 5 { 0.05 } else { 0.42 },
                    look * dz,
                ],
            )
        };
        if matches!(self.camera, 2 | 4) {
            c.vehicle_camera(car, eye, aim, fov, self.optics);
        } else {
            c.vehicle_camera_horizon(car, eye, aim, fov, self.optics);
        }
    }
}
impl Game for Island {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        let level = scene.load("main")?;
        self.cars = Some([level.vehicle("coupe")?, level.vehicle("kora")?]);
        for (i, id) in ["coupe", "kora"].iter().enumerate() {
            let spec = level.node(id)?.vehicle.as_ref().ok_or("vehicle")?;
            let t = &spec.transmission;
            self.size[i] = spec.size;
            self.wheel[i] = spec.wheels.last().ok_or("wheel")?.clone();
            self.redline[i] = spec.engine.max_rpm;
            self.limits[i] = if t.automatic { 0 } else { t.ratios.len() as i8 };
            self.gears[i] = 1;
        }
        scene.claim_movement();
        self.center_view();
        self.last_rpm = -1;
        let lens = level.node("camera")?.camera.clone().unwrap_or_default();
        self.optics = CameraSettings {
            manual: true,
            look: if lens.natural {
                CameraLook::Natural
            } else {
                CameraLook::Standard
            },
            exposure_ev: lens.exposure_ev,
            ..Default::default()
        }
        .with_style(lens.style);
        scene.ui().mount(
            Node::new("dash", Panel)
                .anchor(Anchor::BottomLeft)
                .width(280.)
                .gap(3.)
                .padding(11.)
                .children([
                    Node::new("name", Text).text(NAMES[0]),
                    Node::new("speed", Heading).text("0 km/h    D1"),
                    Node::new("tach", Progress).text("970 rpm"),
                    Node::new("road", Text),
                ]),
        );
        scene.ui().mount(
            Node::new("actions", Panel)
                .anchor(Anchor::BottomRight)
                .width(338.)
                .padding(9.)
                .children([Node::new("buttons", Row).gap(6.).children([
                    Node::new("change", Button).width(102.).text("Araç"),
                    Node::new("camera", Button).width(102.).text("Kamera"),
                    Node::new("reset", Button).width(102.).text("Sıfırla"),
                ])]),
        );
        scene.ui().mount(
            Node::new("manual", Panel)
                .anchor(Anchor::TopRight)
                .width(222.)
                .padding(9.)
                .hidden(self.limits[self.pick] == 0)
                .children([Node::new("shifts", Row).gap(6.).children([
                    Node::new("down", Button).width(96.).text("-  Vites"),
                    Node::new("up", Button).width(96.).text("+  Vites"),
                ])]),
        );
        Ok(())
    }
    fn ui_action(&mut self, event: &Action, scene: &mut Commands) -> Result<(), String> {
        let car = self.cars.ok_or("main")?[self.pick];
        match event.id.as_str() {
            "up" | "down" => {
                let delta = if event.id == "up" { 1 } else { -1 };
                self.gears[self.pick] =
                    (self.gears[self.pick] + delta).clamp(-1, self.limits[self.pick]);
                return Ok(());
            }
            "change" => {
                self.parking = Some(car);
                scene.drive_vehicle(
                    car,
                    Drive {
                        brake: 1.,
                        handbrake: 1.,
                        ..Default::default()
                    },
                );
                self.pick = 1 - self.pick;
                self.last_rpm = -1;
                scene.ui().hidden("manual", self.limits[self.pick] == 0);
                self.camera = 1;
            }
            "reset" => {
                self.gears[self.pick] = 1;
                scene.reset_vehicle(car, None);
                self.camera = 1;
            }
            "camera" => self.camera = self.camera % 5 + 1,
            _ => return Ok(()),
        }
        self.center_view();
        Ok(())
    }
    fn update(
        &mut self,
        frame: FrameInput,
        world: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        if frame.frame == 0 {
            hints::show(&frame, scene, true);
        }
        for id in ["change", "up", "down", "reset", "camera"] {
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
        let car = self.cars.ok_or("main")?[self.pick];
        if let Some(parked) = self.parking
            && parked != car
            && world.vehicle(parked).is_some_and(|t| t.speed.abs() < 0.1)
        {
            scene.drive_vehicle(
                parked,
                Drive {
                    handbrake: 1.,
                    gear: Some(0),
                    ..Default::default()
                },
            );
            self.parking = None;
        }
        let x = frame.value("steer");
        let y = -frame.value("throttle");
        let manual = self.limits[self.pick] != 0;
        let brake = frame.value("brake").max(if manual { y } else { 0. });
        scene.drive_vehicle(
            car,
            Drive {
                throttle: if brake > 0. { 0. } else { -f64::from(y) },
                steer: f64::from(x),
                brake: f64::from(brake),
                handbrake: f64::from(frame.held("handbrake")),
                gear: manual.then_some(self.gears[self.pick]),
                ..Default::default()
            },
        );
        if x != 0. || y != 0. {
            self.camera = self.camera.max(1);
        }
        if self.camera != 0 {
            self.yaw += f64::from(frame.orbit[0]) / 320.;
            self.height = (self.height + 3. * f64::from(frame.orbit[1]) / 320.).clamp(1., 6.);
            self.distance =
                (self.distance * (0.001 * f64::from(frame.zoom)).exp()).clamp(4.15, 14.);
        }
        let Some(t) = world.vehicle(car) else {
            return Ok(());
        };
        if t.position[1] < -8. {
            scene.reset_vehicle(car, None);
            self.camera = 1;
            self.center_view();
            return Ok(());
        }
        if self.camera != 0 {
            self.view(car, t, scene);
        }
        let view = (self.pick, self.camera);
        if self.last_view.replace(view) != Some(view) {
            scene.ui().text(
                "name",
                format!(
                    "{}    /    {}",
                    NAMES[self.pick], VIEWS[self.camera as usize]
                ),
            );
        }
        let gear = match t.gear {
            -1 => "R".to_owned(),
            0 => "N".to_owned(),
            g if manual => format!("M{g}"),
            g => format!("D{g}"),
        };
        let status = if t.wheels.iter().any(|w| w.abs) {
            "ABS"
        } else if t.wheels.iter().any(|w| w.traction_control) {
            "TC"
        } else if t.wheels.iter().all(|w| !w.contact) {
            "HAVA"
        } else {
            ""
        };
        let kmh = (t.speed.abs() * 3.6).round();
        let next = match &t.damage {
            Some(d) if d.disabled => "Motor durdu · Sıfırla".to_owned(),
            Some(d) if d.hits > 0 => format!("{kmh} km/h    {gear}   %{:.0}", d.amount * 100.),
            _ => format!("{kmh} km/h    {gear}   {status}"),
        };
        let rpm = (t.rpm / 10.).round() as i32 * 10;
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
            scene.ui().text("tach", format!("{rpm} rpm{heat}"));
            scene.ui().value(
                "tach",
                (f64::from(rpm) / self.redline[self.pick]).min(1.) as f32,
            );
            self.last_rpm = rpm;
        }
        if next != self.last {
            scene.ui().text("speed", &next);
            self.last = next;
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
