import type { Scene, Vec3 } from '../ts/engine'

// Q · WASD moves the ball on the stone inlay. Click to jump, drag to orbit.
export default function playground(scene: Scene) {
  terrace(scene)
  const radius = .46
  const floor = .32 + radius
  let x = Number(scene.state.x ?? 0)
  let z = Number(scene.state.z ?? 0)
  let height = 0
  let velocity = 0
  const ball = scene.sphere({
    position: [x, floor, z], size: radius * 2,
    color: '#e27736', metallic: .72, roughness: .19,
  })
  scene.onUpdate(({ input, dt }) => {
    const { move, clicked } = input
    if (clicked && height === 0) velocity = 4.6
    if (!move.x && !move.y && !velocity && !height) return
    const step = 2.5 * dt
    x = Math.max(-2.5, Math.min(2.5, x + move.x * step))
    z = Math.max(-1.5, Math.min(1.5, z + move.y * step))
    height = Math.max(0, height + velocity * dt - 4.905 * dt * dt)
    velocity = height > 0 ? velocity - 9.81 * dt : 0
    ball.set({ position: [x, floor + height, z] })
    scene.state.x = x
    scene.state.z = z
  })
}

function terrace(scene: Scene) {
  const sand = '#ddc8ae', teal = '#1b5557', brass = '#d5a461'
  const box = (position: Vec3, size: Vec3, color: `#${string}`) =>
    scene.box({ position, size, color, metallic: color === brass ? .87 : .05, roughness: color === brass ? .26 : .48 })
  scene.camera({ position: [0, 4.1, 7.4], target: [0, .52, 0], fov: 34 })
  scene.sun({ direction: [-3, 4, 1.6] })
  scene.ground({ color: sand, size: 38 })
  box([0, .10, 0], [6.52, .20, 4.52], teal)
  box([0, .21, 0], [6.45, .02, 4.45], brass)
  box([0, .24, 0], [6.4, .04, 4.4], '#233434')
  for (let i = 0; i < 6; i++) {
    for (let j = 0; j < 4; j++) {
      box([i - 2.5, .29, j - 1.5], [.994, .06, .994], (i+j)%2 ? '#8faeab' : '#9ab6ae')
    }
  }
  for (const sign of [-1, 1]) {
    box([0, .29, sign * 2.1], [6.4, .06, .19], teal)
    box([sign * 3.1, .29, 0], [.19, .06, 4], teal)
  }
  box([0, 1.6, -5.5], [18, 3.2, .4], sand)
  box([-3.4, 1.62, -5.13], [4.8, 3.24, .34], '#bf613f')
  for (let i = 0; i < 19; i++) box([1.75 + .2*i, 1.9, -4.85], [.09, 3.8, .4], '#734c31')
  for (let i = 0; i < 9; i++) box([-4.6, 3.6, i*.84-4], [2.4, .22, .32], '#77432b')
  box([-4.4, 1.7, -2.8], [.48, 3.4, .48], sand)
  box([4.6, 1.7, -2.8], [.48, 3.4, .48], sand)
}
