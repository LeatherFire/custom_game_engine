// R07. Use fresh game projects, never an existing game or an editor profile.
import assert from 'node:assert/strict'
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {parseArgs} from 'node:util'
import {engine,readProject} from '../projects/project.mjs'
import {sceneFile,validateScenes} from '../projects/resources.mjs'
import {fixture,run,digest,load,save,distribution} from '../scenes/verify.mjs'
import {measure} from './physics.mjs'
import {compareMix} from './mix.mjs'
import {checkSedan} from './sedan.mjs'
import {createRegent,track} from './regent.mjs'
import {circuit} from './create.mjs'
import {checkDrive} from './browser.mjs'
import {sampleSeat} from './seat.mjs'
import {prediction} from './predict.mjs'
import {showcase} from './film.mjs'
import {checkLamps,windshield} from './lamps.mjs'
import {inventory} from './inventory.mjs'
import {audit} from './inspect.mjs'

export function malformed(root,document){
  const {game}=readProject(root)
  validateScenes(root,game)
  // Exercise the same validator as J01 without changing the scene on disk.
  const reject=(code,mutate)=>{
    const doc=load(document)
    mutate(doc.nodes.find(n=>n.id==='regent').vehicle)
    assert.throws(()=>validateScenes(root,game,{main:JSON.stringify(doc)}),{code})
  }
  reject('SCENE_ASSET',v=>v.panels.find(p=>p.upperModel).upperModel='assets/lost.glb')
  reject('SCENE_ASSET',v=>v.instruments.selector.model='assets/lost.glb')
  reject('SCENE_LAMP',v=>v.lamps.brake.materials[0]='Lost stop light')
  reject('SCENE_DOCUMENT',v=>v.panels.push(v.panels.find(p=>p.id==='hood')))
  reject('SCENE_DOCUMENT',v=>v.panels.find(p=>p.id==='hood').axis=[0,0,0])
  reject('SCENE_DOCUMENT',v=>v.instruments.speedometer.axis=[0,0,0])
  reject('SCENE_DOCUMENT',v=>v.instruments.fullScaleMps=0)
}

export function compareDrive(proof){
  const ts=load(join(proof,'ts-metal.json')),rust=load(join(proof,'rust-metal.json'))
  assert.equal(ts.frames,rust.frames)
  assert.deepEqual(ts.gears,rust.gears)
  assert.equal(ts.samples.length,rust.samples.length)
  assert.equal(ts.abs,rust.abs)
  const diff=Math.max(...ts.samples.map(([frame,position,speed,gear,rpm,steering,error,selector],i)=>{
    const [other,p,v,g,r,s,e,m]=rust.samples[i]
    assert.equal(frame,other)
    assert.equal(gear,g)
    assert(Math.abs(v-speed)<.1 && Math.abs(r-rpm)<10)
    assert(Math.abs(s-steering)<.5 && Math.abs(e-error)<.5 && Math.abs(m-selector)<.001)
    return Math.hypot(...p.map((x,j)=>x-position[j]))
  }))
  assert(diff<.02,'TS/Rust positions diverged by '+diff+' m')
  return diff
}

export async function studio(root,proof,env){
  const document=join(root,sceneFile('main'))
  malformed(root,document)
  const fit=load(join(engine,'scripts/vehicles/regent-source.json')).fit
  save(join(proof,'models.json'),inventory(load(document),root,()=>fit))
  save(join(proof,'inspection.json'),await audit(root,'assets/vehicles/regent'))
  save(join(proof,'grid-inspection.json'),await audit(root))
  for(const mode of ['panels','lamps']){
    console.log(run(root,join(engine,'target/release/examples/vehicle_studio'),
      [proof,document,'regent',mode]).stdout)
  }
  run(root,join(engine,'target/release/examples/vehicle_studio'),
    [proof,document,'regent','pit','driver'],{VEHICLE_STUDIO_EV:'-.14',VEHICLE_STUDIO_FRAMES:'32'})
  const glass=windshield(join(proof,'regent-driver.png'))
  save(join(proof,'windshield.json'),glass)
  assert(glass.dark<100,'Unexpected dark band in the fixed driver view')
  run(engine,'cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
    'panel_studio_restores_document_with_metal','--','--ignored','--test-threads=1','--nocapture'],
    {...env,LUMA_VEHICLE_TEST_PROJECT:root,LUMA_VEHICLE_CAPTURE:proof})
}

export async function drive(root,proof,lang,movie){
  writeFileSync(join(root,sceneFile('draft')),'not a project input')
  const {mac}=await distribution(root,proof,lang)
  const video=movie && lang==='ts'?['--movie']:[]
  console.log(run(mac,join(engine,'target/release/examples/regent_check'),[lang,proof,...video]).stdout)
  await checkDrive(root,join(proof,lang+'-web'),true)
  if(lang==='ts')await checkLamps(root,proof,'regent')
  await sampleSeat(root,proof,lang)
}

export function obstacles(){
  const doc=circuit()
  const subject=track().nodes.find(n=>n.vehicle)
  doc.nodes=[{...subject,parent:'fleet'},...doc.nodes.filter(n=>!n.vehicle)]
  return doc
}

export async function verify(where,movie){
  const {work,proof,env}=fixture(where,'r07')
  checkSedan()
  const data=measure(work,true,track,obstacles)
  save(join(proof,'physics.json'),data)
  run(engine,'cargo',['build','--release','--locked','--features','editor,diagnostics,audio-check',
    '--example','regent_check','--example','vehicle_studio'])
  for(const lang of ['ts','rust']){
    const root=createRegent(join(work,lang),lang)
    const document=join(root,sceneFile('main'))
    const file=join(root,lang==='ts'?'src/main.ts':'src/lib.rs')
    const source=join(engine,'scripts/vehicles/regent.'+(lang==='ts'?'ts':'rs'))
    assert.equal(digest(document),data.circuitSha256)
    assert.equal(digest(file),digest(source))
    if(lang==='ts'){
      await studio(root,proof,env)
      if(movie)showcase(root,document,proof)
    }
    await drive(root,proof,lang,movie)
    if(lang==='ts')await prediction(work)
    assert.equal(digest(document),data.circuitSha256)
    assert.equal(digest(file),digest(source))
  }
  compareMix(proof,true)
  console.log('R07 ·',proof,'· Metal TS ↔ Rust ·',compareDrive(proof),'m')
}
if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{movie:{type:'boolean'}}})
  await verify(positionals[0],values.movie)
}
