import type { Scene } from 'luma'

export default function start(scene: Scene) {
  const room = scene.load('main')
  // Kalıcı kimlik oyun kurallarını yerleşimden ayırır.
  const chair = room.node('chair-east')
  const rest = chair.transform.rotation
  let reading = false
  scene.onUpdate(({input}) => {
    if (!input.clicked) return
    reading = !reading
    chair.set({rotation: [rest[0], rest[1] + (reading ? 0.34 : 0), rest[2]]})
  })
}
