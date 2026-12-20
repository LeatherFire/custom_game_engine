//! TS karşılığını sistem JavaScriptCore'unda çalıştırıp Metal'e verilen kaydı doğrula.
#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use luma_engine::script::Script;
    use std::{fs, path::PathBuf, time::Instant};
    let dir = PathBuf::from(std::env::args_os().nth(1).ok_or("OUT_DIR gerekli")?).canonicalize()?;
    std::env::set_current_dir(dir.join("jsc"))?;
    println!("distance\tframe\tbytes\tjsc_packet_us");
    for (slot, distance) in [(0, 0), (1, 100000)] {
        let mut script = Script::with_scene(slot)?;
        let mut actual = Vec::new();
        for frame in 0..32 {
            let dt = 1. / 60.;
            let start = Instant::now();
            let values =
                script.frame_with_input(dt, dt * frame as f32, [0.; 4], [8., -1., -1., 0.])?;
            let us = start.elapsed().as_secs_f64() * 1e6;
            actual.extend((values.len() as u32).to_le_bytes());
            println!("{distance}\t{frame}\t{}\t{us:.6}", values.len() * 4);
            for value in values {
                actual.extend(value.to_le_bytes());
            }
        }
        if actual != fs::read(dir.join(format!("{distance}.bin")))? {
            return Err(format!("JavaScriptCore paketi farklı · {distance} m").into());
        }
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("macOS gerekli");
    std::process::exit(1);
}
