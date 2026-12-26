import type { Scene, Vec3 } from '../ts/engine'

// İki gezgin aynı iskeleti kullanıyor. İskele ve kamera 100 km deneyi için
// birlikte taşınabilir. Yer değiştirme oyuna, klip seçimi motora ait.
export function pier(scene: Scene, distance = 0, manual = false) {
  const at = (x: number, y: number, z: number): Vec3 => [x + .6*distance, y, z - .8*distance]
  scene.sun({ direction: [1, 1.3, .5], intensity: 1.12 })
  scene.model('assets/nature/lakebed.glb', { position: at(0,0,0) })
  for (let i = 0; i < 14; i++) {
    scene.box({ position: at(0,.08,i*.2-1.65), size: [5,.16,.197],
      color: i % 3 ? '#a77f5c' : '#997252', roughness: .62 })
  }
  scene.camera({ position: at(.15,1.38,7.2), target: at(0,.44,0), fov: 28 })
  const model = (x: number, yaw: number) => scene.model('assets/animation/walker.glb', {
    position: at(x,.16,-.62), yaw, ...(manual ? { animation: { clip: 'Idle' } } : {}),
  })
  const yaw = .68
  const lead = model(-1.12,yaw), observer = model(1.08,-.53)
  return { lead, observer, move: (m: number) => lead.set({
    position: at(-1.12+Math.sin(yaw)*m,.16,-.62+Math.cos(yaw)*m),
  }) }
}

export default function animator(scene: Scene, distance = 0) {
  const { lead, observer, move } = pier(scene,distance)
  const rules = {
    initial: 'rest',
    states: { rest: 'Idle', walk: 'Walk', greet: 'Wave' },
    transitions: [
      { from: 'rest', to: 'walk', when: { speed: { gt: .12 } } },
      { from: 'walk', to: 'rest', when: { speed: { lt: .05 } } },
      { from: 'walk', to: 'greet', when: { interacting: true }, priority: 2, fade: .2 },
      { from: 'greet', to: 'walk', when: { speed: { gt: .12 } }, exitTime: .9, priority: 1 },
      { from: 'greet', to: 'rest', when: {}, exitTime: .9 },
    ],
  } as const
  const controller = lead.animator(rules)
  observer.animator(rules)
  let meters = 0, manual = false
  scene.onUpdate(({ dt, time }) => {
    const speed = time >= .4 && time < Math.fround(142/60) ? 1.6 : 0
    const interacting = time >= .55 && time < Math.fround(.7)
    controller.set({ speed, interacting })
    if (time >= 131/60 && time < 2.5 && !manual) {
      lead.play('Wave', { fade: .2 })
      manual = true
    }
    if (manual && time >= 2.5) {
      controller.resume()
      manual = false
    }
    if (time >= .4 && time < .55 || time >= 1.45 && time < 131/60) {
      meters += dt * speed
      move(meters)
    }
  })
}
