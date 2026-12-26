#![cfg(target_os = "macos")]

#[path = "../scripts/diagnostics/lights.rs"]
mod lights;
#[allow(dead_code)]
#[path = "../examples/support/mod.rs"]
mod support;

#[test]
#[ignore = "requires Metal, writes only when LUMA_LIGHT_CAPTURE is set"]
fn rust_light_edits_at_100km() -> support::Result<()> {
    let mut target = support::Capture::new(768, 512)?;
    let mut player = luma_engine::Player::new(lights::Island::default());
    let dir = std::env::var_os("LUMA_LIGHT_CAPTURE").map(std::path::PathBuf::from);
    for (part, keys) in [("far", 0.), ("swapped", 8.), ("removed", 2.)] {
        for _ in 0..32 {
            player.render(
                &mut target.engine,
                &target.view,
                [0.; 4],
                [keys, -1., -1., 0.],
                1. / 60.,
            )?;
        }
        let rgba = target.read()?;
        let pixel = |x: usize| {
            let i = (256 * 768 + x) * 4;
            (rgba[i], rgba[i + 2])
        };
        let (left, right) = (pixel(230), pixel(538));
        eprintln!("{part} · {left:?}, {right:?}");
        match part {
            "far" => assert!(left.0 > left.1 && right.1 > right.0),
            "swapped" => assert!(left.1 > left.0 && right.0 > right.1),
            _ => assert!(left.0.max(left.1).max(right.0).max(right.1) < 18),
        }
        if let Some(root) = &dir {
            image::save_buffer(
                root.join(format!("rust-metal-{part}.png")),
                &rgba,
                768,
                512,
                image::ColorType::Rgba8,
            )?;
        }
    }
    Ok(())
}
