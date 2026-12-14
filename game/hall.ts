import type { Scene, Surface, Vec3 } from '../ts/engine'

// A gilt double helix in a stone sanctuary. Afternoon light
// enters through the clerestory on the left.
export default function hall(scene: Scene) {
  const stone = { color: '#9f9382', roughness: .83 } as const
  const slate = { color: '#37474a', roughness: .54 } as const
  const basalt = { color: '#222d32', roughness: .33 } as const
  const gold = { color: '#f4b65b', metallic: .91, roughness: .26 } as const
  const bronze = { color: '#ac6531', metallic: .76, roughness: .37 } as const
  const oak = { color: '#683626', roughness: .64 } as const
  const block = (material: Surface, position: Vec3, size: Vec3, yaw = 0) =>
    scene.box({ ...material, position, size, yaw })

  scene.camera({ position: [2.4, 1.58, 5.96], target: [-.57, 1.62, .33], fov: 39 })
  scene.sun({ direction: [-1, .55, -.77] })
  scene.ground({ size: 28, color: '#555650', roughness: .3 })

  // Closed roof and side walls. A band of narrow slots admits oblique light.
  block(slate, [0, 5.14, 1.8], [8, .35, 13.8])
  block(slate, [0, 2.5, 8.46], [8, 5.1, .32])
  block(stone, [0, 2.5, -4.65], [8, 5.1, .32])
  block(stone, [3.85, 2.5, 1.8], [.34, 5.1, 13.8])
  block(stone, [-3.85, .74, 1.8], [.34, 1.48, 13.8])
  for (let i = 0; i < 10; ++i) {
    const z = -3.85 + i * 1.35
    block(stone, [-3.85, 2.95, z], [.2, 4.11, .56])
    for (const x of [-3.63, 3.63]) {
      block(slate, [x, 2.5, z], [.27, 5, .31])
      block(basalt, [x, .24, z], [.56, .48, .59])
      block(bronze, [x, .49, z], [.57, .025, .6])
      block(basalt, [x, .54, z], [.46, .08, .49])
      block(bronze, [x * .962, 2.53, z], [.016, 3.94, .025])
    }
    block(oak, [0, 4.78, z], [7.3, .43, .38])
    block(bronze, [0, 4.55, z], [7.3, .033, .26])
  }
  for (const x of [-3.59, 3.59]) {
    block(slate, [x, .13, 1.8], [.25, .26, 13.2])
    block(stone, [x, 1.49, 1.8], [.37, .16, 13.2])
    block(bronze, [x, 1.399, 1.8], [.34, .024, 13.2])
  }

  for (let i = 0; i < 3; i++) {
    block(oak, [-3.94, 2.27 + i * 1.09, 1.8], [.12, .61, 13.2])
  }

  // Rear screens and inset brass edges.
  block(basalt, [0, 2.5, -4.33], [4.6, 5, .28])
  for (const side of [-1, 1]) {
    for (let i = 0; i < 12; i++) {
      const x = side * (1.93 + .133 * i)
      block(oak, [x, 2.5, -4.14], [.078, 5, .23], .24 * side)
    }
    block(bronze, [side * 1.81, 2.5, -4.17], [.025, 5, .055])
    block(bronze, [side * 1.98, .003, 1.8], [.016, .006, 13.2])
  }

  for (let i = 0; i < 9; i++) {
    block(basalt, [0, .0005, i * 1.45 - 4.25], [7.3, .002, .009])
  }

  // Broad steps with a shadow gap below the polished plinth.
  for (let i = 0; i < 3; ++i) {
    const side = 3.36 - .5 * i
    block(basalt, [0, .034 + i * .15, 0], [side - .09, .068, side - .09])
    block(slate, [0, .109 + i * .15, 0], [side, .082, side])
  }
  block(basalt, [0, .49, 0], [1.55, .08, 1.55])
  block(basalt, [0, .67, 0], [1.76, .28, 1.76])
  block(gold, [0, .826, 0], [1.78, .032, 1.78])
  block(basalt, [0, .882, 0], [1.78, .08, 1.78])

  // Two swept ribbons of gold surround a polished stone core.
  const layers = 76
  for (let i = 0; i < layers; i++) {
    const t = i / (layers - 1)
    const a = -.4 + 3.65 * t
    const radius = .18 + .57 * Math.sin(Math.PI * t)
    for (const sign of [-1, 1]) {
      const r = radius * sign
      block(gold, [r * Math.sin(a), .936 + .028 * i, r * Math.cos(a)],
        [.61, .028, .14], a)
    }
  }
  block(bronze, [0, 1.986, 0], [.059, .059, 1.48], 1.425)
  scene.sphere({ color: '#247d70', roughness: .18, metallic: .48, position: [0, 1.986, 0], size: .96 })
}
