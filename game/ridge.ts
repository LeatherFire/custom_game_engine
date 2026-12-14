import type { Scene } from '../ts/engine'
import { height } from './nature'

// The same pine spans foreground trees, the opposite hillside and the skyline.
// All distances and scales are ordinary scene data. The renderer chooses LOD.
export default function ridge(scene: Scene) {
  let seed = 0x4c17
  const random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296
  const between = (lo: number, hi: number) => lo + random() * (hi - lo)
  const ground = (x: number, z: number) => 3.2 * height(x / 3, z / 3)
  const plant = (name: string, x: number, z: number, size: number, sink = 0) =>
    scene.model('assets/nature/' + name + '.glb', {
      position: [x, ground(x, z) - sink, z], yaw: random() * Math.PI * 2, size,
    })

  scene.model('assets/nature/floor.glb', { size: [3, 3.2, 3] })
  scene.camera({ position: [1, 3.4, 10], target: [0, 4.15, -16], fov: 45 })
  scene.sun({ direction: [.94, .28, -.31], intensity: 1.25 })

  // Uneven bands of young pines on the distant ridges.
  for (let i = 0; i < 265; i++) {
    const z = between(-135, -47)
    const x = between(-.78, .78) * (10 - z)
    const growth = .5 + .5 * Math.cos(.15 * x + .08 * z)
    plant('pine', x, z, between(.13, .205) + growth * .08, .16)
  }
  for (let i = 0; i < 72; i++) {
    const x = between(-21, 21)
    plant('pine', x, between(-56, -23), between(.19, .42), .12)
  }
  for (let i = 0; i < 75; i++) {
    const z = between(-47, -8)
    const side = random() > .5 ? 1 : -1
    plant('pine', side * between(7, 15 - z * .55), z, between(.35, .95), .16)
  }
  for (const [x, z, s] of [[-5, 1, 1.3], [7, -2, 1.12], [-7, -8, .67], [5, -12, .48]] as const) {
    plant('pine', x, z, s, .1)
  }
  for (let i = 0; i < 24; i++) {
    plant('stone', between(-9, 10), between(-14, 6), between(.38, 1.9), .22)
  }
  for (let i = 0; i < 170; i++) {
    const z = between(-9, 8)
    const x = between(-8, 9)
    if (Math.abs(x - 2) < 1.5) continue
    plant(i % 3 === 0 ? 'fern' : 'grass', x, z, between(.9, 2.7))
  }

  // Small groups on successive spurs break up the distant skyline.
  for (let i = 0; i < 23; i++) {
    const cx = between(-37, 37)
    const cz = between(-151, -66)
    for (let j = 0; j < 9; j++) {
      plant('pine', cx + between(-8, 8), cz + between(-5, 5), between(.126, .239), .16)
    }
  }
  for (let i = 0; i < 130; i++) {
    const z = between(-18, 4)
    const x = between(-11, 11)
    if (Math.abs(x - 2 + z * .1) < 1.8) continue
    plant(i % 5 ? 'grass' : 'fern', x, z, between(1.4, 3.2))
  }
}
