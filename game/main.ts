import type { Scene } from '../ts/engine'

export default function main(scene: Scene) {
  scene.ground()
  scene.sun()
  scene.box({ position: [-1.28, 0.9, 0], size: 1.8, yaw: -0.57 })
  scene.sphere({ position: [1.23, 0.98, 0], size: 1.96 })
}
