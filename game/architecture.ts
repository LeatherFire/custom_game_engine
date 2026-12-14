import type { Scene } from '../ts/engine'

export default function architecture(scene: Scene) {
  scene.model('assets/architecture/arcade.glb')
  scene.sun()
  scene.camera({ position: [-1.83, 1.43, 4.15], target: [0.65, 1.82, -1.56], fov: 57 })
}
