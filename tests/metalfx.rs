#![cfg(target_os = "macos")]

#[allow(dead_code)]
#[path = "../src/frame_pairs.rs"]
mod fixture;
#[allow(dead_code)]
#[path = "../examples/support/mod.rs"]
mod support;
use luma_engine::script::Script;
use support::{Capture, Result};

const WIDTH: u32 = 960;
const HEIGHT: u32 = 540;

fn delta(a: &[u8], b: &[u8]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| f64::from(x.abs_diff(*y)))
        .sum::<f64>()
        / a.len() as f64
}

#[test]
#[ignore = "MetalFX, macOS and npm run build"]
fn real_frames_preserve_foliage_and_water() -> Result<()> {
    let output = std::env::var_os("LUMA_FG_CAPTURE").map(std::path::PathBuf::from);
    for (slot, tag) in [(3, "forest"), (13, "lake"), (0, "grove")] {
        let mut reference = Vec::<Vec<u8>>::new();
        for enabled in [false, true] {
            let target = Capture::new(WIDTH, HEIGHT)?;
            if !target.engine.frame_generation_supported() {
                eprintln!("MetalFX unavailable");
                return Ok(());
            }
            let mut script = Script::with_scene(slot)?;
            let mut typed = luma_engine::Player::new(fixture::Orbit::new(true));
            let mut target = target;
            target.engine.set_frame_generation(enabled);
            let mut previous = None::<Vec<u8>>;
            let mut worst = 0_f64;
            for i in 0..24 {
                let dt = 1. / 60.;
                if tag == "grove" {
                    typed.render(&mut target.engine, &target.view, [0.; 4], [0.; 4], dt)?;
                } else {
                    let packet = script.frame(dt, i as f32 * dt, [0.; 4])?;
                    target.tick_with_input(
                        &packet,
                        if i < 12 { [0.; 4] } else { [0.8, 0.1, 0., 0.] },
                    )?;
                }
                let mut middle = None;
                if target.engine.has_pending_generated_frame() {
                    assert!(enabled);
                    if i >= 16 {
                        middle = Some(target.read()?);
                    }
                    assert!(target.engine.present_pending_frame(&target.view)?);
                    assert!(!target.engine.present_pending_frame(&target.view)?);
                }
                if i < 15 {
                    continue;
                }
                let real = target.read()?;
                if enabled {
                    let wanted = &reference[i - 15];
                    worst = worst.max(delta(&real, wanted));
                    if i >= 16 {
                        let interp = middle.expect("Expected MetalFX after warm-up");
                        let prev = previous.as_deref().unwrap();
                        let (left, right) = (delta(&interp, prev), delta(&interp, &real));
                        eprintln!(
                            "{tag} {i} · real {:.6} before {:.3} after {:.3}",
                            delta(&real, wanted),
                            left,
                            right
                        );
                        assert!(left > 0.05 && right > 0.05 && left < 36. && right < 36.);
                        if i == 19
                            && let Some(dir) = &output
                        {
                            std::fs::create_dir_all(dir)?;
                            for (phase, pixels) in [
                                ("previous", prev),
                                ("between", &interp[..]),
                                ("current", &real[..]),
                            ] {
                                image::save_buffer(
                                    dir.join(format!("{tag}-{phase}.png")),
                                    pixels,
                                    WIDTH,
                                    HEIGHT,
                                    image::ColorType::Rgba8,
                                )?;
                            }
                        }
                    }
                    previous = Some(real);
                } else {
                    reference.push(real);
                }
            }
            if enabled {
                eprintln!("{tag} · 9 real frames · maximum mean RGBA delta {worst:.6}");
                assert!(worst < 0.2);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "macOS 26 and a supported MetalFX device"]
fn hud_displays_the_current_game_step_on_both_frames() -> Result<()> {
    use luma_engine::game::{Commands, Object};
    use luma_engine::ui::{Anchor, Kind, Node};

    // The panel has an opaque background. Compare the entire interior,
    // including the digits. The 3D image outside must continue to move.
    fn hud(frame: &[u8]) -> Vec<u8> {
        frame
            .chunks_exact(WIDTH as usize * 4)
            .skip(30)
            .take(52)
            .flat_map(|line| &line[32 * 4..240 * 4])
            .copied()
            .collect()
    }

    let mut target = Capture::new(WIDTH, HEIGHT)?;
    if !target.engine.frame_generation_supported() {
        eprintln!("MetalFX unavailable");
        return Ok(());
    }
    let mut cmd = Commands::default();
    cmd.reset();
    cmd.camera([0., 1.8, 5.5], [0., 0.9, 0.], 45.);
    cmd.spawn(Object::ground());
    cmd.spawn(Object::cube().at([-1.2, 0.9, 0.]).size([1.8; 3]));
    cmd.spawn(Object::sphere().at([1.2, 0.9, 0.]).size([1.8; 3]));
    cmd.ui().mount(
        Node::new("score", Kind::Panel)
            .width(240.)
            .height(80.)
            .anchor(Anchor::TopLeft)
            .padding(18.)
            .children([Node::new("count", Kind::Heading).text("Küp  0 / 8")]),
    );
    target.engine.apply_commands(&mut cmd)?;
    target.engine.set_frame_generation(true);
    let mut previous = Vec::new();
    for step in 1..=8 {
        cmd.ui().text("count", format!("Küp  {step} / 8"));
        target.engine.apply_commands(&mut cmd)?;
        target
            .engine
            .render(&target.view, &[], [0., 0., 0., 0.06], 1. / 60.)?;
        let first = target.read()?;
        assert_eq!(target.engine.has_pending_generated_frame(), step > 2);
        let real = if step > 2 {
            assert!(target.engine.present_pending_frame(&target.view)?);
            let real = target.read()?;
            assert!(delta(&real, &first) > 0.05);
            assert_eq!(delta(&hud(&real), &hud(&first)), 0.);
            assert!(delta(&hud(&previous), &hud(&first)) > 0.1);
            if step == 6
                && let Some(dir) = std::env::var_os("LUMA_FG_CAPTURE").map(std::path::PathBuf::from)
            {
                std::fs::create_dir_all(&dir)?;
                for (stage, pixels) in [
                    ("previous", &previous),
                    ("between", &first),
                    ("current", &real),
                ] {
                    image::save_buffer(
                        dir.join(format!("hud-{stage}.png")),
                        pixels,
                        WIDTH,
                        HEIGHT,
                        image::ColorType::Rgba8,
                    )?;
                }
            }
            real
        } else {
            first
        };
        previous = real;
    }
    Ok(())
}
