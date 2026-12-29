//! Time the example through the normal macOS window. No texture readback,
//! generated frames, forced time step or timing overlay. Nothing in this
//! probe is linked into the editor or the distributed game.
#[cfg(target_os = "macos")]
#[path = "support/driver.rs"]
#[allow(dead_code)]
mod driver;
#[cfg(target_os = "macos")]
mod drive {
    use luma_engine::game::{Commands, FrameInput, Game, VehicleId, World};
    use std::{cell::RefCell, rc::Rc, time::Instant};
    type Track = Rc<RefCell<Vec<(u64, f64, f64, u8)>>>;

    trait Trial: Game + Default + 'static {
        const TITLE: &'static str;
        const BRAKE: f64;
        fn target(&mut self, scene: &mut Commands) -> Result<VehicleId, String>;
    }

    mod circuit {
        include!("../scripts/vehicles/game.rs");
        impl super::Trial for Island {
            const TITLE: &'static str = "Luma · R03 · Kora 4×4";
            const BRAKE: f64 = -185.;
            fn target(&mut self, scene: &mut Commands) -> Result<VehicleId, String> {
                self.ui_action(
                    &Action {
                        id: "change".into(),
                        value: 1.,
                    },
                    scene,
                )?;
                Ok(self.cars.ok_or("main")?[1])
            }
        }
    }
    mod sedan {
        include!("../scripts/vehicles/regent.rs");
        impl super::Trial for Island {
            const TITLE: &'static str = "Luma · R07 · Regent LX";
            const BRAKE: f64 = -150.;
            fn target(&mut self, _: &mut Commands) -> Result<VehicleId, String> {
                self.sedan.ok_or_else(|| "main".into())
            }
        }
    }

    struct Run<G> {
        example: G,
        id: Option<VehicleId>,
        track: Track,
        clock: Instant,
        controls: luma_engine::actions::Map,
    }
    impl<G: Trial> Game for Run<G> {
        fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
            self.example.start(scene)?;
            self.id = Some(self.example.target(scene)?);
            Ok(())
        }
        fn update(
            &mut self,
            mut frame: FrameInput,
            world: World<'_>,
            scene: &mut Commands,
        ) -> Result<(), String> {
            let now = self.clock.elapsed().as_micros() as u64;
            let id = self.id.ok_or("main")?;
            frame.orbit = [0.; 2];
            frame.zoom = 0.;
            frame.movement = [0.; 2];
            frame.axis = 0.;
            if let Some(t) = world.vehicle(id) {
                let z = t.position[2];
                let contacts = t.wheels.iter().filter(|w| w.contact).count();
                self.track
                    .borrow_mut()
                    .push((now, z, t.speed, contacts as u8));
                if frame.frame >= 90 && z > G::BRAKE {
                    frame.movement[1] = -1.
                } else {
                    frame.axis = -1.
                }
            }
            self.controls.key("KeyW", frame.movement[1] < 0.);
            self.controls.key("ArrowLeft", frame.axis < 0.);
            frame.actions = self.controls.take();
            self.example.update(frame, world, scene)
        }
    }
    pub fn measure() -> Result<(), String> {
        if std::env::args().nth(2).as_deref() == Some("--sedan") {
            record::<sedan::Island>()
        } else {
            record::<circuit::Island>()
        }
    }

    fn record<G: Trial>() -> Result<(), String> {
        let n = std::env::args()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(1020);
        let track = Track::default();
        luma_engine::run_frames(
            G::TITLE,
            Run {
                example: G::default(),
                id: None,
                track: track.clone(),
                clock: Instant::now(),
                controls: super::driver::replay()?,
            },
            n,
        )?;
        println!(
            "{}",
            serde_json::to_string(&track.borrow()[..]).map_err(|e| e.to_string())?
        );
        Ok(())
    }
}
#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    drive::measure()
}
#[cfg(not(target_os = "macos"))]
fn main() {}
