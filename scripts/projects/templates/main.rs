#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    let game = island::Island::default();
    let title = "__GAME_TITLE__";
    if std::env::args_os().skip(1).any(|a| a == "--smoke") {
        return luma_engine::run_frames(title, game, 24);
    }
    luma_engine::run(title, game)
}

#[cfg(not(target_os = "macos"))]
fn main() {}
