//! S01. Render a packet recording through Kira without touching system audio.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{fs, path::PathBuf};
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Expected recording directory")?,
    );
    let samples = luma_engine::sound_trace(
        &fs::read(dir.join("packets.bin"))?,
        &fs::read("assets/audio/wings.wav")?,
        &fs::read("assets/audio/water.wav")?,
        &fs::read("assets/audio/wind.wav")?,
    )?;
    fs::write(dir.join("metal.f32"), bytemuck::cast_slice(&samples))?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}
