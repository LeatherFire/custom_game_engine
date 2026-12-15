import type { Scene, Surface, Vec3 } from '../ts/engine'

// Çam Geçidi · walk up the four treads, skirt the sundial on either side,
// or turn around at the parapet to test the camera in a confined space.
export default function walk(scene: Scene, distance = 100_000) {
  const at = (x: number, y: number, z: number): Vec3 => [x + .6 * distance, y, z - .8 * distance]
  const sand = '#dbcaad', dark = '#304044', brass = '#dda043', cedar = '#71371e'
  function block(x: number, y: number, z: number, w: number, h: number, d: number,
                 color: Surface['color'], body?: 'fixed') {
    scene.box({ position: at(x,y,z), size: [w,h,d], color, body,
      metallic: color === brass ? .86 : .02, roughness: color === brass ? .26 : .66 })
  }
  function plant(name: string, x: number, y: number, z: number, size: number) {
    scene.model('assets/nature/' + name + '.glb', { position: at(x,y,z), size, yaw: x + 4*z })
  }
  scene.character({ position: at(0,0,0) })
  scene.sun({ direction: [-2.7, 3.8, 2.6] })
  scene.ground({ position: at(0,0,0), size: 68, body: 'fixed', color: '#baa68a', roughness: .76 })

  // One uninterrupted collider per tread. Inlays stay visual.
  for (let j = 0; j < 4; j++) {
    const height = .14 * (j + 1), z = -1.9 - .7*j
    block(0, height/2, z, 5.6, height, .7, sand, 'fixed')
    block(0, height-.055, z+.35, 5.58, .055, .009, dark)
    block(0, height-.025, z+.35, 5.58, .012, .012, brass)
  }
  block(0,.28,-8.175, 5.6,.56,7.65, sand,'fixed')
  block(0,.98,-7.55, 2.56,.84,.94, dark,'fixed')
  block(0,1.41,-7.55, 2.62,.06,1, brass)
  block(0,1.5,-7.55, 2.68,.12,1.06, dark,'fixed')
  for (let j = -5; j <= 5; j++) {
    block(j*.21,1,-7.07,.04,.57,.025, brass)
  }
  scene.sphere({ position: at(-.68,2.02,-7.55), size: .92, body: 'fixed',
    color: brass, metallic: .87, roughness: .24 })

  // Brass markers on the right side of the plinth.
  for (let j = 0; j < 4; j++) {
    const h = .23 + .15*j
    block(.29 + j*.22, 1.56 + h*.5, -7.55, .115, h, .38, brass, 'fixed')
  }
  for (const side of [-1,1]) {
    const x = 2.57*side
    for (let j = 0; j < 3; j++) {
      const z = -1.31 - 3.67*j
      block(x,1.85,z, .5,3.7,.56, sand,'fixed')
      block(x,.5,z, .69,1,.75, dark,'fixed')
      block(x,1,z, .71,.054,.76, brass)
      block(x,3.51,z, .69,.32,.73, dark)
      block(x,3.34,z, .67,.032,.73, brass)
      block(x,3.89,z, .69,.75,1.12, cedar)
      block(x,4.27,z, .77,.068,1.18, brass)
    }
    // A lower belt of crowns screens the far edge of the terrace.
    for (let j = 0; j < 10; j++) {
      plant('pine', side*(13+Math.sin(j)), -3.8, 8-2.6*j, .89+.13*Math.cos(j))
    }
    block(x,3.85,-4.7, .58,.42,12.4, cedar,'fixed')
    block(x,3.645,-4.7, .6,.045,12.4, brass)
    block(1.88*side,.003,2.19, .085,.006,7.44, dark)
    block(2.04*side,.003,2.19, .032,.006,7.44, brass)
    block(4.79*side,.32,-3, .48,.64,18, dark,'fixed')
    block(4.79*side,.655,-3, .49,.03,18, brass)
    for (let j = 0; j < 17; j++) {
      const z = 5-j
      plant('fern', side*(4.33+.11*Math.sin(j)), 0, z, 1.32+.33*Math.sin(j))
      if (j%3 === 1 && j > 2) plant('pine',side*(5.6+Math.sin(j)*.4),-.09,z,1.1+.33*Math.cos(j))
      if (j%2 === 0) plant('stone', side*6.1,-.27,z,1.4)
      if (j%2 === 0) plant('pine',side*(8.5+1.8*Math.cos(j)),-1,z-1.3, .82+.29*Math.sin(j))
    }
  }
  for (const z of [-12.1,6.1]) {
    block(0,.62,z, 10,1.24,.4,dark,'fixed')
    block(0,1.26,z, 10,.04,.45,brass)
    for (let j = -8; j <= 8; j++) {
      const x = 1.36*j, edge = z < 0 ? -1 : 1
      plant('stone', x,-.12,z+edge*2.9, 1.65+.52*Math.cos(j))
      if (j%2 === 0) plant('pine', x,-.2,z+edge*(2.8+Math.sin(j)), .86+.32*Math.cos(4*j))
      plant('pine', x-1,-4.6,z+edge*(6.4+Math.sin(j*4)), 1.06+.24*Math.sin(j))
    }
  }
}
