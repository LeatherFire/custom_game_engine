use luma_engine::game::{Commands, FrameInput, Game, LoadedScene, World};

#[derive(Default)]
pub struct Island {
    room: Option<LoadedScene>,
    reading: bool,
}
impl Game for Island {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        self.room = Some(scene.load("main")?);
        Ok(())
    }
    fn update(&mut self, frame: FrameInput, _: World<'_>, scene: &mut Commands) -> Result<(), String> {
        if frame.clicked {
            let room = self.room.as_ref().ok_or("main")?;
            self.reading = !self.reading;
            let mut pose = room.node("chair-east")?.transform;
            if self.reading {
                pose.rotation[1] += 0.34;
            }
            room.set(scene, "chair-east", pose)?;
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<luma_engine::WebEngine, wasm_bindgen::JsValue> {
    luma_engine::create_game(canvas, Island::default()).await
}
