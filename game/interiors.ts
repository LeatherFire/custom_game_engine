import type { Scene, Vec3 } from '../ts/engine'

export const views = {
  loft: { position: [2.074, 1.462, 4.027], target: [-.6, 1.283, -1.48], fov: 40.2 },
  loftDetail: { position: [.866, 1.067, .807], target: [-.718, .675, -1.034], fov: 30.2 },
  listening: { position: [1.512, 1.27, 3.38], target: [-.174, 1.127, -1.373], fov: 41.0 },
  listeningDetail: { position: [1.147, 1.363, -1.226], target: [.256, .791, -2.478], fov: 29.9 },
} as const

// The same independent models can also be used from an external game.
// All transforms below are in metres, with Y up. The two views of each
// room differ only in their camera. Lighting stays editable in Luma.
function place(scene: Scene) {
  return (id: string, position: Vec3 = [0, 0, 0], yaw = 0, size = 1) =>
    scene.model('assets/interiors/' + id + '.glb', { position, yaw, size })
}

function gardenRoom(scene: Scene) {
  const put = place(scene)
  scene.sun({ direction: [-1, .483, .64], intensity: 1.32 })
  put('garden-room')
  put('linen-drape', [-3.73, 0, -2.625])
  put('linen-drape', [-3.73, 0, 2.808])
  put('mineral-print', [-.715, 1.96, -3.239])
  put('boucle-sofa', [-.693, 0, -2.376])
  put('woven-rug', [-.336, 0, -.33], 0, 1.086)
  put('moss-chair', [1.148, .023892, -.32], -.904, 1.19)
  put('stone-table', [-.564, .023892, -.789], 0, 1.055)
  put('field-vase', [-.727, .424792, -.996], -.36)
  put('stack', [-.281, .424792, -.607], -.367)
  put('cup', [-.784, .424792, -.464], -.4)
  put('olive', [-3.079, 0, -2.246], 1.6, .96)
  put('paper-pendant', [-1.19, 2.168, -.789])
  put('brass-knot', [2.562, .4385, -2.753], -.226, 1.063)
  put('volumes', [2.177, 1.0985, -2.68])
  put('stack', [2.948, 1.0985, -2.697], .19)
  put('ceramics', [2.742, 1.7155, -2.74], 0, .92)
  put('stack', [2.132, 1.7155, -2.698], -.1, 1.13)
  put('olive', [-5.524, .472, -3.385], -.79, 1.48)
  put('olive', [-6.48, -.025, -.7], 1.5, 1.68)
  put('olive', [-7.387, -.025, 1.43], 0, 1.29)
  for (let i = 0; i < 19; i++) {
    const size = .396 + .279 * (.5 + .5 * Math.cos(7.273 * i))
    scene.model('assets/nature/pine.glb', {
      position: [-15.67 - 5.06 * Math.sin(1.973 * i), -3.969, -21.88 + 1.681 * i], yaw: i * 2.39996, size,
    })
  }
}

export function loft(scene: Scene) {
  gardenRoom(scene)
  scene.camera(views.loft)
}
export function loftDetail(scene: Scene) {
  gardenRoom(scene)
  scene.camera(views.loftDetail)
}

function recordRoom(scene: Scene) {
  const put = place(scene)
  scene.sun({ direction: [-1, .37, .119], intensity: 0 })
  put('listening-room')
  put('sideboard', [0, 0, -2.589])
  put('deck', [.411, .656, -2.57], 0, 1.16)
  put('receiver', [-.385, .656, -2.531], 0, 1.17)
  put('nocturne', [0, 1.86, -3.062], 0, .684)
  for (const s of [-1, 1]) {
    put('bookcase', [s * 2.5, 0, -3.038])
    put('speaker', [s * 1.358, 0, -2.358], -.191 * s)
    put('sconce', [s * 1.079, 1.954, -3.076])
    if (s < 0) put('ceramics', [-2.145, 1.231, -2.994], 0, .801)
    else put('brass-knot', [2.85, 1.231, -2.994], .277, .714)
    put('stack', [s * 2.47 - .273, 2.692, -2.923], -.1)
    scene.pointLight({ position: [s * 1.079, 1.954, -2.862], color: '#ffcb8e', range: 2.86, intensity: .95 })
    for (let i = 0; i < 5; i++) {
      const y = 1.154 + i * .487
      scene.spotLight({ position: [s * 2.5, y, -2.792], direction: [0, -1, -.315],
        color: '#ffd7a6', intensity: .466, range: .797, angle: 73, penumbra: .656, shadow: i === 0 })
    }
  }
  put('kilim', [0, 0, -.188], .023, 1.118)
  put('leather-chair', [-1.329, .024596, -.118], .98, 1.271)
  put('floor-lamp', [-2.621, 0, -.527], .18, 1.053)
  put('pedestal', [-.329, .024596, -.671])
  put('stack', [-.406, .637596, -.779], .3)
  put('cup', [-.223, .637596, -.584], -.38)
  put('olive', [2.812, 0, -1.434], -.12)
  put('pedestal', [1.836, .024596, -.47])
  put('mushroom', [1.836, .637596, -.47])
  // Silk diffuses light sideways. The second part of the same floor lamp
  // emits beneath the shade. Like the ceiling fixtures, its opening sits
  // outside the opaque housing so the occluders can cast real shadows.
  scene.pointLight({ position: [-2.621, 1.55, -.527], color: '#ffcc8a', range: 3.23, intensity: 2.112 })
  scene.pointLight({ position: [-2.442, 1.293, -.6], color: '#ffd7a4', range: 4.59, intensity: 1.92, shadow: true })
  scene.pointLight({ position: [1.836, .982, -.47], color: '#ffc589', range: 3.73, intensity: 1.991 })
  scene.spotLight({ position: [-.032, 3.014, 1.878], target: [-1.066, .57, -.352],
    color: '#ffe6c7', intensity: 15.21, range: 5.738, angle: 27, penumbra: .84, shadow: true })
  scene.pointLight({ position: [.783, 2.524, 1.376], color: '#dde5ff', range: 6.183, intensity: 5.02, shadow: true })
  scene.spotLight({ position: [.048, 3.111, -1.071], target: [0, 1.031, -2.812],
    color: '#ffe3be', intensity: 9.842, range: 5.15, angle: 40, penumbra: .72, shadow: true })
}

export function listening(scene: Scene) {
  recordRoom(scene)
  scene.camera(views.listening)
}
export function listeningDetail(scene: Scene) {
  recordRoom(scene)
  scene.camera(views.listeningDetail)
}
