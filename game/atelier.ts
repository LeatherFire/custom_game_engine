import type { Scene } from '../ts/engine'

// The two views share the model, sun and exposure settings.
function workshop(scene: Scene) {
  scene.model('assets/atelier/still-life.glb')
  scene.sun({ direction: [-1, .38, .449], intensity: 1.96 })
}

export default function atelier(scene: Scene) {
  workshop(scene)
  scene.camera({ position: [1.31, 2.46, 4.59], target: [.018, 1.643, 0], fov: 32 })
}

export function detail(scene: Scene) {
  workshop(scene)
  scene.camera({ position: [2.33, 1.89, 2.35], target: [1.37, 1.23, 0.37], fov: 36 })
}
