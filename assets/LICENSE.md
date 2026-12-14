# Luma sample assets

- [Car Concept](car/LICENSE.md) by Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma adaptation with repacked textures, modified materials and UVs, and logos removed.
- [Aegean court](architecture/LICENSE.md) with Poly Haven textures.
- [Woodland](nature/LICENSE.md) with Poly Haven models and textures.
- [Daylight and reflections](sky/LICENSE.md) from the Kloofendal HDR panorama by Greg Zaal.

## Forest lake

[lakebed.glb](nature/lakebed.glb) combines original terrain and gravel geometry with the [Forest Ground 04](nature/LICENSE.md) PBR maps by Rob Tuytel and Rico Cilliers, distributed by Poly Haven under CC0 1.0. The maps are copied from `nature/floor.glb` and tinted with procedural vertex colors. [The generator](../scripts/lake-land.mjs) shares the height field with the [lake scene](../game/lake.ts). Rebuild from the project root with `node scripts/lake-land.mjs` using Node 25.

SHA-256 `4557e9549234202de1dda814bda5a9f1f291e1371e11ea8ec465b57a6f359ba1`

## Glass workshop

The geometry, ornaments and embedded textures in [still-life.glb](atelier/still-life.glb) were created procedurally for Luma. The project source contains the generator in `scripts/atelier.mjs`, the finish maps in `scripts/atelier-surfaces.mjs` and the draped textile in `scripts/atelier-cloth.mjs`. No third-party scene files, photographs or textures are embedded in this asset.

SHA-256 `1f604f9dddbb846ef58426bfffa65409059efedf071c5b79a6798c334f73b291`

## Lantern

`sample.glb` is an unmodified copy of [Lantern.glb](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/Lantern/glTF-Binary/Lantern.glb) from the Khronos glTF Sample Assets collection.

[Upstream credits](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/Lantern/README.md#legal)

- © 2017 Microsoft. Initial model by sbtron.
- © 2018 Frank Galligan. Draco compression for the separate compressed variant.

The asset is dedicated to the public domain under [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/legalcode).

SHA-256 `a79458c4b02d695187a952f23a63b8bf278e7bc3d316a3c2a314f2d6974181f1`
