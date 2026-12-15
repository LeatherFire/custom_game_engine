import type { Scene, Surface, Vec3 } from '../ts/engine'

// 60 km east, 80 km north. The same scene can be replayed at the world origin.
export default function physics(scene: Scene, distance = 100_000) {
  const at = (x: number, y: number, z: number): Vec3 => [x + .6 * distance, y, z - .8 * distance]
  const plaster = { color: '#f0e3ce', roughness: .78 } as const
  const clay = { color: '#bd5034', roughness: .55 } as const
  const jade = { color: '#18625f', roughness: .32, metallic: .18 } as const
  const brass = { color: '#e4ad61', roughness: .24, metallic: .89 } as const
  const oak = { color: '#895235', roughness: .63 } as const
  function block(surface: Surface, position: Vec3, size: Vec3, body?: Surface['body'], yaw = 0) {
    scene.box({ ...surface, position, size, body, yaw })
  }

  scene.camera({ position: at(2.65, 2.24, 7.6), target: at(0, 1.28, 0), fov: 36 })
  scene.sun({ direction: [-4.4, 4.9, 2.35] })
  scene.ground({ position: at(0, 0, 0), size: 24, color: '#d4c4a9', roughness: .61, body: 'fixed' })

  // The walls, screen and roof need no collision shapes.
  block(plaster, at(0, 2.7, -3.1), [15, 5.4, .32])
  block(clay, at(-2.5, 2.7, -2.84), [6.2, 5.4, .18])
  block(brass, at(.62, 2.7, -2.83), [.035, 5.4, .2])
  block(plaster, at(0, .14, -2.42), [14, .28, 1.02])
  block(jade, at(3.4, 2.65, -2.82), [2.4, 5.3, .2])
  for (let i = 0; i < 14; i++) block(oak, at(2.26 + .17*i, 2.75, -2.62), [.059, 5, .2])
  for (let i = 0; i < 8; i++) block(oak, at(-6.9 + .74*i, 4.6, 0), [.21, .29, 6.1])

  // A falling arch, a stack of three blocks and a brass ball.
  block(plaster, at(-1.32, .12, -.42), [2.55, .24, 1.61], 'fixed')
  for (const x of [-2.04, -.6]) block(jade, at(x, 1.32, -.42), [.65, 1.14, .85], 'dynamic')
  block(plaster, at(-1.32, 2.29, -.42), [2.06, .34, .87], 'dynamic')
  scene.sphere({ ...brass, position: at(-1.32, 3.23, -.42), size: 1.05, body: 'dynamic' })
  for (let i = 0; i < 3; i++) {
    block([clay, plaster, jade][i]!, at(1.06, 1.05 + i*.87, -.55), [.93, .59, .93], 'dynamic', i*.26)
  }
  scene.sphere({ ...clay, position: at(2.31, 2.16, -.33), size: 1.06, body: 'dynamic' })

  // The ball catches the right edge of a low step and knocks over the line of tiles.
  block(clay, at(-2.42, .19, 1.21), [.78, .38, .91], 'fixed')
  scene.sphere({ ...brass, position: at(-1.84, 2.9, 1.21), size: .83, body: 'dynamic' })
  for (let i = 0; i < 10; i++) {
    block(i % 3 === 0 ? jade : plaster, at(-.96 + i*.34, .41, 1.21), [.12, .82, .44], 'dynamic')
  }
}
