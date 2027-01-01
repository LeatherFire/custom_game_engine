<h1 align="center">Luma Engine</h1>

<p align="center">
  A 3D game engine in Rust and wgpu for Apple Silicon and the web.<br>
  Write your game in TypeScript or Rust. Run the same project on Metal and WebGPU.
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#drive-the-circuit">Drive the circuit</a> ·
  <a href="#inside-a-frame">Inside a frame</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contribute</a> ·
  <a href="README.tr.md"><strong>Türkçe</strong></a>
</p>

[![Luma rendering colored glass, reflections, ceramics and fabric in the workshop](docs/images/glass.jpg)](game/atelier.ts)

*Glass workshop · [Scene source](game/atelier.ts) · [How the scene was built](assets/LICENSE.md#glass-workshop) · Run `npm run dev -- --scene atelier-detail`*

Luma starts with a small scene API. Add a sun, a floor and two shapes and the renderer takes care of exposure, shadows, indirect light and reflections. Swap in a glTF model or build a game in a separate folder without editing the engine.

**[Build from source](#quick-start)** for editable project scenes and vehicles. [Developer Preview 3.1](#developer-preview-3) predates both features. The native editor runs on macOS. The browser runs games. Create, run, inspect and package independent projects in the editor or with the same CLI. APIs may change. [Measurements](output/live/README.md) are hardware-specific, and 1080p60 on an M1 MacBook remains an open target.

## Quick start

On an Apple Silicon Mac, install Xcode Command Line Tools, Git LFS, Rust via rustup and Node.js with npm. Tested with Rust 1.93.1 and Node 25.9.0.

```sh
git lfs install
GIT_LFS_SKIP_SMUDGE=1 git clone https://github.com/LeatherFire/custom_game_engine.git
cd custom_game_engine
npm ci
npm run editor
```

This skips roughly 2.6 GiB of reference images and videos. The engine and sample assets are included. Run `git lfs pull` for the full gallery and evidence checks.

**Projects** opens first. Start from a template, drop a folder with `Game.json` or choose **Sample scenes**. Select **Mac** or **WebGPU** to play. **Both → Diagnose** checks both targets and shows the latest TypeScript frames side by side.

[![Searchable sample scenes in the native project center](docs/images/projects.jpg)](output/workbench/README.md)

Choose **Sample scenes → Regent LX**, **Luma Circuit**, **Pier 07** or **Scene Studio**. Your first visit creates a local project. Open it again to keep working on your copy. **New project** offers eight templates, including TypeScript and Rust variants.

| In the editor | What to try |
| --- | --- |
| [Code](output/workbench/README.md#kod-yazma) | Edit `src/main.ts` or `src/lib.rs`. Press ⌘J for completion or F12 for the definition. In trusted projects the language services run locally. Rust needs `rustup component add rust-analyzer rust-src`. |
| [Input](roadmap/PARITY.md#u06--adlandırılmış-eylemler) | Bind keys, mouse buttons and gamepad controls in `Game.json`. Read `input.bindings("steer")` for the labels to show in your game. |
| [Scatter · PCG](output/workbench/README.md#kuraldan-harita-nesneleri-üretme) | Choose models in Content, draw a line or area and preview the spacing, slope and exclusion zones. Apply the group in one undo step. |
| [Linked prefabs](output/prefabs/README.md) | Save a selection under **Content → Prefabs**, then drag it into another scene in the project. Preview updates and keep local edits. Games run from the saved scene even if the prefab file is missing. |
| [Selection rules](output/rules/README.md) | Open the bookmark in the scene tree and choose **Rules → New rule**. Combine type, name or ID, parent and collision. Preview the matches and select them. Reusing the rule includes newly placed objects. |
| [Saved selections](output/sets/README.md) | Select objects across branches, then use the bookmark beside the scene search field. Click a list to recall it, **+** to extend your selection or **…** to edit its members. Lists stay on this Mac, per project and scene. |
| [Visibility and selection locks](output/visibility/README.md) | Use the eye to hide a branch or the lock to keep it visible while placing objects on it. The editor remembers each project scene on this Mac. Click the counter above the icons to reset both. |
| [Box select and isolate](output/area/README.md) | In a project scene, press **B** and drag around objects. **Select through** includes objects behind other objects. **I** isolates the selection and its children. Press **I** again to restore the previous view. |
| [Multi-selection](output/selection/README.md) | ⌘-click objects in the viewport or Shift-click a range in the tree. Move them together, or set one shared field in **Details**. A dash marks mixed values. ⌘Z undoes the whole drag. |
| [Collision](output/assembly/README.md) | Drag a cube into the path of a vehicle. New cubes and spheres start **Fixed**. Use **Details → Collision** on existing shapes, then toggle **Collision** in the viewport to see the bounds. |
| [Project scenes](output/workbench/README.md#proje-ve-sahne) | Press ⌘O to filter the scenes in your project. Pick a row or press Enter. ⌘⇧P opens the Project Center. |
| Play and Run | **Play** previews the current scene. **Code → Run** starts your project with its own gameplay code. |

[![The native Luma editor with the viewport, outliner, inspector and content browser](docs/images/editor.jpg)](output/studio/README.md)

*In a sample scene, drag a shape, rigid model or [light](output/lights/README.md) from Content → Models. Press ⌘D to duplicate, ⌘Z to undo, ⌘↩ to play and ⌘⇧P to return to Projects. [Editor controls](GUIDE.tr.md#luma-editor) · [Adapted Car Concept](assets/car/LICENSE.md) by Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).*

**[Set up your workspace](output/studio/README.md)** · Press ⌘K to search settings in English or Turkish. Double-click an object in the Outliner to frame it, edit its material in Details and Shift-click another object to align the nearest bounding corners. ⇧⌘1 saves a view, ⌘1 recalls it. Press F2 to name a selection, then [filter lights by shadow status](output/studio/outliner/README.md). These edits stay in the sample workspace.

### Drive the circuit

[![Regent LX on the Metal studio set](docs/images/regent.jpg)](output/vehicles/regent/metal-hero.png)

**Regent LX · 2001** is a rear-wheel-drive sedan built for Luma. Create a **Regent LX** project in TypeScript or Rust. It opens on a [flat, fog-free grid](output/vehicles/index.html#regent-grid) with two-metre squares. Open **Edit scene / main**, select the sedan and enter **Studio**. Try **Engine**, **Cabin**, **Section** and **Rolling chassis**. Use **Play → Driver** to see the steering wheel, speedometer and gear marker react to the drive. The camera moves with the chassis. **Details → Center** restores your view while you drive. Open the hood, trunk or any door with **Body panels**.

| [![Regent interior](docs/images/regent-room.jpg)](output/vehicles/regent/metal-room.png) | [![Engine and running gear](docs/images/regent-chassis.jpg)](output/vehicles/regent/metal-chassis.png) |
| --- | --- |
| [Drive from the cabin](output/vehicles/regent/regent.mp4) | [Watch the studio tour](output/vehicles/regent/showcase.mp4) · [Build the Blender project](scripts/vehicles/sedan/README.md#blenderda-açma) |

```sh
npm run sedan:demo -- "../Regent" --lang ts
npm run editor -- --document "../Regent/scenes/main.luma.scene.json"
```

[Vehicle guide](scripts/vehicles/sedan/README.md) · [Captures and test results](output/vehicles/regent/README.md) · [TypeScript](scripts/vehicles/regent.ts) · [Rust](scripts/vehicles/regent.rs)

**Luma Circuit** puts two cars on the same course. Engine pitch follows RPM, tyres respond to slip, and brake and reverse lamps change independently on each car.

| [![Kora off-road racer on Metal](docs/images/kora.jpg)](output/vehicles/kora-hero.png) | [![Vela GT road coupe on Metal](docs/images/vela.jpg)](output/vehicles/coupe-hero.png) |
|:---:|:---:|
| **Kora 4×4** · [Rear suspension](output/vehicles/kora-shock.png) | **Vela GT** · [Wheel and brake](output/vehicles/coupe-rim.png) |
| [![Kora spring, damper, drive shaft and control arms](docs/images/suspension.jpg)](output/vehicles/kora-back.png) | [![Vela wheel and brake assembly](docs/images/wheel.jpg)](output/vehicles/coupe-back.png) |

Choose **New project → Luma Circuit** and **Edit scene / main**. Select a car and open **Studio** to inspect the wheels, steer and orbit. Press **Stop** to return to the track. Press **Play** to drive. W accelerates, A and D steer, S brakes and reverses. Use the left arrow to brake and the right arrow for the handbrake. Take Kora down the right lane for the wet strip, bumps and jump.

```sh
npm run vehicle:demo -- "../Circuit" --lang ts
npm run editor -- --document "../Circuit/scenes/main.luma.scene.json"
```

[Studio film](output/vehicles/studio.mp4) · [Track film](output/vehicles/circuit.mp4) · [Suspension at ¼ speed](output/vehicles/travel.mp4) · [32 driving tests](output/vehicles/README.md) · [TypeScript](scripts/vehicles/game.ts) · [Rust](scripts/vehicles/game.rs) · [Rebuild the cars in Blender](scripts/vehicles/README.md#blenderda-açma)

*Rendered in Luma. Vela GT adapts [Car Concept](assets/vehicles/LICENSE.md) by Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Kora and the circuit are original Luma assets.*

**Project Center → Sample scenes → Damage Lab** has 24 editable scenes across three cars. Use **⌘O** to open `multi`, `vela-multi` or `kora-multi`. Press **Play** and let the eight balls strike both sides. Select a **Body marks** entry to inspect [folds, exposed primer and bare metal](output/impact/folds/README.md). Each damaged body part stores up to 12 marks. Deep impacts pull the local collision boundary inward.

Try the [cooling failure test](output/impact/systems/README.md). Open `mechanics` in a fresh project. Hold **W** against the blue barrier and watch temperature rise and power drop. Reset the car and release **W** on impact. The same damage now develops more slowly.

Try [the rails and falling loads](output/impact/playground/README.md) too. Hold **W** in `left` or `right`. The `side`, `roof` and `glass` tests run automatically. **Stop → Play** resets the whole test. If an older sample lacks `multi`, choose **New project → Damage Lab** in a fresh folder.

With either driving project open, press **⌘O**, type `impact`, then press Enter. Choose **Play** and drive into the striped barrier. A [dented hood](output/impact/dents/README.md) keeps its folds and paint wear after separating. Loose parts collide with vehicles and each other. Compare [a Regent that lost its hood and still runs](output/impact/partial-regent-76.png) and [an engine shut down by a severe hit](output/impact/metal-regent.mp4). [Drag in the viewport](output/handling/drag/orbit.mp4) to look around and scroll to zoom. [How the damage model works](roadmap/VEHICLES.md#r08--çarpışma-hasarı) · [Frame timing and steering](output/handling/README.md)

For a closer look at [glass, lights and bumper damage](output/impact/fracture/README.md), try the Regent LX at about 50 km/h. Press **C** for the driver's view and **R** to clear the damage. The same material conventions work on your own models.

[Tyre pressure, rim damage and toe](output/impact/wheels/README.md) affect handling. In **Play**, select a wheel to inspect its readings. Choose **Wheel → Side view** to see the contact patch. TypeScript and Rust games can use the same values for their own warnings.

### Edit a game scene

**Scene Studio** starts with a furnished room. Move one chair, regroup objects, change the lights, review the diff and save. The editor and game share [one versioned JSON document](scripts/scenes/README.md). The game loads it during setup with `scene.load('main')` in TypeScript or `commands.load("main")?` in Rust. Run the project to try the scripted interactions. [See the edit in both builds](output/scenes/README.md).

### Pier 07

[![Pier 07 in the Line preset, captured from the WebGPU game](docs/images/pier.jpg)](output/styles/ts/line-street.png)

Select the camera and open **Details → Visual style**. Try Standard, Line and Print on the [same street](output/styles/README.md). Change the outline, tone count and palette. The camera owns the style, so the game HUD stays legible. [Editable scene](scripts/pier/create.mjs) · [Original street assets](assets/pier/LICENSE.md) · [Vela GT model credits](assets/vehicles/LICENSE.md)

### Night Shift · Room 16

[![Night Shift rendered by Luma. The city lights a rain-streaked porthole, a bed and a workstation beside a suit of armour.](docs/images/night.jpg)](output/night/README.md)

Open **[Project Center → Sample scenes → Night Shift 16](output/night/editor-en.png)**. Look under **Engine scenes** or search for the room by name. Select the armour in the Outliner, move it or adjust a light. To open the scene directly from the source tree, run the following command.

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
2. **Simulation** advances [Rapier physics](output/physics/README.md), [120 Hz vehicle dynamics](src/physics/vehicle.rs), animation and [spatial audio](output/sound/README.md). The engine shares mesh data across instances and keeps separate animation clocks.
3. **Rendering** uses [one Rust renderer](src/renderer.rs) and WGSL shaders on both targets. Shadow cascades, probe lighting, screen-space effects and local reflections share the same scene. The Quality profile keeps the requested resolution.
4. **Diagnostics** let developers and coding agents inspect [API types](output/diagnostics/capabilities.json), [scene reports](output/diagnostics/README.md) and [model issues](output/models/README.md). [Read-only MCP](scripts/mcp/README.md) connects to one explicitly shared editor scene or one project's existing reports. Images require a separate request.

**Animation example** · [Two hikers, one rig](game/animator.ts). One hiker interrupts a walk to wave while the other stays idle. [Compare the Metal and WebGPU captures](output/animator/README.md).

## Help build Luma

Try the starter game on a second Mac, compare the same scene in Chrome, or share a small glTF file that renders incorrectly. Include your hardware, exact command and expected result. Please share only assets you can redistribute.

[Open an issue](https://github.com/LeatherFire/custom_game_engine/issues/new) · [Contribution guide](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Full guide in Turkish](GUIDE.tr.md) · [Feature comparison](roadmap/unreal/README.md)

## License

Luma source code is licensed under [MPL 2.0](LICENSE). Separate game files containing no MPL-covered code can keep their own license. When shipping Luma, provide access to the corresponding covered sources, including modifications. See [NOTICE](NOTICE) and the [Mozilla FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/).

[Sample assets](assets/LICENSE.md) · [Model credits](output/models/sources.md) · [Material tests](output/scattering/README.md) · [Third-party notices](licenses/) · [AgX attribution](src/screen/display.wgsl)
