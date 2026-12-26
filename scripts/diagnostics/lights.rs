//! L08. Shared by an offscreen Metal player and a self-contained WebGPU game.
use luma_engine::game::{Commands, FrameInput, Game, Light, LightId, Object, World};

const X: f64 = 100_000.000_5;

#[derive(Default)]
pub struct Island {
    lights: Option<(LightId, LightId)>,
    swapped: bool,
}

fn point(side: f64) -> Light {
    Light::point()
        .at([X - side * 1.7, 1.8, 1.2])
        .color([255, 5, 3])
        .intensity(10.)
        .range(3.2)
}
fn spot(side: f64) -> Light {
    let x = X + side * 1.5;
    Light::spot()
        .at([x, 3., 1.3])
        .aim_at([x, 0.8, 0.])
        .color([5, 41, 255])
        .intensity(22.)
        .range(8.)
        .angle_deg(20.)
        .penumbra(0.35)
}

impl Game for Island {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        scene.camera([X, 1.8, 6.2], [X, 0.8, 0.], 42.);
        scene.sun([0., -1., 0.], 0.);
        scene.spawn(
            Object::ground()
                .at([X, 0., 0.])
                .color([210; 3])
                .surface(0., 0.7),
        );
        for sign in [-1., 1.] {
            scene.spawn(
                Object::cube()
                    .at([X + sign * 1.4, 0.75, 0.])
                    .size([1.5; 3])
                    .color([235; 3])
                    .surface(0., 0.45),
            );
        }
        self.lights = Some((scene.spawn_light(point(1.)), scene.spawn_light(spot(1.))));
        Ok(())
    }

    fn update(
        &mut self,
        input: FrameInput,
        world: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        if let Some((a, b)) = self.lights
            && input.frame > 0
        {
            if world.light_count() != 2 || world.light_position(a).is_none() {
                return Err("L08 · Missing local lights".into());
            }
            if input.movement[0] > 0. && !self.swapped {
                scene.set_light(a, point(-1.));
                scene.set_light(b, spot(-1.));
                self.swapped = true;
            } else if input.movement[0] < 0. {
                scene.remove_light(a);
                scene.remove_light(b);
                self.lights = None;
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
