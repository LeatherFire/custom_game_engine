<h1 align="center">Luma Engine</h1>

<p align="center">
  A 3D game engine in Rust and wgpu for Apple Silicon and the web.<br>
  Write your game in TypeScript or Rust. Run the same project on Metal and WebGPU.
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#inside-a-frame">Inside a frame</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contribute</a> ·
  <a href="README.tr.md"><strong>Türkçe</strong></a>
</p>

[![Luma rendering colored glass, reflections, ceramics and fabric in the workshop](docs/images/glass.jpg)](game/atelier.ts)

*Glass workshop · [Scene source](game/atelier.ts) · [How the scene was built](assets/LICENSE.md#glass-workshop) · Run `npm run dev -- --scene atelier-detail`*

Luma starts with a small scene API. Add a sun, a floor and two shapes and the renderer takes care of exposure, shadows, indirect light and reflections. Swap in a glTF model or build a game in a separate folder without editing the engine.

**[Developer Preview 3.1](#developer-preview-3).** The native editor runs on macOS. The browser runs games. Create, run, inspect and package independent projects in the editor or with the same CLI. APIs may change. [Measurements](output/live/README.md) are hardware-specific, and 1080p60 on an M1 MacBook remains an open target.

## Quick start

On an Apple Silicon Mac, install Xcode Command Line Tools, Git LFS, Rust via rustup and Node.js with npm. Tested with Rust 1.93.1 and Node 25.9.0.

```sh
git lfs install
GIT_LFS_SKIP_SMUDGE=1 git clone https://github.com/LeatherFire/custom_game_engine.git
cd custom_game_engine
npm ci
npm run editor
```

This skips roughly 1.7 GiB of reference images and videos. The engine and sample assets are included. Run `git lfs pull` for the full gallery and evidence checks.

**Projects** opens first. Start from a template, drop a folder with `Game.json` or choose **Sample scenes**. Select **Mac** or **WebGPU** to play. **Both → Diagnose** checks both targets and shows the latest TypeScript frames side by side.

[![The Luma project center with four starter templates and eight sample scenes](docs/images/projects.jpg)](output/project-center/README.md)

[![The native Luma editor with the viewport, outliner, inspector and content browser](docs/images/editor.jpg)](output/studio/README.md)

*In a sample scene, drag a shape, rigid model or [light](output/lights/README.md) from Content → Models. Press ⌘D to duplicate, ⌘Z to undo, ⌘↩ to play and ⌘⇧P to return to Projects. [Editor controls](GUIDE.tr.md#luma-editor) · [Adapted Car Concept](assets/car/LICENSE.md) by Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).*

**[Set up your workspace](output/studio/README.md)** · Press ⌘K to search settings in English or Turkish. Double-click an object in the Outliner to frame it, edit its material in Details and Shift-click another object to align the nearest bounding corners. ⇧⌘1 saves a view, ⌘1 recalls it. Press F2 to name a selection, then [filter lights by shadow status](output/studio/outliner/README.md). These edits stay in the sample workspace.

### Night Shift · Room 16

[![Night Shift rendered by Luma. The city lights a rain-streaked porthole, a bed and a workstation beside a suit of armour.](docs/images/night.jpg)](output/night/README.md)

Open **[Project Center → Sample scenes → Night Shift 16](output/night/editor-en.png)**. The first card opens the room in edit mode. Select the armour in the Outliner, move it or adjust a light. To open the scene directly from the source tree, run the following command.

```sh
npm run editor -- --scene night
```

Press **⌘↩** to preview the scene. Walk with **WASD**, drag to look around and click objects to use them. Find four views and a camera tour under **Content → Scenes**. Preview 3.1 predates this scene.

[48-second Metal film](output/night/night.mp4) · [Metal and WebGPU frames](output/night/README.md) · [Camera and focus pulls](game/night-camera.ts) · [Models, cloth and lighting](scripts/night/README.md) · [Asset credits](assets/night/LICENSE.md)

### Explore two rooms

| Garden Room | Listening Room |
|---|---|
| [![Daylight across a woven rug and green armchair](docs/images/loft.jpg)](output/interiors/metal-loft.png) | [![Record console and armchair framed by walnut shelves](docs/images/listening.jpg)](output/local-shadows/rooms/metal-listening-on.png) |

Run `npm run editor -- --scene loft` or `npm run editor -- --scene listening`. Select a chair and press **⌘B** to find its model in Content. Drag another copy into the scene. Its transform and material settings stay independent.

To see how lighting changes the room, select **Point light #L14** and switch **Cast shadows** off and on. The chair casts a shadow on the rug. The inspector shows how many atlas faces the light uses. Games opt in with `shadow: true` in TypeScript or `.shadow(true)` in Rust. [Compare both renderers](output/local-shadows/README.md)

Choose **New project → Two Rooms** or run `npm run room:demo -- "../Two Rooms" --lang ts`. Use `--lang rust` for Rust. From the new folder, run `node luma.mjs run` and choose **English**. Turn the sun, switch rooms and toggle shadows. Press Esc to hide the controls and click to bring them back.

[TypeScript](scripts/interiors/demo.ts) · [Rust](scripts/interiors/demo.rs) · [Playtest](output/preview-3/rooms/README.md) · [Metal and WebGPU captures](output/interiors/README.md) · [Model sources](scripts/interiors/models.mjs)

### Play Shore Watch

[![A hiker and a brass pine marker on a timber pier in Luma](docs/images/shore.jpg)](output/trail/README.md)

Follow the boardwalk, find three signs and meet the keeper. This is a standalone TypeScript game. From the engine folder, run the following commands.

```sh
npm run trail:demo -- "../Shore Watch"
cd "../Shore Watch"
node luma.mjs run
```

Choose **English** in the menu. Walk with WASD, drag to look around and click a nearby marker. Escape pauses. Your last checkpoint survives a restart. Mac and browser saves are separate.

[Game source](scripts/trail/src/main.ts) · [Scene](scripts/trail/src/shore.ts) · [Metal and WebGPU tests](output/trail/README.md)

### Make a game

Run these commands from the engine folder. Use `--lang rust` for a separate Cargo project.

```sh
npm run luma -- create "../First Light" --lang ts
cd "../First Light"
node luma.mjs run
```

Use WASD to roll the copper ball onto the blue square. Edit `src/main.ts` to see changes live. Rust games rebuild from `src/lib.rs`. Try replacing the TypeScript entry point with this scene.

```ts
import type { Scene } from 'luma'

export default function start(scene: Scene) {
  scene.sun()
  scene.ground()
  scene.box({ position: [-1.28, 0.9, 0], size: 1.8, yaw: -0.57 })
  scene.sphere({ position: [1.23, 0.98, 0], size: 1.96 })
}
```

### Run on WebGPU

Install the WebAssembly target and matching CLI once. From the game folder, run the web player in a WebGPU browser such as Chrome.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
node luma.mjs run --platform web
```

| In your game folder | Result |
|---|---|
| `node luma.mjs diagnose --platform both` | TypeScript errors, scene inventory and frame captures. Rust currently checks compilation only. |
| `node luma.mjs run --frame-gen` | Opt in to [MetalFX frame interpolation](output/metalfx/README.md) on supported Macs. Off by default. [Real game updates can slow down.](output/metalfx/repeat/README.md) |
| `node luma.mjs package` | A locally signed macOS app and a web build. The editor stays separate. |

[Project layout and packaging](roadmap/PROJECTS.md) · [Rust game](games/amber/README.md) · [Playable menu example](output/ui/README.md)

## Developer Preview 3

**[3.1 release notes](output/preview-3/update/README.md)** · The editor now shows shadow allocation beside each light and interior previews for both unfurnished rooms. The five game projects keep the same sources.

Build the Apple Silicon kit from a Git checkout after [setting up WebGPU](#run-on-webgpu). The packager uses the current commit. Local edits stay out of the archive.

```sh
npm run preview:doctor
npm run preview -- "../Luma Releases"
```

Open the resulting **Luma-0.1.0-preview.3.1-macos-arm64** folder. Run `node verify.mjs` before editing. Launch **Luma Editor** or **Kıyı Nöbeti** from `Mac`. Run `node start.mjs` to try the five web builds. The editable games in `Games` use the adjacent `Engine` folder. The Mac apps are ad hoc signed and have no Apple notarization.

[Preview 3 tests](output/preview-3/README.md) · [Preview 2 archive](output/preview-2/README.md) · [Project center tests](output/project-center/README.md) · [Preview 1 archive](output/preview/README.md) · [Setup and controls](scripts/preview/files/README.md) · [Build and verification details](roadmap/PROJECTS.md#j07--geliştirici-önizlemesi)

## Inside a frame

| | | |
|:---:|:---:|:---:|
| [![Two cranes reflected in a pond](src/editor/previews/flight.jpg)](game/flight.ts) | [![Rocky beach at sunset](src/editor/previews/sea.jpg)](game/sea.ts) | [![A hiker on stone steps](src/editor/previews/walk.jpg)](game/walk.ts) |
| [Skeletal animation](output/animation/README.md) | [Waves and shoreline](output/sea/README.md) | [Character movement](output/character/README.md) |

1. **Game code** updates a [TypeScript scene](ts/engine.ts) or issues [Rust commands](src/game.rs). JavaScriptCore on macOS and JavaScript in the browser send changes in one packet per frame.
2. **Simulation** advances [Rapier physics](output/physics/README.md), animation and [spatial audio](output/sound/README.md). The engine shares mesh data across instances and keeps separate animation clocks.
3. **Rendering** uses [one Rust renderer](src/renderer.rs) and WGSL shaders on both targets. Shadow cascades, probe lighting, screen-space effects and local reflections share the same scene. The Quality profile keeps the requested resolution.
4. **Diagnostics** let developers and coding agents inspect [API types](output/diagnostics/capabilities.json), [scene reports](output/diagnostics/README.md) and [model issues](output/models/README.md). [Read-only MCP](scripts/mcp/README.md) connects to one explicitly shared editor scene or one project's existing reports. Images require a separate request.

**Animation example** · [Two hikers, one rig](game/animator.ts). One hiker interrupts a walk to wave while the other stays idle. [Compare the Metal and WebGPU captures](output/animator/README.md).

## Help build Luma

Try the starter game on a second Mac, compare the same scene in Chrome, or share a small glTF file that renders incorrectly. Include your hardware, exact command and expected result. Please share only assets you can redistribute.

[Open an issue](https://github.com/LeatherFire/custom_game_engine/issues/new) · [Contribution guide](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Full guide in Turkish](GUIDE.tr.md) · [Feature comparison](roadmap/unreal/README.md)

## License

Luma source code is licensed under [MPL 2.0](LICENSE). Separate game files containing no MPL-covered code can keep their own license. When shipping Luma, provide access to the corresponding covered sources, including modifications. See [NOTICE](NOTICE) and the [Mozilla FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/).

[Sample assets](assets/LICENSE.md) · [Model credits](output/models/sources.md) · [Material tests](output/scattering/README.md) · [Third-party notices](licenses/) · [AgX attribution](src/screen/display.wgsl)
