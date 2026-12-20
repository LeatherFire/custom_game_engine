import {readFileSync} from 'node:fs'

// Yalnız geçici deney kopyası. Özgün Lantern GLB (Microsoft / sbtron, CC0)
// ve lisans kaydı assets/LICENSE.md altında. Doku baytlarını değiştirme.
export function lantern() {
  const glb=readFileSync('assets/sample.glb')
  const end=20+glb.readUInt32LE(12)
  const doc=JSON.parse(glb.subarray(20,end))
  const buffer=glb.subarray(end+8)
  const view=doc.bufferViews[doc.images[0].bufferView]
  const texture=buffer.subarray(view.byteOffset,view.byteOffset+view.byteLength)
  doc.buffers[0].uri='lamp.bin'
  doc.images[0]={uri:'paint.png'}
  return {'lamp.gltf':Buffer.from(JSON.stringify(doc)), 'lamp.bin':buffer, 'paint.png':texture}
}

export const entry='game/room.ts'
export const base=`import type {Scene} from '../ts/engine'
export default function room(scene: Scene) {
  const visits = Number(scene.state.visits || 0) + 1
  scene.state.visits = visits
  scene.sun()
  scene.ground({ body:'fixed', color: '#989488' })
  scene.model('assets/lamp.gltf', { position: [-1.0, 0, 0], size: 0.089 })
  scene.model('assets/lamp.gltf', { position: [0.84, 0, -0.46], size: 0.061 })
  scene.sphere({position:[0.23*visits-0.16, 0.58, 0.64], body:'dynamic', size: 0.76, color:'#b86b39'})
  scene.camera({position:[1.3, 1.74, 5.7],target:[0.08, 1.05, 0], fov:31})
}
`
export const stages=[
  {name:'first',source:base,status:'ok'},
  {name:'missing',source:base,status:'partial'},
  {name:'type',source:base.replace('size: 0.76',"size: 'large'"),status:'error'},
  {name:'script',source:base.replace('  scene.sun()', "  scene.onUpdate(() => { throw new Error('Deneme reddedildi') })"),status:'error'},
  {name:'fixed',source:base.replace('#b86b39','#298473'),status:'ok'},
]
