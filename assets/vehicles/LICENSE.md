# Luma Circuit

## Vela GT

The Vela GT body in `coupe.glb` adapts [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) by Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/legalcode) applies to the adaptation. The source credits Unity Fan's [CC0 concept](https://sketchfab.com/3d-models/free-concept-car-004-public-domain-cc0-4cba124633eb494eadc3bb0c4660ad7e). No endorsement is implied.

Luma removed the logos, selected carmine paint, adjusted materials, UVs and filtering, repacked textures, aligned the forward axis, reshaped the arches and replaced the original rigid running gear. A new aero kit adds intake surrounds, a splitter, side skirts, rear grille, segmented brake and reverse lamps, lettering, exhausts, diffuser and wing. The original logos and trademarks are excluded by the [source license](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept/LICENSE.md).

The Luma Circuit template separates the shell, hood and both doors with their original textures and transforms into `coupe-shell.glb`, `coupe-hood.glb`, `coupe-door-left.glb` and `coupe-door-right.glb` for impact damage. These four adaptations retain the same Car Concept attribution and CC BY 4.0 licence.

Keep the credit, changes, source and license link when redistributing the adapted car, including renders or videos of the car.

## Luma originals

The wheel, rotor and paired calipers (`coupe-wheel.glb`, `coupe-brake.glb`, `coupe-brake-alt.glb`), Kora 4×4 (`kora.glb`, `kora-wheel.glb`, `kora-upright.glb`, `kora-upright-alt.glb`), the seven suspension and drive parts (`kora-lower.glb`, `kora-upper.glb`, `kora-toe.glb`, `kora-cv.glb`, `kora-damper.glb`, `kora-piston.glb`, `kora-spring.glb`) and the circuit meshes, stencils and materials are original Luma work under [MPL 2.0](https://www.mozilla.org/MPL/2.0/). Both cars use the same half-shaft model. The editable sources are in [scripts/vehicles](https://github.com/LeatherFire/custom_game_engine/tree/main/scripts/vehicles), with [shared mesh utilities](https://github.com/LeatherFire/custom_game_engine/tree/main/scripts) in the same repository. No Epic Games assets or code are included.

The separate Kora shell, bonnet, light bar, mirrors and wing in generated projects are also original Luma parts made by splitting the authored groups in `kora.glb`. Their geometry and materials retain the licence above.

## Sound effects

The six mono WAV files in `assets/vehicles/audio` are original Luma sound effects under [MPL 2.0](https://www.mozilla.org/MPL/2.0/). The [source generator](https://github.com/LeatherFire/custom_game_engine/blob/main/scripts/vehicles/audio.mjs) synthesizes the two engines, tyre scrub and suspension impact. It uses no sampled recordings or music.

## Regent LX · 2001

The meshes, materials, artwork and two synthesized engine loops under
`assets/vehicles/regent` are original Luma work under [MPL 2.0](https://www.mozilla.org/MPL/2.0/).
The body, interchangeable grilles, wire wheels, cabin, instruments and running
gear were modeled using visual guides supplied for this project.
No photographs are included or mapped onto the vehicle. The emblem, model name
and sound design are fictional. The sedan shares the original tyre and impact
effects described above. The metric test surface in `checker.glb` is original
Luma geometry and artwork under MPL 2.0. The [generator](https://github.com/LeatherFire/custom_game_engine/blob/main/scripts/vehicles/checker.mjs)
constructs its repeating texture and geometry without external images. The [model source](https://github.com/LeatherFire/custom_game_engine/tree/main/scripts/vehicles/sedan)
and [audio source](https://github.com/LeatherFire/custom_game_engine/blob/main/scripts/vehicles/audio.mjs)
are available with the engine.
