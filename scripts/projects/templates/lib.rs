use luma_engine::game::{Commands, FrameInput, Game, Id, Object, Transform, World};

#[derive(Default)]
pub struct Island {
    pieces: Option<(Id, Id)>,
    x: f64,
    z: f64,
}

// WASD ile bakır küreyi mavi karenin üzerine götür.
impl Game for Island {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        scene.sun([-3., 4., 2.], 1.);
        scene.camera([0., 4.4, 7.6], [0., 0.6, 0.], 36.);
        scene.spawn(Object::ground().color([82, 107, 112]));
        scene.spawn(Object::cube().at([0., 0.08, 0.]).size([5., 0.16, 4.]));
        scene.spawn(
            Object::cube()
                .at([1.4, 0.17, -0.8])
                .size([1., 0.02, 1.])
                .color([23, 113, 136]),
        );
        let beacon = scene.spawn(Object::cube().size([0.42; 3]).color([19, 126, 153]));
        let ball = scene.spawn(Object::sphere().size([0.72; 3]));
        self.pieces = Some((ball, beacon));
        self.x = -1.4;
        self.z = 0.7;
        Ok(())
    }

    fn update(
        &mut self,
        input: FrameInput,
        _world: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        let (ball, beacon) = self.pieces.ok_or("Sahne hazır değil")?;
        let [dx, dz] = input.movement.map(|v| f64::from(v * input.dt) * 3.);
        self.x = (self.x + dx).clamp(-2.14, 2.14);
        self.z = (self.z + dz).clamp(-1.64, 1.64);
        let active = (self.x - 1.4).abs() < 0.5 && (self.z + 0.8).abs() < 0.5;
        scene.set(
            ball,
            Transform {
                position: [self.x, if active { 0.54 } else { 0.52 }, self.z],
                size: [0.72; 3],
                yaw: 0.,
            },
        );
        scene.set(
            beacon,
            Transform {
                position: [1.4, if active { 2.1 } else { 1.15 }, -0.8],
                size: [0.42; 3],
                yaw: 0.6,
            },
        );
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
