//! Inspect a finite, flat ground at grazing angles. The camera turns from
//! face-on to the diagonal, where two edges reach the horizon together.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}
#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    check::run()
}
#[cfg(target_os = "macos")]
mod support;

#[cfg(target_os = "macos")]
mod check {
    use super::support::{Capture, Record, Result};
    const W: usize = 960;
    const H: usize = 540;

    fn camera(angle: f32, y: f32, z: f32) -> Record {
        let mut pose = [0.; 16];
        let (s, c) = angle.to_radians().sin_cos();
        pose[0] = 6.;
        pose[2..8].copy_from_slice(&[0., y, z, s * 6., y, z - c * 6.]);
        pose[14] = 32.;
        pose
    }

    fn floor(width: f32) -> Record {
        let mut plane = [0.; 16];
        plane[0..2].copy_from_slice(&[3., 1.]);
        plane[5..8].fill(width);
        plane[9..14].copy_from_slice(&[0.6, 0.57, 0.53, 0., 0.72]);
        plane
    }

    // Max absolute jump in a channel between consecutive averaged RGB
    // scanlines. Keep the strip narrow so diagonal edges remain detectable.
    fn strip(pixels: &[u8], x: usize, y: usize) -> [f32; 3] {
        std::array::from_fn(|channel| {
            (x - 8..x + 8)
                .map(|i| f32::from(pixels[4 * (y * W + i) + channel]))
                .sum::<f32>()
                / 16.
        })
    }
    fn difference(a: [f32; 3], b: [f32; 3]) -> f32 {
        (0..3).map(|i| (a[i] - b[i]).abs()).fold(0., f32::max)
    }
    fn jump(pixels: &[u8], rows: std::ops::Range<usize>) -> f32 {
        rows.map(|y| difference(strip(pixels, W / 2, y), strip(pixels, W / 2, y - 1)))
            .fold(0., f32::max)
    }

    pub fn run() -> Result<()> {
        let mut capture = Capture::new(W as u32, H as u32)?;
        for volume in [true, false] {
            capture.engine.set_volumetric_fog(volume);
            capture.settle([[0.; 16], floor(200.), camera(0., 2.35, 0.)].as_flattened())?;
            let mut worst = 0f32;
            // 32° vertical FOV. The far edge projects 16–23 pixels below
            // the centre row. Include the wider haze band on both sides.
            for step in 0..=30 {
                if step > 0 {
                    capture.tick(&camera(1.5 * step as f32, 2.35, 0.))?;
                }
                worst = worst.max(jump(&capture.read()?, 275..322));
            }
            // A small platform viewed from afar and an intentionally close
            // edge should still have visible outlines.
            capture.settle([[0.; 16], floor(40.), camera(0., 2.35, 50.)].as_flattened())?;
            let small = jump(&capture.read()?, 297..310);
            capture.settle([[0.; 16], floor(200.), camera(0., 2.35, -90.)].as_flattened())?;
            let close = jump(&capture.read()?, 482..501);

            // A real object beyond the old 110 m haze cutoff must remain
            // visible. Its centre is above the camera and backed by sky.
            let mut post = [0.; 16];
            post[0..8].copy_from_slice(&[1., 2., 0., 6., -150., 10., 12., 5.]);
            post[9..14].copy_from_slice(&[0.12, 0.14, 0.16, 0., 0.8]);
            capture.settle([[0.; 16], floor(800.), post, camera(0., 2.35, 0.)].as_flattened())?;
            let pixels = capture.read()?;
            let contrast = difference(strip(&pixels, W / 2, 245), strip(&pixels, W / 2 + 70, 245));
            println!(
                "Horizon /255 · volume {volume} · turn {worst:.2} · small {small:.2} · near {close:.2} · distant {contrast:.2}"
            );
            // Leave margin for rounding and exposure variation, but fail
            // both a hard seam and a global reduction of visibility.
            if worst > 12. || small < 20. || close < 40. || contrast < 20. {
                return Err(
                    "Abrupt ground horizon or missing platform / distant silhouette".into(),
                );
            }
        }
        Ok(())
    }
}
