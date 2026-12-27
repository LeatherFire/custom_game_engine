//! L09 · one independent Rust game at 100 km. Start with an ordinary
//! point source, enable its shadow with D, then change it to a spot with A.
use luma_engine::game::{Commands, FrameInput, Game, Light, LightId, Object, World};
const X: f64 = 100_000.000_5;
const TARGET: [f64; 3] = [X + 0.76, 2., -4.];
#[derive(Default)]
pub struct Island {
    light: Option<LightId>,
    stage: u8,
}
fn lamp(spot: bool) -> Light {
    let light = if spot { Light::spot() } else { Light::point() };
    light
        .at([X, 2., 0.])
        .aim_at(TARGET)
        .angle_deg(32.)
        .color([255, 245, 225])
        .range(10.)
        .intensity(28.)
}
impl Game for Island {
    fn start(&mut self, s: &mut Commands) -> Result<(), String> {
        s.camera([X - 2.65, 2., -0.22], TARGET, 44.);
        s.sun([0., -1., 0.], 0.);
        s.spawn(
            Object::cube()
                .at([X, 2., -4.1])
                .size([12., 12., 0.2])
                .color([204; 3])
                .surface(0., 0.81),
        );
        s.spawn(
            Object::cube()
                .at([X + 0.38, 2., -2.])
                .size([0.63; 3])
                .color([104, 134, 175])
                .surface(0., 0.45),
        );
        self.light = Some(s.spawn_light(lamp(false)));
        self.stage = 0;
        Ok(())
    }
    fn update(
        &mut self,
        input: FrameInput,
        world: World<'_>,
        s: &mut Commands,
    ) -> Result<(), String> {
        if input.frame > 0 {
            let id = self.light.ok_or("Missing lamp")?;
            if world.light_count() != 1 || world.light_position(id) != Some([X, 2., 0.]) {
                return Err("Unexpected light data".into());
            }
            if input.movement[0] > 0. && self.stage == 0 {
                s.set_light(id, lamp(false).shadow(true));
                self.stage = 1;
            } else if input.movement[0] < 0. && self.stage == 1 {
                s.set_light(id, lamp(true).shadow(true));
                self.stage = 2;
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
