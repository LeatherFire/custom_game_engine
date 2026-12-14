//! Isolate backlit masked leaves from an opaque control on the same frame.
//! cargo run --locked --release --example leaf_check [-- output-directory]
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
fn main() -> support::Result<()> {
    use support::{Capture, Record};
    const W: u32 = 512;
    const H: u32 = 288;
    fn panel(id: f32, p: [f32; 3], size: [f32; 3], rgb: [f32; 3]) -> Record {
        let mut c = [0.; 16];
        c[0] = 1.;
        c[1] = id;
        c[2..5].copy_from_slice(&p);
        c[5..8].copy_from_slice(&size);
        c[9..12].copy_from_slice(&rgb);
        c[13] = 1.;
        c
    }
    let mut camera = [0.; 16];
    camera[0] = 6.;
    camera[2..8].copy_from_slice(&[0., 0.05, 1.8, 0., 0.18, 0.]);
    camera[14] = 24.;
    let wall = panel(1., [0., 0.35, -3.], [4., 2.3, 0.03], [0.52; 3]);
    let card = panel(2., [0.58, 0.18, 0.], [0.12, 0.27, 0.05], [0.28, 0.52, 0.16]);
    let path = "assets/nature/fern.glb";
    let mut fern = panel(3., [0.; 3], [1.; 3], [1.; 3]);
    fern[0] = 5.;
    fern[12] = 1.;
    fern[15] = path.len() as f32;
    let mut scene = [[0.; 16], camera, wall, card, fern].as_flattened().to_vec();
    scene.extend(path.bytes().map(f32::from));
    let mut capture = Capture::new(W, H)?;
    capture.engine.set_dynamic_sky(false);
    capture.engine.set_wind(false);
    capture.engine.set_probe_gi(false);
    capture.engine.set_local_reflections(false);
    let folder = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    if let Some(dir) = &folder {
        std::fs::create_dir_all(dir)?;
    }
    let mut render = |name: &str, z: f32, blocked: bool| -> support::Result<Vec<u8>> {
        let mut sun = [0.; 16];
        sun[0] = 4.;
        sun[2..5].copy_from_slice(&[0.1, 0.8, z]);
        sun[14] = 1.;
        let mut packet = scene.clone();
        packet.extend(sun);
        if blocked {
            // Intercept the rays above the fern, out of the camera frustum.
            packet.extend(panel(4., [0., 2., -2.2], [2.6, 1.45, 0.04], [0.05; 3]));
        }
        capture.settle(&packet)?;
        let pixels = capture.read()?;
        if let Some(dir) = &folder {
            image::save_buffer(
                dir.join(format!("{name}.png")),
                &pixels,
                W,
                H,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(pixels)
    };
    let back = render("back", -1., false)?;
    let shade = render("blocked", -1., true)?;
    let front = render("front", 1., false)?;

    // Measure the same rectangle in both views. Subtract the median
    // change to suppress common shifts in exposure and wall brightness.
    let mut delta = Vec::new();
    let mut white = 0;
    for y in 62..232 {
        for x in 60..408 {
            let i = (y * W as usize + x) * 4;
            delta.push(i16::from(back[i + 1]) - i16::from(shade[i + 1]));
            white += usize::from(back[i + 1] > 200 && back[i + 2] > 180);
        }
    }
    delta.sort_unstable();
    let lift = delta[delta.len() * 95 / 100] - delta[delta.len() / 2];
    let control = |pixels: &[u8]| {
        let mut sum = 0.;
        for y in 110..176 {
            for x in 463..487 {
                sum += f64::from(pixels[(y * W as usize + x) * 4 + 1]);
            }
        }
        sum / (66. * 24.)
    };
    let (lit, covered, forward) = (control(&back), control(&shade), control(&front));
    println!("Fern · green lift P95 minus median {lift} /255 · bright cool pixels {white}");
    println!("Opaque green /255 · back {lit:.2} · blocked {covered:.2} · front {forward:.2}");
    if lift < 78 || white > 1200 {
        return Err("Missing transmitted colour or excessive glare on the fern".into());
    }
    if (lit - covered).abs() > 10. || forward - lit < 20. {
        return Err("Opaque control must respond to front light and reject backlight".into());
    }
    Ok(())
}
