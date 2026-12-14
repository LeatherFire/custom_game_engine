import type { Scene } from '../ts/engine'

// Same height field used when modelling floor.glb. The path bends between
// the near rocks, then curves back into the stand of pines.
const trail = (z: number) => 0.92 + 1.44 * Math.sin(z * 0.59)
export function height(x: number, z: number) {
  const { sin, cos, abs, hypot, min, max } = Math
  const rim = min(1, max(0, (abs(x - trail(z)) - 0.48) / 2.1))
  const slope = max(0, hypot(x, z) - 5)
  return 0.21 * rim * rim + 0.08 * sin(0.66*x+0.21*z) * sin(1.43*z-0.38*x)
    + 0.04 * cos(1.2*z-0.64*x) + 0.032 * sin(2.8*x-2.06*z) * cos(1.57*z)
    + slope * (0.118 + 0.06 * cos(0.37*x) - 0.052 * cos(0.51*z))
}

export default function nature(scene: Scene) {
  let seed = 5633
  const random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296
  const range = (low: number, high: number) => low + (high-low) * random()
  const heading = 5.8
  const s = Math.sin(heading), c = Math.cos(heading)
  const world = (x: number, y: number, z: number) => [c*x+s*z, y, -s*x+c*z] as const

  function place(name: string, x: number, z: number, size: number, yaw = range(0, 6.28), sink = 0) {
    scene.model('assets/nature/'+name+'.glb', {
      position: world(x, height(x, z)-sink, z), size, yaw: heading + yaw,
    })
  }
  // Side light through the canopy falls across the bend in the trail.
  scene.sun({ direction: [0, 2, -1] })
  scene.camera({ position: world(0, 1.22, 4.85), target: world(0, .93, 0), fov: 42 })
  scene.model('assets/nature/floor.glb', { yaw: heading })

  place('pine', -2.6, -0.7, 1.22, 1.1, .06)
  place('pine', 3.7, -0.9, 1.55, .3, .09)
  place('pine', 2.1, -3.4, .77)
  place('pine', -5.5, -4.0, .92)
  place('pine', -2.5, -6.1, .8)
  place('pine', -4.4, -6.5, 1.25)
  place('pine', -4, 2, 1.36)
  place('pine', 4.5, 2.5, .9)
  for (let i = 0; i < 40; i++) {
    place('pine', range(-13, 13), range(-14, -6.5), range(.22, .72))
  }
  for (let i = 0; i < 85; i++) {
    const a = range(0, Math.PI*2)
    const r = range(8.5, 35)
    place('pine', r*Math.sin(a), r*Math.cos(a), range(.49, 1.32))
  }
  place('pine', 4.71, -3.42, .35)
  place('pine', -6.38, -3.42, .65)
  place('pine', -5.78, -4.22, 1.1)
  place('pine', -4.38, -6.7, .35)
  place('pine', 1.19, -5.8, .23)
  place('pine', -.12, -6.48, .35)
  place('stump', -1.04, .2, 1.94, 1.8, .052)
  place('stone', -2.4, 1.21, .88, -.2)
  place('stone', 3.6, -.18, 1.31, .8)
  place('stone', 1.99, -4.3, 1.33, -.75)
  place('stone', -1.8, -4.5, .98, -.2)
  for (let i = 0; i < 29; i++) {
    const x = range(-16, 16), z = range(-16, -6)
    place('stone', x, z, range(.44, 1.55))
  }
  place('fern', 1.68, 2.86, 1.78)
  place('fern', 1.48, 2.78, 1.32)
  place('fern', -1.46, 2.85, 1.4)
  place('fern', -1.23, 2.15, 1.18)
  place('fern', -.41, .15, .88)
  place('fern', 2.76, 1.68, 1.92)
  place('fern', -1.9, .44, 1.57)
  for (let i = 0; i < 189; i++) {
    const z = range(-7.5, 3.65), x = range(-6, 6)
    if (Math.abs(x - trail(z)) > .88) place('fern', x, z, range(.77, 1.91))
  }
  for (let i = 0; i < 216; i++) {
    const z = range(-8, 3), x = range(-6, 6)
    if (Math.abs(x - trail(z)) > .52) place('grass', x, z, range(.72, 1.72))
  }
  for (let i = 0; i < 124; i++) {
    const z = range(-4, 3.41), x = range(-4, 4)
    if (Math.abs(x - trail(z)) > .43) place('flower', x, z, range(.98, 1.95))
  }
  // Mixed ages along the far ridge, behind the bend in the path.
  for (let i = 0; i < 68; i++) {
    place('pine', range(-18, 18), range(-22, -11), range(.35, 1.12))
  }
}
