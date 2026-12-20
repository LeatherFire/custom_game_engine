// Tek TS projesi için oyuncu. Örnek sahne listesi ve editör burada yok.
#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    let smoke = std::env::args().nth(1).as_deref() == Some("--smoke");
    luma_engine::run_typescript(smoke)
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Yerel oyuncu macOS gerektirir.");
    std::process::exit(1);
}
