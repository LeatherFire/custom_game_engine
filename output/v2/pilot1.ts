import type { Scene } from '../../ts/engine'

export function temel(scene: Scene) {
  scene.ground()
  scene.sun()
  scene.box({ position: [-1, 0.5, 0] })
  scene.sphere({ position: [1, 0.5, 0] })
}

export function urun(scene: Scene) {
  scene.model('assets/car/concept.glb')
  scene.camera({ position: [4, 2, 5], target: [0, 1, 0], fov: 35 })
}

export function dusus(scene: Scene) {
  scene.ground({ body: 'fixed' })
  scene.sphere({ position: [0, 3, 0], size: 1, body: 'dynamic' })
}

export function donus(scene: Scene) {
  const kutu = scene.box()
  scene.onUpdate(({ time }) => kutu.set({ yaw: 2 * time }))
}

export function ucus(scene: Scene) {
  const turna = scene.model('assets/animation/crane.glb', {
    animation: { clip: 'Flight', loop: true }
  })
  scene.sound('wings.wav', { follow: turna, clip: 'Flight' })
}

export function boya(scene: Scene) {
  // API imleç tıklamasını okumayı, tıklanan alt parçayı seçmeyi ve rengini değiştirmeyi desteklemiyor.
}
