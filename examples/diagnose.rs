//! AI02-B. A local, stepped JavaScriptCore + Metal session. No socket,
//! production player hook or frame readback outside explicit requests.
#[cfg(target_os = "macos")]
#[allow(dead_code)]
mod support;

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Metal tanısı macOS gerektirir.");
    std::process::exit(1);
}

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use gltf::json::{Value, deserialize::from_str};
    use luma_engine::script::DiagnosticSession;
    use std::{
        io::{self, BufRead, Write},
        time::Instant,
    };

    let mut view = support::Capture::new(768, 512)?;
    let mut script = DiagnosticSession::default();
    // Tek oturumun özel klasöründe yalnız bir geçici görüntü kullanılır.
    let path = std::env::args_os().nth(1).ok_or("PNG yolu gerekiyor")?;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let input: Value = from_str(&line?)?;
        let slot = input["slot"]
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .ok_or("Sahne seçilemedi")?;
        let steps = input["steps"]
            .as_u64()
            .filter(|n| (1..=120).contains(n))
            .ok_or("Adım sayısı geçersiz")? as u32;
        let source = input["source"].as_str().ok_or("Betik eksik")?;
        let mut result = Value::Null;
        let start = Instant::now();
        view.engine.diagnostic_begin();
        let mut index = 0;
        let mut frame_ms = 0.;
        let rendered = script.attempt(source, slot, steps, |packet| {
            index += 1;
            // Yalnız gösterilen son adım. Önceki kareler ve PNG kopyası süreye girmez.
            if index == steps {
                view.engine
                    .device
                    .poll(wgpu::PollType::Wait)
                    .map_err(|e| e.to_string())?;
                let frame = Instant::now();
                view.tick(packet).map_err(|e| e.to_string())?;
                view.engine
                    .device
                    .poll(wgpu::PollType::Wait)
                    .map_err(|e| e.to_string())?;
                frame_ms = frame.elapsed().as_secs_f64() * 1000.;
            } else {
                view.tick(packet).map_err(|e| e.to_string())?;
            }
            Ok(view.engine.character_frame())
        });
        if let Err(message) = rendered {
            result["error"] = message.into();
        } else {
            view.engine.queue.submit([]);
            view.engine.device.poll(wgpu::PollType::Wait)?;
            result["frameMs"] = frame_ms.into();
            result["renderMs"] = (start.elapsed().as_secs_f64() * 1000.).into();
            let report = Instant::now();
            // Keep native f64 coordinates identical to the WebGPU JSON path.
            result["inventory"] = view.engine.diagnostic_inventory().into();
            result["inventoryMs"] = (report.elapsed().as_secs_f64() * 1000.).into();
            let copy = Instant::now();
            image::save_buffer(&path, &view.read()?, 768, 512, image::ColorType::Rgba8)?;
            result["pngMs"] = (copy.elapsed().as_secs_f64() * 1000.).into();
        }
        writeln!(out, "{result}")?;
        out.flush()?;
    }
    Ok(())
}
