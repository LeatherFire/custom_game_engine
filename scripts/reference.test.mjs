import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import { PerspectiveCamera, Vector3 } from 'three'
import { resource } from './dev.mjs'

const read = path => readFileSync(new URL('../'+path,import.meta.url),'utf8')
const {scene, ue, project, edges, rim, readReceipt} =
  runInNewContext(read('output/alignment.js')+'\nalignment')
const close = (a,b,tolerance=1e-6) => assert.ok(Math.abs(a-b)<tolerance, a+' ≠ '+b)

test('offline guide matches the built TypeScript packet, sun, materials and native camera', () => {
  const packet = runInNewContext(read('dist/game.js'))('{}',0)(0)
  assert.equal(packet.length,5*16)
  const record = op => {
    for(let i=0;i<packet.length;i+=16) if(packet[i]===op)return packet.slice(i,i+16)
    assert.fail('Missing object '+op)
  }
  for(const [op,item] of [[1,scene.box],[2,scene.sphere],[3,scene.ground]]) {
    const data=record(op)
    for(let i=0;i<3;i++){
      close(data[2+i],item.center[i])
      close(data[5+i],item.size)
      close(data[9+i],parseInt(item.srgb.slice(1+2*i,3+2*i),16)/255)
    }
    close(data[8],item.yaw)
    close(data[12],item.metallic)
    close(data[13],item.roughness)
  }
  scene.towardSun.forEach((value,i)=>close(record(4)[2+i],value))
  const defaults=read('src/scene.rs').split('impl Default for Camera {')[1].split('impl Camera {')[0]
  for(const key of ['eye','focus']){
    const values=defaults.match(new RegExp(key+':\\s*Vec3::new\\(([^)]+)'))[1].split(',').map(Number)
    assert.deepEqual(values,Array.from(scene[key]))
  }
  close(Number(defaults.match(/fov:\s*([.\d]+)/)[1]),scene.verticalFov)
})

test('alignment is consistent with Three.js perspective projection on the box and sphere', () => {
  const {width,height,eye,focus,box,sphere}=scene
  const camera=new PerspectiveCamera(scene.verticalFov,width/height,0.05,500)
  camera.position.set(...eye)
  camera.lookAt(...focus)
  camera.updateMatrixWorld()
  const projection=p=>[(p.x+1)*width/2,(1-p.y)*height/2]
  assert.equal(edges.length,9)
  const corners=[]
  for(const x of [-1,1])for(const y of [-1,1])for(const z of [-1,1]){
    const v=new Vector3(x,y,z).multiplyScalar(box.size/2)
      .applyAxisAngle(new Vector3(0,1,0),box.yaw).add(new Vector3(...box.center))
    const expected=projection(v.clone().project(camera))
    project(v.toArray()).forEach((n,k)=>close(n,expected[k]))
    corners.push(expected)
  }
  for(const [x,y] of edges.flat()){
    assert.ok(corners.some(([cx,cy])=>Math.hypot(cx-x,cy-y)<1e-5))
  }
  const delta=new Vector3(...sphere.center).sub(camera.position)
  assert.equal(rim.length,128)
  for(const [x,y] of rim){
    const ray=new Vector3(2*x/width-1,1-2*y/height,0.5).unproject(camera).sub(camera.position).normalize()
    close(ray.cross(delta).length(),sphere.size/2)
  }
})

test('UE camera, ray direction and horizontal field of view correspond to the source frame', () => {
  const {camera,light,box,sphere}=ue
  const rad=Math.PI/180
  assert.deepEqual(Array.from(camera.positionCm),[-685,100,235])
  assert.deepEqual(Array.from(camera.targetCm),[0,0,96])
  close(Math.tan(camera.horizontalFov*rad/2)*ue.height/ue.width,Math.tan(scene.verticalFov*rad/2))
  close(box.yaw*rad,-scene.box.yaw)
  close(box.centerCm[2],box.sizeCm/2)
  close(sphere.centerCm[2],sphere.sizeCm/2)
  for(const [pose,direction] of [[camera,[685,-100,-139]],[light,[3.6,2.8,-3.3]]]){
    const pitch=pose.pitch*rad, yaw=pose.yaw*rad
    const forward=new Vector3(Math.cos(yaw)*Math.cos(pitch),Math.sin(yaw)*Math.cos(pitch),Math.sin(pitch))
    close(forward.distanceTo(new Vector3(...direction).normalize()),0)
  }
})

test('candidate receipts bind the image digest, expected pose and required declarations', () => {
  const sha256='7'.repeat(64)
  const declared={version:'5.5.4',device:'test',lighting:'test',settings:'test'}
  const record={schema:'Luma-D03-1',status:'candidate',declared,expected:ue,
    image:{format:'PNG',width:1920,height:1080,sha256}}
  assert.deepEqual({...readReceipt(JSON.parse(JSON.stringify(record)),sha256)},declared)
  assert.throws(()=>readReceipt(record,'0'.repeat(64)), /eşleşmiyor/)
  for(const edit of [
    {schema:'other'}, {status:'confirmed'}, {declared:{...declared,version:'4.25'}},
    {declared:{...declared,device:' '}}, {declared:{...declared,lighting:'a'.repeat(601)}},
    {expected:{...ue,box:{...ue.box,yaw:0}}}, {image:{...record.image,width:1280}},
    {image:{...record.image,format:'JPEG'}},
  ])assert.throws(()=>readReceipt({...record,...edit},sha256))
})

test('only the intended comparison script is served from output', async () => {
  const script=await resource('/compare/alignment.js')
  assert.match(script.type,/javascript/)
  assert.equal(script.body.toString(),read('output/alignment.js'))
  await assert.rejects(resource('/compare/Luma-UE5.html'),/Invalid gallery path/)
  await assert.rejects(resource('/compare/platform/frames.js'),/Invalid gallery path/)
})
