import type { Scene, Surface, Vec3 } from '../ts/engine'

// An open hilltop observatory. Only the sun direction changes at dusk.
export default function sky(scene: Scene, sunset = false) {
  const stone = { color: '#d9cdaf', roughness: .74 } as const
  const graphite = { color: '#28333a', roughness: .48 } as const
  const brass = { color: '#c49154', roughness: .27, metallic: .87 } as const
  const oak = { color: '#8c5132', roughness: .63 } as const
  function block(surface: Surface, position: Vec3, size: Vec3, yaw = 0) {
    scene.box({ ...surface, position, size, yaw })
  }

  scene.camera({ position: [0, 1.27, 7.32], target: [0, 2.49, 0], fov: 45 })
  scene.sun({ direction: sunset ? [.192, .106, -.981] : [5.6, 5.8, 1.1] })
  scene.ground({ size: 16, color: '#6c6962', roughness: .39 })
  block(graphite, [0, -.61, 0], [15.95, 1.2, 15.95])

  // The polished globe sits at the centre of a brass compass scale.
  const x = -2.04
  block(graphite, [x, .062, 0], [2.34, .124, 2.34], -.14)
  block(brass, [x, .135, 0], [2.36, .022, 2.36], -.14)
  block(stone, [x, .212, 0], [2.48, .132, 2.48], -.14)
  scene.sphere({ ...brass, position: [x, .276, 0], size: [.67, .084, .67] })
  scene.sphere({ color: '#e6e2d6', position: [x, 1.378, 0], size: 2.13, metallic: 1, roughness: .078 })
  for (let i = 0; i < 96; i++) {
    const a = 2 * Math.PI * i / 96
    const r = 2.35
    block(brass, [x + r * Math.sin(a), .002, r * Math.cos(a)], [.026, .004, i % 8 === 0 ? .36 : .105], a)
  }

  // Long stone canopy with a recessed timber soffit and a louvred windbreak.
  for (const dx of [-1, 1]) {
    block(stone, [5.67 + dx, .2, -2.45], [.22, .40, .68])
  }
  for (let i = 0; i < 5; i++) {
    block(oak, [5.67, .445, -2.78 + i * .166], [3.5, .09, .152])
  }
  for (let i = 0; i < 19; i++) {
    block(oak, [5.14 + .132 * i, 1.24, -4.04], [.072, 2.48, .32], -.44)
  }
  block(graphite, [5.76, 2.51, -3.2], [3.94, .06, 2.12])
  for (let i = 0; i < 11; i++) {
    block(oak, [5.76, 2.454, -4.155 + i * .19], [3.9, .052, .178])
  }
  block(stone, [5.76, 2.63, -3.2], [4.2, .18, 2.38])
  block(stone, [7.39, 1.24, -2.86], [.26, 2.48, 1.44])

  // Broad hill profiles staggered in depth to separate the layers of haze.
  const hills = [
    [-38, 5.7, -78, '#657384'],
    [35, 5.9, -70, '#586876'],
    [-24, 2.1, -59, '#485b67'],
    [17, 1.43, -48, '#364749'],
    [-5, -1.58, -34, '#304441']
  ] as const
  for (const [x, y, z, color] of hills) {
    scene.sphere({ color, roughness: .96, metallic: 0, position: [x, y - 8, z], size: [90, 16, 14] })
  }
}
