import type { Scene } from '../ts/engine'

export default function ocean(scene: Scene) {
  scene.model('assets/nature/ocean.glb')
  scene.camera({ position: [0, 3.8, 12], target: [0, .35, -12], fov: 54 })
  scene.sun({ direction: [.34, .225, -1], intensity: 1.48 })
}
