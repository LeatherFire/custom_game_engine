#![cfg(all(target_os = "macos", feature = "editor"))]

use image::RgbaImage;
use std::process::Command;

fn capture(panel: bool) -> RgbaImage {
    let file = std::env::temp_dir().join(format!(
        "luma-editor-test-{}-{panel}.png",
        std::process::id()
    ));
    let mut command = Command::new(env!("CARGO_BIN_EXE_luma-engine"));
    if panel {
        command.arg("--panel");
    }
    let result = command.arg("--capture").arg(&file).status().unwrap();
    assert!(result.success());
    let pixels = image::open(&file).unwrap().into_rgba8();
    std::fs::remove_file(file).unwrap();
    pixels
}

#[test]
#[ignore = "requires Metal and npm run build"]
fn panel_keeps_the_scene_at_native_resolution() {
    let scene = capture(false);
    let editor = capture(true);
    assert_eq!(scene.dimensions(), (1920, 1080));
    assert_eq!(editor.dimensions(), (2560, 1708));
    let mut error = 0u64;
    let mut max = 0;
    for (x, y, pixel) in scene.enumerate_pixels() {
        let actual = editor.get_pixel(x, y + 156);
        for (a, b) in pixel.0.into_iter().zip(actual.0) {
            let delta = a.abs_diff(b);
            error += u64::from(delta);
            max = max.max(delta);
        }
    }
    let mean = error as f64 / scene.as_raw().len() as f64;
    println!("Scene 1920×1080, panel off/on, mean RGBA delta {mean:.6}, peak {max}");
    assert!(mean < 0.005 && max <= 3);
    // Üç panelin de çizildiğini doğrula. Belirli bir simgenin, önizlemenin
    // veya FPS metninin konumuna bağlı kalmadan koyu, opak zemini ara.
    for (left, top, right, bottom) in [
        (0, 0, 2560, 156),
        (1920, 156, 2560, 1236),
        (0, 1236, 1920, 1708),
    ] {
        let mut dark = 0;
        let mut samples = 0;
        for y in (top..bottom).step_by(8) {
            for x in (left..right).step_by(8) {
                let color = editor.get_pixel(x, y);
                dark += usize::from(color[0] < 50 && color[2] > 20 && color[3] == 255);
                samples += 1;
            }
        }
        assert!(
            3 * dark > samples,
            "Panel ({left}, {top}) · {dark}/{samples}"
        );
    }
}
