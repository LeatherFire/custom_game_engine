import type { Scene, Surface, Vec3 } from '../ts/engine'

// A small open-air sculpture gallery. All light comes from the sun and sky.
export default function studio(scene: Scene, reflector: Surface['color'] = '#c25130') {
  const plaster = { color: '#eee6d8', roughness: .83 } as const
  const clay = { color: '#c25130', roughness: .74 } as const
  const bronze = { color: '#c9985c', roughness: .31, metallic: .88 } as const
  const oak = { color: '#936141', roughness: .63 } as const
  const green = { color: '#244f4c', roughness: .5 } as const
  function box(material: Surface, position: Vec3, size: Vec3, yaw = 0) {
    scene.box({ ...material, position, size, yaw })
  }

  scene.camera({ position: [-.52, 1.73, 5.52], target: [.02, 1.08, 0], fov: 36 })
  scene.sun({ direction: [-3.75, 3.8, 2.25] })
  scene.ground({ size: 9.5, color: '#d4c9b5', roughness: .65 })

  // The only difference between the two trials is this off-screen wall.
  box({ ...clay, color: reflector }, [2.36, 1.655, 2.53], [.24, 3.31, 3.86], -.5)

  // The screen and skylight cast a moving pattern as the sun changes.
  box(plaster, [0, 2, -2.17], [9.4, 4, .3])
  box(plaster, [-4.43, 2, 0], [.33, 4, 4.36])
  box(plaster, [4.43, 2, -.43], [.33, 4, 3.44])
  box(oak, [-1.07, 3.425, 2.53], [7.22, .27, .19])
  box(plaster, [-4.36, 1.65, 2.53], [.39, 3.30, .42])
  for (let i = 0; i < 9; ++i) {
    box(oak, [-4.38 + i * .65, 3.68, .15], [.20, .24, 5.15])
  }

  // Recessed feature wall, bronze inlay and oak screen.
  box(clay, [-2.27, 2, -1.93], [4.08, 4, .23])
  scene.sphere({ ...bronze, position: [-2.46, 2.27, -1.785], size: [1.38, 1.38, .09] })
  box(bronze, [-.23, 2, -1.91], [.03, 4, .22])
  box(green, [2.33, 2, -1.99], [1.7, 4, .22])
  for (let i = 0; i < 19; ++i) {
    box(oak, [1.54 + i * .094, 2, -1.82], [.036, 4, .14])
  }

  // Steps along the rear wall.
  for (let i = 0; i < 3; ++i) {
    box(plaster, [0, .085 + i * .17, -1.49 - i * .155], [9.25, .17, 1.31 - i * .31])
  }

  function plinth(x: number, z: number, h: number, w: number) {
    scene.sphere({ ...bronze, position: [x, h, z], size: [.47, .075, .47] })
    box(bronze, [x, .032, z], [w - .09, .064, w - .09])
    box(plaster, [x, h * .5, z], [w, h - .12, w])
    box(bronze, [x, h - .048, z], [w - .035, .024, w - .035])
    box(plaster, [x, h - .018, z], [w, .036, w])
  }

  plinth(-1.06, .44, .63, 1.38)
  scene.sphere({ ...green, roughness: .34, metallic: .25, position: [-1.06, 1.272, .44], size: 1.24 })
  plinth(.31, -.21, 1.05, .85)
  for (let i = 0; i < 16; ++i) {
    box(plaster, [.31 + (i - 7.5) * .052, .525, .2225], [.032, .923, .024])
  }
  scene.sphere({ ...bronze, position: [.31, 1.467, -.21], size: .79 })
  plinth(1.68, 1.04, .565, 1.03)
  scene.sphere({ ...plaster, position: [1.68, 1.072, 1.04], size: .97 })
}
