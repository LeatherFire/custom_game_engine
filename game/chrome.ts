import type { Scene, Surface, Vec3 } from '../ts/engine'

// A chrome sculpture in an open courtyard. The terracotta colonnade is behind the viewer.
export default function chrome(scene: Scene) {
  const center: Vec3 = [0, 1.32, 0]
  const stone = { color: '#ebe4d5', roughness: .78 } as const
  const oak = { color: '#98623e', roughness: .57 } as const
  const brass = { color: '#c99b60', roughness: .29, metallic: .91 } as const
  const graphite = { color: '#233338', roughness: .56 } as const
  const clay = { color: '#de5028', roughness: .66 } as const
  function block(surface: Surface, position: Vec3, size: Vec3, yaw = 0) {
    scene.box({ ...surface, position, size, yaw })
  }

  scene.camera({ position: [.2, 2.73, 5.45], target: center, fov: 35.5 })
  scene.ground({ size: 18, color: '#c1b7a4', roughness: .59 })
  scene.sun({ direction: [-4.1, 3.86, 1.77] })

  // A single polished sphere on a stone slab and recessed brass foot.
  block(graphite, [0, .026, 0], [1.57, .052, 1.57], -.19)
  block(brass, [0, .072, 0], [1.68, .04, 1.68], -.19)
  block(stone, [0, .154, 0], [1.8, .124, 1.8], -.19)
  scene.sphere({ ...brass, position: [0, .217, 0], size: [.54, .066, .54] })
  scene.sphere({ position: center, size: 2.16, color: '#f0f3f6', roughness: .067, metallic: 1 })

  // Limestone stairs and a timber-lined recess along the far side of the courtyard.
  block(stone, [1.81, 2.5, -4.4], [8.7, 5, .48])
  block(graphite, [-4.5, 2.55, -5.8], [4, 5.1, .35])
  block(stone, [-5.28, 2.5, -3.36], [.6, 5, 5])
  block(stone, [-3.65, 3.59, -3.4], [3.3, 1.21, 3.5])
  for (let i = 0; i < 5; ++i) {
    block(oak, [-4.88 + .52 * i, 1.5, -5.43], [.51, 3, .28])
  }
  for (const x of [-3.665, -3.495]) {
    block(brass, [x, 1.31, -5.25], [.037, 1.18, .12])
  }
  for (let i = 0; i < 14; ++i) {
    const end = .055 + .39 * i
    block(stone, [(end + 5.65) / 2, .0885 + .177 * i, -3.16], [5.65 - end, .177, 2.05])
  }

  // A curved row of sunlit fins, visible from the starting view only in the metal.
  for (let i = -8; i <= 8; ++i) {
    const a = i * .18
    const x = Math.sin(a), z = Math.cos(a)
    block(clay, [6.15 * x, 2.12, 6.15 * z], [.43, 4.24, .67], a + .79)
    block(stone, [6.15 * x, 4.39, 6.15 * z], [1.14, .3, .89], a)
  }
}
