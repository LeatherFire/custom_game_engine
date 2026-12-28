// R03 · Keep probes and playable distributions separate. This creates new
// projects and captures only them; it never launches an existing user's game.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {parseArgs} from 'node:util'
import {engine} from '../projects/project.mjs'
import {sceneFile} from '../projects/resources.mjs'
import {fixture,run,digest,load,save,distribution} from '../scenes/verify.mjs'
import {measure} from './physics.mjs'
import {compareMix} from './mix.mjs'
import {checkLamps} from './lamps.mjs'
import {reel} from './film.mjs'
import {createCircuit} from './create.mjs'
import {checkDrive} from './browser.mjs'
import {checkManual} from './manual.mjs'
import {inventory} from './inventory.mjs'
import {audit} from './inspect.mjs'

export async function verify(where,movie){
  const {work,proof,env}=fixture(where,'r03')
  run(engine,process.execPath,['scripts/vehicles/make.mjs','--check'])
  const data=measure(work)
  save(join(proof,'physics.json'),data)
  run(engine,'cargo',['build','--release','--locked','--features','diagnostics,audio-check','--example','vehicle_check','--example','vehicle_studio'])
  for(const lang of ['ts','rust']){
    const root=createCircuit(join(work,lang),lang)
    const document=join(root,sceneFile('main'))
    assert.equal(digest(document),data.circuitSha256)
    const code=lang==='ts'?'src/main.ts':'src/lib.rs'
    const file=join(root,code)
    assert.deepEqual(readFileSync(file),readFileSync(join(engine,'scripts/vehicles/game.'+(lang==='ts'?'ts':'rs'))))
    if(lang==='ts'){
      const parts=inventory(load(document),root)
      save(join(proof,'models.json'),parts)
      save(join(proof,'inspection.json'),await audit(root))
      for(const [id,views] of [['kora',['hero','back','shock','lock']],['coupe',['hero','back','rim','tail']]]){
        const capture=run(root,join(engine,'target/release/examples/vehicle_studio'),
          [proof,document,id,'studio','large',...views],
          {VEHICLE_STUDIO_EV:id==='kora'?'0.24':'0.11',VEHICLE_STUDIO_FRAMES:'40'})
        console.log(capture.stdout)
        run(root,join(engine,'target/release/examples/vehicle_studio'),[proof,document,id,'lamps'])
        const angles=id==='kora'?['bend','verge','apex','return','high']:['bend']
        run(root,join(engine,'target/release/examples/vehicle_studio'),[proof,document,id,'pit',...angles])
      }
      if(movie)reel(root,document,proof)
      for(const name of ['drive_and_restore_with_metal','studio_returns_to_unsaved_circuit_with_metal']){
        run(engine,'cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
          name,'--','--ignored','--test-threads=1'],{...env,LUMA_VEHICLE_TEST_PROJECT:root,LUMA_VEHICLE_CAPTURE:proof})
      }
    }
    writeFileSync(join(root,sceneFile('draft')),'not a project input')
    const {mac}=await distribution(root,proof,lang)
    const video=(movie && lang==='ts')?['--movie']:[]
    run(mac,join(engine,'target/release/examples/vehicle_check'),[lang,proof,...video])
    await checkDrive(root,join(proof,lang+'-web'))
    await checkManual(root,join(proof,lang+'-manual'),lang)
    if(lang==='ts')for(const id of ['coupe','kora'])await checkLamps(root,proof,id)
    assert.equal(digest(document),data.circuitSha256)
    assert.equal(digest(file),digest(join(engine,'scripts/vehicles/game.'+(lang==='ts'?'ts':'rs'))))
  }
  const ts=load(join(proof,'ts-metal.json')),rust=load(join(proof,'rust-metal.json'))
  assert.equal(ts.frames,rust.frames)
  assert.deepEqual(ts.gears,rust.gears)
  assert.deepEqual(ts.abs,rust.abs)
  assert.equal(ts.airFrame,rust.airFrame)
  assert.equal(ts.airSeconds,rust.airSeconds)
  const diff=Math.max(...ts.samples.map(([frame,id,position],i)=>{
    const [other,pick,p]=rust.samples[i]
    assert.equal(frame,other)
    assert.equal(id,pick)
    return Math.hypot(...p.map((v,j)=>v-position[j]))
  }))
  assert(diff<.02,'TS/Rust positions diverged by '+diff+' m')
  compareMix(proof)
  console.log('R03 ·',proof,'· Metal TS ↔ Rust ·',diff,'m')
}
if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{movie:{type:'boolean'}}})
  await verify(positionals[0],values.movie)
}
