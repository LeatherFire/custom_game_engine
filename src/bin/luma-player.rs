// Tek TS projesi için oyuncu. Örnek sahne listesi ve editör burada yok.
#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    let smoke = std::env::args_os().skip(1).any(|a| a == "--smoke");
    luma_engine::run_typescript(smoke)
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Yerel oyuncu macOS gerektirir.");
    std::process::exit(1);
}
