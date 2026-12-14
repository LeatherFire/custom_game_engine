# Three.js comparison

Open these paths on the engine's local web server after installing dependencies.

- [Default renderer](./three.html) uses Three.js WebGLRenderer, MeshStandardMaterial and one white directional light. The renderer keeps its default background, tone mapping, antialiasing and shadow settings.
- [Manually lit scene](./three.html?lit=1) adds a solid sky color, a hemisphere light, a 2048² PCF shadow map and antialiasing.

For each capture, use the same viewport, ideally 1920 × 1080 at a device scale factor of 1. Both pages render one physical pixel per CSS pixel. The version of Three.js is pinned in the project's npm lockfile.

The comparison matches the engine demo's object dimensions, transforms, sRGB colors, roughness, metallic factors, light direction, camera position and vertical field of view. Three.js uses a sharp-edged box and plain floor. The engine adds a small bevel and procedural stone grain to its built-in primitives. The sun intensity of π in Three.js is a conventional reference for a white diffuse surface at normal incidence. The two renderers use different exposure and lighting models.

These views compare initial visual appearance only. Both Three.js examples omit custom environment maps and post-processing. Luma includes a prefiltered daylight panorama for ambient lighting, atmosphere, volumetric clouds, automatic exposure and post-processing by default. GPU performance and calibrated luminance would each require a separate test.

The [gallery](../output/compare.html) also pairs the earlier Luma renderer with the current renderer using identical camera positions. The workshop comparison includes a change of assets. Its Metal / WebGPU mode uses the current renderer on both platforms. For static demos, use the native `--capture` option and the WebGPU URL `/?scene=architecture&capture=1` with the corresponding scene name. Both capture the 32nd frame with the fixed timestep of 1/60 s after loading. Interactive play keeps advancing through the temporal sampling pattern.

## Depth, motion and exposure

The [slowed Metal comparison](../output/stability.mp4) uses identical frame packets for the [earlier renderer](../output/camera-before/) and current build. Both series start after 32 warmup frames at 1/60 s. The panels play at 5 fps and the slats at 15 fps. The metrics use raw render output before video encoding.

Run these checks on a Mac. The optional PNG and directory arguments save one representative frame and the full sequence.

```sh
cargo run --release --locked --example depth_check -- output/depth.png output/depth-frames
cargo run --release --locked --example motion_check -- output/motion.png output/motion-frames
cargo run --release --locked --example exposure_check
```

- [Depth](../examples/depth_check.rs) checks a 0.5 mm gap with both draw orders at 512 × 256. Red should cover cyan on both sides. Either colour may win the central exact tie if it stays stable. The earlier renderer also passed the central test.
- [Motion](../examples/motion_check.rs) isolates the 512 × 320 camera pan with static sky and screen-space GI. Compare 80 pairs aligned by exactly two pixels. Read temporal RMS together with spatial contrast and the residual red behind the card. Smoothing alone can reduce both noise and detail.
- [Exposure](../examples/exposure_check.rs) runs the render shader on a uniform grey row with a four-pixel HDR stripe at 128 positions. A separate sequence checks adaptation at 30 and 60 Hz, pause and reset.

For the [Chrome WebGPU run](../output/stability-web.txt), the two geometry tests replayed the same setup and frame packets through `WebEngine.tick` with zero controller input. The browser copied each canvas into a 2D canvas in the same animation callback and measured the same regions in the resulting RGBA bytes. This readback is intended for image checks and introduces GPU synchronization.

## Surface regressions

Run `npm run test:render` on macOS to build the TypeScript scenes and run 18 checks. They draw fresh frames on Metal or sample CPU texture data without reading saved gallery screenshots. The command runs only the CPU texture checks on other systems. The [earlier surface measurements](../output/surface-before/) already include reversed depth and camera jitter cancellation. The [original camera video](../output/stability.mp4) predates the moving edge fix.

The [wind check](../examples/wind_check.rs) compares a fern, grass and pine on a matte floor with a fixed sun, sky and camera. It measures the change in brightness at the tips, in the cast shadow and on empty ground at matched sampling phases with wind off and on. Pass a directory to save frames 32 and 64. The leaf and canopy checks disable wind to isolate their original measurements. The Metal test `wind_resumes_after_filling_a_static_center` compares a resumed middle shadow map with a full redraw at the same time.

Reproduce the [forest recording](../output/wind.mp4) on macOS with ffmpeg. Four fixed shots share the same scene, advancing the simulation by two 60 Hz steps per output frame.

```sh
npm run build
cargo run --release --locked --example wind_clip | ffmpeg -f rawvideo -pixel_format rgba -video_size 1280x720 -framerate 30 -i pipe:0 -threads 2 -c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p -movflags +faststart output/wind.mp4
```

The [plant LOD check](../examples/lod_check.rs) compares two renders of the same 120-frame approach and retreat. The camera and wind advance at 60 Hz. Run `cargo run --release --locked --example lod_check` for the error metrics. For the slower [six-second shot](../output/lod.mp4), replace `--example wind_clip` in the command above with `--example lod_check -- --clip` and write to `output/lod.mp4`. Use `--scene nature --bench` with and without `--no-lod` for the 1080p triangle counts.

The [impostor check](../examples/impostor_check.rs) keeps geometric LOD enabled in both runs. Use `cargo run --release --locked --example impostor_check -- --frames output/impostor-frames` to save pairs or `--bench` for four short runs at 1080p. To reproduce [the clip](../output/impostors.mp4), replace `--example wind_clip` in the encoder command with `--example impostor_check -- --clip` and change the destination to `output/impostors.mp4`. The first five seconds show [Ridge](../game/ridge.ts) and the last six follow the test grove. Compare `--scene ridge --bench` with and without `--no-impostors` to include foreground plants and moving shadows in the measurement.

The [occlusion check](../examples/occlusion_check.rs) compares the final colour and shadow submissions on the same 48-frame route. Run `cargo run --release --locked --example occlusion_check -- --bench` for the 1080p courtyard and compare `--scene ridge --bench` with and without `--no-occlusion` for the hillside. Run `cargo test --release --locked --lib occlusion_preserves_camera_depth -- --ignored --nocapture` for the exact depth comparison. The [recording](../output/occlusion.mp4) uses `--example occlusion_check -- --clip` in the forest encoder command. The example writes raw video to stdout and prints the tested and hidden object counts to stderr for each frame. The counter in the published clip was overlaid during encoding. See the [measurements](../output/occlusion.txt).

The [leaf check](../examples/leaf_check.rs) renders the fern with backlight, a blocker outside the view and front light. A green opaque card controls for exposure changes. Pass a directory to save the three frames. The [forest comparison](../output/leaf-comparison.png) uses the same sun direction `[0, 2, -1]` with the earlier renderer at `fdc03d8` and the new build. The [new measurements](../output/leaf-check.txt) cover both camera speeds with this lighting.

The [canopy check](../examples/foliage_check.rs) revisits 17 poses three times at two orbit amplitudes. The period offsets both the 16-frame jitter and 32-frame lighting sequences. Use `--hd` or `--fast --hd` for the optional 1080p runs. Pass a directory last to save all 51 frames. The [recording](../output/foliage.mp4) shows a crop of the 640 × 360 runs. The `--far` motion check isolates 1.25 px opaque slats 10 m away and an independently moving red card 8 m away against a wall at 20 m. See the [measurements](../output/foliage-check.txt).

- [Thin divider](../examples/wall_check.rs) compares a neutral source and a red one through a 2 cm opaque partition at five distances. Compare the normalized difference with and without the divider in the centre 64 × 64 patch **and** across the entire 256 × 256 target. A clean centre can hide leakage elsewhere. The [top row](../output/surface-comparison.png) shows the red source with the divider removed and then at 18 cm on the two builds.
- [Motion](../examples/motion_check.rs) also runs with `--near` for a 6 cm gap. The [slowed recording](../output/trail.mp4) shows the same Metal frames at 12 fps, including a 16× crop following the left edge. The first exposed column is compared to a wall sample 16 pixels behind that edge. The absolute difference includes any cyan fringe. The label gives the mean over 80 frames.
- [Small contacts](../examples/contact_check.rs) compares three 64 mm posts flush with the built-in floor, 12 mm into it and 12 cm above it. Fully buried posts provide a negative control. Use the optional output directory to inspect the individual frames.
- [Stone](../examples/ground_check.rs) uses a side pan with two rows at different depths. Points move by two and six exact pixels across five frames. Read temporal RMS together with spatial contrast to catch excessive smoothing.
- [Texture](../examples/texture_check.rs) uses a CPU approximation of repeat sampling at 25 steps from LOD 0 through 6. Pass `--forest` to include four real masked materials. Coverage drift measures the total visible area, which can remain stable even as individual features flicker.

## Contact shadows and reflections

The lighting comparison uses eight [earlier Metal captures](../output/light-before/) with the same camera, model, sun and timestep as the current shots. Choose the lighting comparison and enable **Ayrıntı** for synchronized crops. The [sphere shadow](http://127.0.0.1:5173/compare/?scene=main&mode=lighting&view=side&zoom=1) and [plinth](http://127.0.0.1:5173/compare/?scene=studio&mode=lighting&view=side&zoom=1) highlight two cases where weak probe coverage previously admitted too much sky.

Run `cargo run --release --locked --example light_check` for Metal and repeat with `-- output/playwright` for the browser. These checks read the saved 1080p images. They compare a line of patches inside the cast shadow, two adjacent plaster regions and the reflected fins and solar highlight on the chrome sphere. Keep the old captures when regenerating current frames.

To reproduce the [chrome shot](../output/chrome.mp4), add `-- --chrome` to the timelapse example below and write to `output/chrome.mp4`. The camera follows a short arc around the sphere with a fixed sun direction. This offline recording has 300 frames at 30 fps.

## Glass workshop

The [atelier](../game/atelier.ts) uses the same current GLB for the glass, focus and platform checks. Compare `--scene atelier` and `--scene atelier --no-glass` with `/?scene=atelier&capture=1` and `/?scene=atelier&glass=off&capture=1`. The fixed camera is required for the RGB and edge checks. The opacity control preserves the rest of the BRDF. Automatic exposure still adapts to the changed image. Read the [Afterlight study](AFTERLIGHT.md) for the original observations behind this material exercise.

The [detail view](../output/atelier-detail.png) uses `--scene atelier-detail` or `/?scene=atelier-detail&capture=1`. Its [before image](../output/before/atelier-detail.png) uses the previous renderer and GLB with the same close-up camera and sunlight. The comparison includes new geometry, textiles and surface maps. Each image uses automatic exposure. To isolate depth of field on the current model, use `--dof` or add `&dof=1` to the URL.

To regenerate the current model, run `node scripts/atelier.mjs` with a version of Node that includes zlib.crc32. The asset is already bundled. To record the [camera move](../output/atelier.mp4) with depth of field enabled, use the same FFmpeg command as the sky example below, adding `-- --atelier` after `--example timelapse` and writing to `output/atelier.mp4`. For the [close-up](../output/atelier-detail.mp4), use `-- --atelier-detail` and `output/atelier-detail.mp4`. This shot keeps the full bench in focus. Both clips contain 300 rendered frames at 30 fps.

## Sky comparisons

[The terrace](../game/sky.ts) uses the same materials and camera for `sky` and `sunset`. Only the direction passed to `scene.sun` differs. Use `--scene sky --sky-time 20` or `/?scene=sky&skyTime=20&capture=1` to advance only the wind clock by 20 seconds. To restore the panorama, use `--static-sky` or `?scene=sky&sky=static&capture=1`. The same controls work on the other scenes. Keep the static captures in `output/static/`.

Run `cargo run --release --locked --example sky_check` on the three default 1080p captures `output/sky.png`, `output/sky-later.png` and `output/sunset.png`. The check measures variation in normalized red minus blue chromaticity in the sky and its reflection, then checks that both warm up at dusk.

The [offline example](../examples/timelapse.rs) generates 300 frames from Metal on macOS. It interpolates the sun angles from the two terrace presets and advances wind time by 50 seconds. It refreshes all cloud directions for each time jump. Live playback uses the staggered update path with the scene's own sun direction. FFmpeg is only used to encode [the ten-second clip](../output/sky.mp4).

```sh
npm run build
cargo run --release --locked --example timelapse | \
  ffmpeg -f rawvideo -pixel_format rgba -video_size 1920x1080 -framerate 30 -i - \
  -vf "scale=out_color_matrix=bt709,format=yuv420p" -c:v libx264 -preset fast -crf 15 \
  -colorspace bt709 -color_trc bt709 -color_primaries bt709 -movflags +faststart output/sky.mp4
```

## Light shafts and lens

Use `--scene hall` or `/?scene=hall&capture=1` to record the [sculpture gallery](../game/hall.ts). The F key switches between the view volume and the previous eight-sample path. Use `--simple-fog` or `&fog=simple` for the latter. B toggles the optional lens. Use `--dof` or `&dof=1` with the default volume. Save the two variants in `output/simple/` and `output/dof/`.

The [optics check](../examples/optics_check.rs) uses the five 1080p images `hall.png`, `simple/hall.png`, `dof/hall.png`, `nature.png` and `dof/nature.png`. Run `cargo run --release --locked --example optics_check`. Keep the original camera and 32-frame warmup. The regions follow one diagonal shaft on the rear wall, the sculpture, the front ferns and the distant trees. Revisit these regions if the compositions change.

To encode the [gallery shot](../output/hall.mp4), use the FFmpeg command above with `cargo run --release --locked --example timelapse -- --hall` on the left side of the pipe and `output/hall.mp4` as the destination. The camera moves towards the sculpture while the sun angle changes. The animation uses two engine steps per output frame and enables the lens throughout.

## Indirect light comparisons

The default renderer combines world-space diffuse probes and screen-space GI. Use `--ssgi` on macOS or `?scene=studio&gi=ssgi&capture=1` on the web to isolate the screen-space path in the same build. Keep the SSGI captures under `output/ssgi/` and the older renderer captures under `output/before/`.

In [the light study](../game/studio.ts), `studio` and `studio-blue` differ only in the color of the reflector beyond the right edge of the starting view. Look at the shadow beside the right pedestal. The visible red back wall stays fixed. The [gallery](../output/compare.html) offers both wall colors with and without probes. Minor pixel variations can occur between captures even when the scene is unchanged.

The [Metal regression](../examples/gi_check.rs) uses a separate test scene with a movable opaque divider. Run `cargo run --release --locked --example gi_check` to measure off-camera color transfer before, during and after occlusion. [Platform parity](../output/parity.txt) compares the two default hybrid renderers at frame 32. [Moving sunlight](../output/sun-benchmark.txt) uses `--bench-sun` and changes the sun azimuth by 0.8 radians over a 180-frame orbit after warmup.

## Local reflection comparisons

For the chrome sphere, use `--scene chrome` for the default renderer and `--scene chrome --ssr` for the comparison image. Store the latter in `output/ssr/chrome.png`. The corresponding URLs are `/?scene=chrome&capture=1` and `/?scene=chrome&reflections=ssr&capture=1`. Keep DDGI enabled in both. The 17 terracotta fins in [the courtyard](../game/chrome.ts) are outside the camera's initial field of view. Their shadows appear in both captures. Look for the fins themselves in the sphere.

The [reflection regression](../examples/reflection_check.rs) measures a red versus blue panel reflected in a separate metal sphere. Run `cargo run --release --locked --example reflection_check` on macOS. [Orbit timings](../output/benchmark.txt) exclude initial capture during warmup. Compare against [the same build without the local map](../output/ssr/benchmark.txt) or [the moving sun test](../output/sun-benchmark.txt).

## Capture settings

[UE5 için kamera, ölçek, güneş ve yerel kayıt](UE5.md) · `npm run reference:pack` creates a single offline file, `output/Luma-UE5.html`, with both Three.js baselines and the Metal image. It contains no UE5 capture.

The engine uses metres, Y up and a right-handed coordinate system. Camera position is (1, 2.35, 6.85), focus (0, 0.96, 0) and vertical field of view 32 degrees at 16:9. The box has side length 1.8, center (−1.28, 0.9, 0) and yaw −0.57 radians. The sphere has diameter 1.96 at (1.23, 0.98, 0). The vector from the scene towards the sun is (−2.8, 3.3, 3.6). For a UE5 capture match these quantities after converting units and coordinate axes. Keep the engine version and exposure settings with the reference. No UE5 image is included.

The default and manually lit reference pages are served at /reference/three.html and /reference/three.html?lit=1 respectively. Capture them as output/playwright/three.png and output/playwright/three-lit.png. Three.js is used only for comparisons. Its MIT license is distributed with the npm package. The analytic AgX coefficients in the Luma display shader carry the MIT license in that source file.
