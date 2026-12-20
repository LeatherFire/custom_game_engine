//! Gerçek pencere, 30 ısınma aralığı ardından 120 oyun güncellemesi arası süre.
//! Ekranın fiziksel sunum saati ölçülmez.
#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    use amber::Amber;
    use luma_engine::game::{Commands, FrameInput, Game, World};
    use std::{cell::RefCell, rc::Rc, time::Instant};
    struct Trial {
        game: Amber,
        times: Rc<RefCell<Vec<Instant>>>,
    }
    impl Game for Trial {
        fn start(&mut self, c: &mut Commands) -> Result<(), String> {
            self.game.start(c)
        }
        fn update(
            &mut self,
            mut input: FrameInput,
            world: World<'_>,
            c: &mut Commands,
        ) -> Result<(), String> {
            self.times.borrow_mut().push(Instant::now());
            input.movement = if world.sound_events() == 0 {
                [1., 0.]
            } else {
                [0.; 2]
            };
            self.game.update(input, world, c)
        }
    }
    let times = Rc::new(RefCell::new(Vec::with_capacity(151)));
    let trial = Trial {
        game: Amber::new(0.),
        times: times.clone(),
    };
    luma_engine::run_frames("Kehribar · süre deneyi", trial, 151)?;
    println!("frame\tupdate_ms");
    for (i, pair) in times.borrow()[30..].windows(2).enumerate() {
        println!("{i}\t{:.6}", (pair[1] - pair[0]).as_secs_f64() * 1000.);
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("macOS gerekli");
    std::process::exit(1)
}
