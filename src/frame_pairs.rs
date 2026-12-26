//! H14. Yalnız scripts/live/build-metal.mjs --player ile derlenir.
//! Oyuncunun kendi penceresinde istenen sıra ile gerçek Metal zamanlarını karşılaştırır.
use luma_engine::game::{Commands, FrameInput, Game, Id, Light, Object, World};
use std::sync::Mutex;

const COUNT: usize = 150;
static TIMES: Mutex<[Option<f64>; 2 * COUNT]> = Mutex::new([None; 2 * COUNT]);
static STEPS: Mutex<Vec<f32>> = Mutex::new(Vec::new());

#[unsafe(no_mangle)]
pub extern "C" fn luma_presented(id: usize, seconds: f64) {
    if let Ok(mut times) = TIMES.lock()
        && let Some(slot) = times.get_mut(id)
    {
        *slot = Some(seconds);
    }
}

pub(crate) struct Orbit {
    ball: Option<Id>,
    grove: bool,
}

impl Orbit {
    pub(crate) fn new(grove: bool) -> Self {
        Self { ball: None, grove }
    }
}

impl Game for Orbit {
    fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
        scene.camera([0., 2., 6.], [0., 0.8, 0.], 43.);
        scene.spawn(Object::ground());
        scene.spawn(Object::cube().at([0., 0.8, 0.]).size([1.6; 3]));
        self.ball = Some(scene.spawn(Object::sphere()));
        if self.grove {
            scene.sun([0., 2., -1.], 1.);
            scene.spawn_light(
                Light::point()
                    .at([-1.9, 1.8, 1.])
                    .color([255, 141, 72])
                    .range(4.),
            );
            scene.spawn_light(
                Light::spot()
                    .at([2., 3., 1.])
                    .aim_at([1., 0., 0.])
                    .color([78, 130, 255]),
            );
            // A separate, fixed test workload. No game or renderer path
            // depends on this arrangement or the name of the benchmark.
            for side in [-1., 1.] {
                for i in 0..48 {
                    let x = side * (2.8 + 2.2 * f64::from(i % 4) + 0.71 * (i as f64).sin());
                    let z = 3. - 2. * f64::from(i / 4) + 0.7 * (i as f64).cos();
                    let scale = 0.7 + 0.09 * (i % 5) as f32;
                    scene.spawn(
                        Object::model("assets/nature/pine.glb")
                            .at([x, -0.07, z])
                            .size([scale; 3])
                            .yaw(0.7 * i as f32),
                    );
                    scene.spawn(
                        Object::model("assets/nature/fern.glb")
                            .at([x * 0.84, 0., z + 0.34])
                            .size([scale; 3])
                            .yaw(i as f32),
                    );
                }
            }
        }
        Ok(())
    }

    fn update(
        &mut self,
        input: FrameInput,
        _: World<'_>,
        scene: &mut Commands,
    ) -> Result<(), String> {
        STEPS.lock().unwrap().push(input.dt);
        let phase = if self.grove {
            let t = std::f64::consts::TAU * input.frame as f64 / COUNT as f64;
            scene.camera([0.6 * t.sin(), 2., 6.], [0., 0.8, 0.], 43.);
            t
        } else {
            2. * input.time
        };
        let (x, z) = phase.sin_cos();
        scene.set(
            self.ball.unwrap(),
            Object::sphere().at([2. * x, 0.55, 1.8 * z]).transform,
        );
        Ok(())
    }
}

fn main() -> Result<(), String> {
    let grove = std::env::args_os().any(|a| a == "--grove");
    luma_engine::run_frames("Luma · MetalFX", Orbit::new(grove), COUNT as u32)?;
    // En son drawable pencere kapanırken sıfır zaman veya yanıtsız kalabilir.
    // Kayıp son değerleri de raporda tut.
    for _ in 0..20 {
        if TIMES.lock().unwrap().iter().flatten().count() >= 2 * COUNT - 2 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let steps = STEPS.lock().unwrap();
    assert_eq!(steps.len(), COUNT);
    println!(
        "{}",
        serde_json::json!({"dt": &*steps,"present": &TIMES.lock().unwrap()[..]})
    );
    Ok(())
}
