// Verify the exported assets and reviewed recordings without rebuilding Blender,
// launching the games or trusting the contents of a local build directory.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join,basename} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {json} from '../projects/project.mjs'
import {evidence} from '../scenes/report.mjs'
import {bodyAssets} from './breakaway.mjs'
import {impact} from './impact.mjs'
import {circuit} from './create.mjs'
import {circuitReadings} from './readings.mjs'
import {travelSeries} from './travel.mjs'
import {inventory} from './inventory.mjs'
import {checkKora,checkVela} from './atelier.mjs'

import {recordedScene,reviewedModels,reviewedPhysics,reviewedLamps,reviewedAudio,reviewedWeb,reviewedLive,summary} from './review.mjs'

const dir='output/vehicles'
const records=evidence(dir)
const {read,picture,delivery,fingerprint}=records
const doc=recordedScene(circuit(),read('ts-package.json').sceneSha256)
checkKora()
checkVela()
const generated=bodyAssets()
const parts=inventory(doc,undefined,undefined,generated)
assert.deepEqual(read('models.json'),parts)
assert.deepEqual(Object.values(parts.cars).map(c=>[c.instances,c.links]),[[16,4],[54,40]])
const crash=impact(doc)
const assets=[...Object.keys(parts.files),...[...doc.nodes,...crash.nodes].flatMap(n=>n.mesh?.model?[n.mesh.model]:[])]
const files=reviewedModels(records,'assets/vehicles',assets.map(p=>basename(p)),undefined,generated)
const names=Object.keys(files)
for(const test of Object.values(files))assert.equal(test.infos+test.hints,0)
assert(files['kora-shell.glb'].thick>0)
const checks=delivery(doc,names.length+6,{impact:crash})
for(const check of Object.values(checks)){
  assert.deepEqual(check.codes,[])
  assert.equal(check.vehicleAssets,Object.keys(parts.files).length)
  assert.equal(check.vehicleParts,Object.values(parts.cars).reduce((n,c)=>n+c.instances,0))
}

const data=read('physics.json')
const rows=data.log
const samples=reviewedPhysics(data,doc,['coupe','kora'])
for(const id of ['coupe','kora']){
  reviewedLamps(records,id)
  for(let i=0;i<6;i++)picture('studio-'+id+'-'+i,[1920,1348])
  for(const view of ['hero','back',...(id==='kora'?['shock','lock']:['rim','tail'])])
    picture(id+'-'+view,[2560,1440])
}

const edit=read('editor.json')
assert(edit.restored && edit.landed && edit.abs && edit.maxKmh>100 && edit.minimumGrip<.4)
assert(edit.firstAirFrame>0 && edit.firstAirFrame<edit.frames && edit.step===1/30)
assert(edit.links===parts.cars.kora.links && edit.linkLinesChanged===1 && edit.linkUndoRedo && edit.missingLinkRejected)
assert.equal(edit.measures,40)
assert(edit.maxMountMm-edit.minMountMm>50)
for(const key of ['kora-bend','coupe-bend','kora-verge','kora-apex','kora-return','kora-high'])picture(key,[1600,900])
picture('wheel-measure',[1920,1348])
picture('studio-measure',[1920,1348])
picture('circuit',[1280,720])
for(const view of ['tuning','telemetry','flight','coupe-hood','overhead','coupe-exterior',
  'kora-hood','kora-front-wheel','kora-rear-wheel'])picture(view,[1920,1348])

const renders=Object.create(null)
for(const lang of ['ts','rust']){
  const m=renders[lang]=read(lang+'-metal.json')
  assert.equal(m.language,lang)
  assert(m.frames===820 && m.stepHz===30 && m.samples.length===28)
  assert(m.peakKmh.every(v=>v>100) && m.finalKmh.every(v=>Math.abs(v)<.1))
  assert(m.landed && m.airSeconds>1 && m.minGrip<.4 && m.steer>0)
  assert.deepEqual(m.abs,[true,true])
  assert.deepEqual(m.gears,[3,3])
  for(const view of ['start','coupe','kora','jump','camera'])picture(lang+'-metal-'+view,[1280,720])

  reviewedWeb(records,lang)
  const manual=read(lang+'-manual.json')
  assert.deepEqual(manual.gears,[1,2,1,0,-1,1])
  assert(manual.kms>=36 && manual.reverse< -14)
  for(const view of ['second','reverse'])picture(lang+'-manual-'+view,[960,600])
}
for(const key of ['samples','airFrame','airSeconds','gears','abs'])assert.deepEqual(renders.ts[key],renders.rust[key])
reviewedAudio(records,dir)
// The first three pairs predate sound and lamp bindings. Keep their real digests.
const previous=circuit(false)
for(const {vehicle:v} of previous.nodes)if(v)delete v.damage
const sound=sha(json(previous))
for(const {vehicle:v} of previous.nodes)if(v){
  delete v.audio
  delete v.lamps
}
for(const prefix of ['before-live','live','quiet-live','sound-live']){
  const pair=[1,2].map(n=>read(prefix+'-'+n+'.json'))
  assert.equal(pair[0].assetsSha256,pair[1].assetsSha256)
  for(const trial of pair)reviewedLive(trial,prefix==='sound-live'?sound:sha(json(previous)))
}
const enabled=[1,2].map(n=>read('impact-live-'+n+'.json'))
assert.equal(enabled[0].assetsSha256,enabled[1].assetsSha256)
for(const trial of enabled)reviewedLive(trial,data.circuitSha256)
const travel=travelSeries(read('travel.json'),doc,read('before-travel.json'))
for(const film of ['studio','circuit','travel']){
  const bytes=readFileSync(join(dir,film+'.mp4'))
  assert(bytes.length>1000000 && bytes.toString('ascii',4,8)==='ftyp' && bytes.includes('avc1'))
  assert(bytes.includes('creativecommons.org/licenses/by/4.0'))
}
// Only include public configuration and verified results in the file:// viewer.
const figures=Object.fromEntries(['kora','coupe'].map(id=>[id,summary(doc,rows,id)]))
const stats='// Generated by scripts/vehicles/report.mjs\nconst figures = '+json(figures)+
  'const travelData = '+JSON.stringify(travel)+'\n'
const sheet=join(dir,'figures.js')
if(process.argv.includes('--reviewed'))writeFileSync(sheet,stats)
else assert.equal(readFileSync(sheet,'utf8'),stats)
circuitReadings(dir,records,process.argv.includes('--reviewed'))
fingerprint()
console.log('R03 ·',names.length,'GLB ·',rows.length,'sürüş ·',samples,'örnek · 4 oyun paketi · 3 Metal filmi')
