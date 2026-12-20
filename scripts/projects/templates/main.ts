import type { Scene } from 'luma'

// WASD ile bakır küreyi mavi karenin üzerine götür.
export default function start(scene: Scene) {
  scene.sun({ direction: [-3, 4, 2] })
  scene.camera({ position: [0, 4.4, 7.6], target: [0, 0.6, 0], fov: 36 })
  scene.ground({ color: '#526b70' })
  scene.box({ position: [0, 0.08, 0], size: [5, 0.16, 4], color: '#e4d6bc' })
  scene.box({ position: [1.4, 0.17, -0.8], size: [1, 0.02, 1], color: '#177188' })
  const beacon = scene.box({ size: 0.42, color: '#137e99', yaw: 0.6 })
  const ball = scene.sphere({ size: 0.72 })
  let x = Number(scene.state.x ?? -1.4)
  let z = Number(scene.state.z ?? 0.7)
  scene.onUpdate(({ input, dt }) => {
    x = scene.state.x = Math.max(-2.14, Math.min(2.14, x + input.move.x * dt * 3))
    z = scene.state.z = Math.max(-1.64, Math.min(1.64, z + input.move.y * dt * 3))
    const active = Math.abs(x - 1.4) < 0.5 && Math.abs(z + 0.8) < 0.5
    ball.set({ position: [x, active ? 0.54 : 0.52, z] })
    beacon.set({ position: [1.4, active ? 2.1 : 1.15, -0.8] })
  })
}
