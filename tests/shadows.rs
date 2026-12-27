#![cfg(target_os = "macos")]
#[path = "../scripts/diagnostics/shadows.rs"]
mod shadows;
#[allow(dead_code)]
#[path = "../examples/support/mod.rs"]
mod support;

#[test]
#[ignore = "requires Metal"]
fn rust_local_shadow_at_100km() -> support::Result<()> {
    let mut target = support::Capture::new(768, 512)?;
    let mut player = luma_engine::Player::new(shadows::Island::default());
    let root = std::env::var_os("LUMA_LIGHT_CAPTURE").map(std::path::PathBuf::from);
    for (part, keys) in [("plain", 0.), ("point", 8.), ("spot", 2.)] {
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
        let sample = |x: usize| rgba[(256 * 768 + x) * 4];
        if part == "plain" {
            assert!(sample(384) > 110);
        } else {
            assert!(sample(384) < 5);
        }
        assert!(sample(152) > 70);
        if let Some(out) = &root {
            image::save_buffer(
                out.join(format!("rust-metal-{part}.png")),
                &rgba,
                768,
                512,
                image::ColorType::Rgba8,
            )?;
        }
    }
    Ok(())
}
