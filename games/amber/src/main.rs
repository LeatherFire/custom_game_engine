#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    let game = amber::Amber::new(0.);
    let title = "Kehribar   ·   WASD ile beş altın taşı topla";
    if std::env::args().nth(1).as_deref() == Some("--smoke") {
        return luma_engine::run_frames(title, game, 24);
    }
    luma_engine::run(title, game)
}
#[cfg(not(target_os = "macos"))]
fn main() {}
