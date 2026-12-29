use luma_engine::game::{
    CameraLook, CameraSettings, Commands, Drive, FrameInput, Game, VehicleId, World,
};

#[derive(Default)]
pub struct Island {
    car: Option<VehicleId>,
    lens: CameraSettings,
    shot: u8,
    yaw: f64,
    rise: f64,
    zoom: f64,
}

impl Game for Island {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        let block = scene.load("main")?;
        self.car = Some(block.vehicle("vela")?);
        let c = block.node("camera")?.camera.clone().unwrap_or_default();
        self.lens = CameraSettings {
            manual: true,
            exposure_ev: c.exposure_ev,
            look: if c.natural {
                CameraLook::Natural
            } else {
                CameraLook::Standard
            },
            ..Default::default()
        }
        .with_style(c.style);
        Ok(())
    }

    fn update(
        &mut self,
        input: FrameInput,
        _: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        let car = self.car.ok_or("vela")?;
        if input.pressed("reset") {
            scene.reset_vehicle(car, None);
        }
        let throttle = input.value("throttle");
        let steer = input.value("steer");
        let brake = input.value("brake");
        scene.drive_vehicle(
            car,
            Drive {
                throttle: if brake > 0. { 0. } else { throttle.into() },
                steer: steer.into(),
                brake: brake.into(),
                handbrake: f64::from(input.held("handbrake")),
                ..Default::default()
            },
        );
        if input.pressed("camera") {
            self.shot = if self.shot == 1 { 2 } else { 1 };
        }
        if input.pressed("camera") || input.pressed("reset") {
            self.yaw = 0.;
            self.rise = 0.;
            self.zoom = 0.;
        }
        if self.shot == 0 && (throttle != 0. || steer != 0.) {
            self.shot = 1;
        }
        if self.shot != 0 {
            let (eye, target, fov) = if self.shot == 1 {
                ([0., 1.92, 7.23], [0., 0.36, -1.7], 44.)
            } else {
                ([-3.27, 0.96, -6.56], [0., 0.36, 0.], 32.)
            };
            self.yaw += f64::from(input.orbit[0]) / 320.;
            self.rise = (self.rise + 3. * f64::from(input.orbit[1]) / 320.).clamp(-0.56, 3.4);
            self.zoom =
                (self.zoom + 0.001 * f64::from(input.zoom)).clamp(0.6_f64.ln(), 1.5_f64.ln());
            let scale = self.zoom.exp();
            let (s, c) = self.yaw.sin_cos();
            let turn = |[x, y, z]: [f64; 3]| [x * c - z * s, y, x * s + z * c];
            let position = turn([eye[0] * scale, eye[1] + self.rise, eye[2] * scale]);
            scene.vehicle_camera_horizon(car, position, turn(target), fov, self.lens);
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
