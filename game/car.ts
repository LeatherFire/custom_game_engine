import type { Scene } from '../ts/engine'

export default function car(scene: Scene) {
  scene.sun()
  scene.ground({ color: '#555755', roughness: .72 })
  const car = scene.model('assets/car/concept.glb')
  scene.camera({ position: [4.7, 1.65, 4.9], target: [0, .76, .16], fov: 29 })

  // Paint belongs to this instance and resets together with it on hot reload.
  const painted = new Set<number>()
  scene.onUpdate(() => {
    const hit = scene.pick()
    if (!hit || hit.model !== car) return
    const clear = painted.has(hit.node)
    hit.setColor(clear ? null : '#005fb8')
    if (clear) painted.delete(hit.node)
    else painted.add(hit.node)
  })

  // Sunlit courtyard bordered by slatted walls.
  const steel = { color: '#252728', roughness: .41, metallic: .7 } as const
  const copper = { color: '#ae7850', roughness: .53, metallic: .61 } as const
  const travertine = { color: '#9b9281', roughness: .81 } as const
  scene.box({ ...steel, position: [-4.8, 2, 0], size: [.38, 4, 16] })
  scene.box({ ...steel, position: [0, 2, -5.4], size: [16, 4, .38] })
  for (let i = 0; i < 42; i++) {
    scene.box({ ...copper, position: [-4.43, 1.6, i * .25 - 5], size: [.27, 3.2, .067] })
  }
  for (let i = 0; i < 8; i++) {
    scene.box({ ...travertine, position: [i * 2 - 4, 1.58, -4.44], size: [1.978, 3.16, .24] })
  }
  scene.box({ ...steel, position: [0, 3.4, -4], size: [14, .6, 3.2] })
  scene.box({ ...steel, position: [-4.1, .12, 0], size: [1, .24, 18] })
}
