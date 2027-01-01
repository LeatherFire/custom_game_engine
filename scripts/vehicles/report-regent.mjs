// R07 • Audit the source-to-player chain without creating new test projects.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {json} from '../projects/project.mjs'
import {evidence} from '../scenes/report.mjs'
import {impact} from './impact.mjs'
import {track} from './regent.mjs'
import {inventory} from './inventory.mjs'
import {views,checkSedan,studioPng} from './sedan.mjs'
import {digest} from '../scenes/verify.mjs'
import {compareDrive,obstacles} from './verify-regent.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {span,checker} from './checker.mjs'
import {checkCluster} from './dial.mjs'
import {seatSeries} from './seat.mjs'
import {readings} from './readings.mjs'
import {recordedScene,reviewedModels,reviewedPhysics,reviewedLamps,reviewedAudio,reviewedWeb,reviewedLive,summary} from './review.mjs'

const dir='output/vehicles/regent'
const records=evidence(dir)
const {read,picture,delivery,fingerprint}=records
checkSedan()
const doc=recordedScene(track(),read('ts-package.json').sceneSha256)
assert.equal(doc.fog,false)
assert.deepEqual(doc.nodes.map(n=>n.id),['regent','camera','sun','grid'])
const grid=doc.nodes.at(-1)
assert.deepEqual(grid.body,{boxSize:[span,.25,span],grip:1})
assert.equal(grid.transform.position[1]+grid.body.boxSize[1]/2,0)
assert.equal(grid.mesh.model,'assets/vehicles/checker.glb')
assert(checker().equals(readFileSync(grid.mesh.model)))
reviewedModels(records,'assets/vehicles',['checker.glb'],'grid-inspection.json')
const spec=doc.nodes.find(n=>n.id==='regent').vehicle
const source=JSON.parse(readFileSync('scripts/vehicles/regent-source.json','utf8'))
const parts=inventory(doc,undefined,()=>source.fit)
assert.deepEqual(read('models.json'),parts)
const {instances,links,files}=parts.cars.regent
assert.deepEqual([instances,links,files],[64,38,28])
const models=reviewedModels(records,'assets/vehicles/regent')
assert.equal(Object.keys(models).length,29)
for(const [name,record] of Object.entries(models))assert.equal(source.files[name],record.sha256)
const course=new Set(doc.nodes.map(n=>n.mesh?.model).filter(Boolean))
const count=course.size+Object.keys(models).length+4
for(const check of Object.values(delivery(doc,count,{impact:impact(doc)}))){
  assert.deepEqual(check.codes,[])
  assert.deepEqual([check.vehicleParts,check.vehicleAssets],[instances,files])
}
const data=read('physics.json')
recordedScene(obstacles(),data.obstaclesSha256)
const n=reviewedPhysics(data,doc,['regent'])
for(const angle of views){
  const capture=readFileSync(join(dir,'blender-'+angle+'.png'))
  assert(studioPng(capture).equals(capture),'Remove Blender metadata from '+angle)
  picture('blender-'+angle,[1536,1024])
  picture('metal-'+angle,[1536,1024])
}
for(const key of ['body','open','bay','trunk','room','plan','section-door','chassis','lamps','live-hood','driver','track'])
  picture('editor-'+key,[2112,1528])
for(const name of ['regent-driver','before-glass','before-brake','before-off'])picture(name,[1600,900])
for(const pose of ['neutral','inverted'])picture('wheel-'+pose,[960,600])
const glass=read('windshield.json')
assert.deepEqual(glass.rect,[615,198,331,92])
assert(Number.isInteger(glass.dark)&&glass.dark>=0&&glass.dark<100)
reviewedLamps(records,'regent')
reviewedAudio(records,dir,true)
assert.deepEqual(read('showcase.json'),{width:1920,height:1080,fps:30,frames:1080,seconds:36,
  sha256:digest(join(dir,'showcase.mp4'))})
const seats={}
for(const lang of ['ts','rust']){
  const web=reviewedWeb(records,lang,true)
  checkCluster(web.cluster)
  const seat=read(lang+'-seat.json')
  assert.equal(seat.lang,lang)
  assert.equal(seat.inputs.scene,data.circuitSha256)
  assert.equal(picture(lang+'-seat',[1120,832]),seat.sha256)
  seats[lang]=seat
  const {badge,fast}=read('old-camera.json')[lang]
  assert(Math.hypot(badge.x-fast.x,badge.y-fast.y)>40)
  for(const name of ['driver','speed'])picture('old-camera-'+lang+'-'+name,[960,600])
  assert(web.panels.half>web.panels.shut+500 && web.panels.open>web.panels.half+500)
  const m=read(lang+'-metal.json')
  assert.deepEqual([m.language,m.frames,m.stepHz,m.abs],[lang,820,30,true])
  assert(m.peakKmh>100 && Math.abs(m.finalKmh)<.25 && m.gears.includes(2) && m.gears.includes(-1))
  assert(m.needleErrorDeg<.7 && m.maxSteeringDeg>22 && m.samples.length>=55)
  assert(m.seatFrames===184 && m.seatErrorMetres<.00002 && m.aimErrorMetres<.00002)
  for(const [,p,v,g,r,s,e,x] of m.samples){
    assert(p.length===3 && Number.isFinite(v) && r>0 && s>=0 && e>=0 && e<.7)
    const marker=spec.instruments.selector[g===-1?'reverse':g===0?'neutral':'drive']
    assert(Math.abs(x-marker[0])<.00002)
  }
  const leaves=spec.panels.filter(p=>p.angleDeg)
  assert.deepEqual(m.strokes.map(s=>s.frame),[26,74,121,160,285,605])
  for(const {frame,degrees} of m.strokes){
    assert.deepEqual(degrees.map(d=>d[0]),leaves.map(p=>p.id))
    for(const [i,[id,angle]] of degrees.entries()){
      const f=frame===121?1:frame===74&&id==='hood'?.5:0
      assert(Math.abs(angle-Math.abs(leaves[i].angleDeg)*f)<.25,id)
    }
  }
  for(const key of ['start','half','open','shut','coast','reverse','driver-r','driver','turn','speed','front','side','back','brake','stop'])
    picture(lang+'-metal-'+key,[1280,720])
}
const diff=compareDrive(dir)
const runs=[1,2].map(k=>read('live-'+k+'.json'))
assert.equal(runs[0].assetsSha256,runs[1].assetsSha256)
for(const run of runs)reviewedLive(run,data.circuitSha256,true)
const previous=structuredClone(doc)
delete previous.fog
for(const i of [1,2]){
  const control=read('fog-live-'+i+'.json')
  reviewedLive(control,sha(json(previous)),true)
  assert.equal(control.assetsSha256,runs[i-1].assetsSha256)
  assert.equal(control.metal.device,runs[i-1].metal.device)
  assert.equal(control.web.chrome,runs[i-1].web.chrome)
}
for(const angle of ['front','profile']){
  const size=[2560,1440]
  assert.notEqual(picture('fog-'+angle,size),picture('clear-'+angle,size))
}
const predicted=read('predicted-seat.json')
assert.equal(picture('predicted-seat',[1120,832]),predicted.sha256)
const seat=seatSeries(seats.ts,seats.rust,predicted)
readings(dir,records,seat,runs,process.argv.includes('--reviewed'))
const report='// Generated by scripts/vehicles/report-regent.mjs\nfigures.regent = '+json({
  ...summary(doc,data.log,'regent'),seat
})
const path=join(dir,'figures.js')
if(process.argv.includes('--reviewed'))writeFileSync(path,report)
else assert.equal(readFileSync(path,'utf8'),report)
fingerprint()
console.log('R07 ·',count,'varlık ·',views.length,'çift görüntü ·',n,'örnek · 4 paket · TS ↔ Rust',diff,'m')
