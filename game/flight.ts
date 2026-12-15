import type { Scene, Vec3 } from '../ts/engine'
import { groundAt } from './lake'

// The two birds share their mesh, materials and animation data. The engine
// samples their independent clocks without sending per-frame bone transforms.
export default function flight(scene: Scene, distance = 100_000, paused = false, automatic = true) {
  const at = (x: number, y: number, z: number): Vec3 => [x + .6*distance, y, z - .8*distance]
  scene.sun({ direction: [-.48, .235, -.86], intensity: 1.18 })
  scene.model('assets/nature/lakebed.glb', { position: at(0, 0, 0) })

  // Broken stands, with lower trees in the pass and boulders along the shore.
  let seed = 743
  const random = () => (seed = (Math.imul(seed,1664525) + 1013904223) >>> 0) / 4294967296
  for (let i=0; i<215; i++) {
    const a = random()*2*Math.PI, r = 24.8 + 14*random()
    const x = .89*r*Math.sin(a), z = r*Math.cos(a)
    const y = groundAt(x,z)
    if (y < .08) continue
    const height = x > -9 && x < 1 && z < -20 ? .28 : .62
    scene.model('assets/nature/pine.glb', {
      position: at(x,y-.12,z), size: .27 + random()*height, yaw: random()*6.28,
    })
  }
  for (let i=0; i<63; i++) {
    const a = random()*2*Math.PI, r = 23.8 + 3*random()
    const x = .89*r*Math.sin(a), z = r*Math.cos(a)
    const y = groundAt(x,z)
    if (y > -.52) scene.model('assets/nature/stone.glb', {
      position: at(x,y-.19,z), size: .63 + random()*1.46, yaw: random()*6.28,
    })
  }

  const crane = 'assets/animation/crane.glb'
  const lead = scene.model(crane, {
    position: at(5.65, 1.04, -5.45), yaw: .77,
    animation: { clip: 'Flight', loop: true, speed: paused ? 0 : 1 },
  })
  const second = scene.model(crane, {
    position: at(1.85, 1.5, -8.35), yaw: 1.35, size: .89,
    animation: { clip: 'Flight', start: .83, speed: paused ? 0 : .91 },
  })
  scene.sound('assets/audio/wings.wav', { follow: lead, clip: 'Flight' })
  scene.sound('assets/audio/wings.wav', { follow: second, clip: 'Flight' })
  scene.sound('assets/audio/water.wav', { loop: true })
  scene.sound('assets/audio/wind.wav', { loop: true })
  scene.camera({ position: at(4.65, 1.4, 3.8), target: at(4.65, .34, -5.45), fov: 34 })
  // A tracking shot until the viewer takes over. This path controls whole
  // objects only. Pausing the clips leaves exactly the same two trajectories.
  let tracking = true
  let manual = false
  let last = 0
  scene.onUpdate(({ time, input }) => {
    // Arrow keys take over the lead bird until the next scene reset.
    // Its wing motion is independent of the circular flight path.
    if (input.axis) {
      manual = true
      lead.play(input.axis < 0 ? 'Glide' : 'Flight', { fade: .35 })
    }
    if (automatic) {
      const t = time % 6
      if (!manual) lead.play(t >= 1.45 && t < 3.45 ? 'Glide' : 'Flight', { fade: .55 })
      second.play(t >= 2.9 && t < 4.9 ? 'Glide' : 'Flight', { fade: .55 })
    }
    if (input.orbitX || input.orbitY || input.zoom) tracking = false
    if (time === last) return
    last = time
    const a = -.32*time, c = Math.cos(a), s = Math.sin(a)
    const rotate = (x: number, y: number, z: number) => at(c*x+s*z, y, c*z-s*x)
    lead.set({ position: rotate(5.65, 1.04 + .085*Math.sin(time*3.14), -5.45), yaw: a+.77 })
    second.set({ position: rotate(1.85, 1.5 + .12*Math.sin(time*2.86), -8.35), yaw: a+1.35 })
    if (tracking) scene.camera({ position: rotate(4.65, 1.4, 3.8), target: rotate(4.65, .34, -5.45), fov: 34 })
  })
}
