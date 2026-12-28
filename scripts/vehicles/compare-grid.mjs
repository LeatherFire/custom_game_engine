// Reuse the real Mac window and the packaged WebGPU player. Only the
// disposable control document inherits the old atmospheric rendering.
import assert from 'node:assert/strict'
import {copyFileSync,existsSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {engine,json} from '../projects/project.mjs'
import {sceneFile} from '../projects/resources.mjs'
import {run} from '../scenes/verify.mjs'
import {createRegent,track} from './regent.mjs'
import {measure} from './live.mjs'

export function captureGrid(source,fog,dir,proof) {
  const file=sceneFile('main')
  const control=track()
  delete control.fog
  assert.equal(readFileSync(join(source,file),'utf8'),json(track()))
  assert.equal(readFileSync(join(fog,file),'utf8'),json(control))
  run(engine,'cargo',['build','--release','--locked','--features','editor,diagnostics,audio-check',
    '--example','vehicle_studio'])
  for(const [name,path] of [['clear',source],['fog',fog]]){
    const folder=join(dir,name)
    run(path,join(engine,'target/release/examples/vehicle_studio'),
      [folder,join(path,file),'regent','pit','large','front','profile'],
      {VEHICLE_STUDIO_EV:'-.14',VEHICLE_STUDIO_FRAMES:'32'})
    for(const angle of ['front','profile'])
      copyFileSync(join(folder,'regent-'+angle+'.png'),join(proof,name+'-'+angle+'.png'))
  }
}

export async function compareGrid(work) {
  const proof=join(work,'proof')
  const source=join(work,'ts')
  const file=sceneFile('main')
  const clear=track()
  assert.equal(readFileSync(join(source,file),'utf8'),json(clear))
  const previous=structuredClone(clear)
  delete previous.fog
  const dir=mkdtempSync(join(work,'air-'))
  const fog=createRegent(join(dir,'control'),'ts')
  writeFileSync(join(fog,file),json(previous))
  run(fog,process.execPath,['luma.mjs','package'])
  captureGrid(source,fog,dir,proof)
  // Reverse the order on the second pass. Measure after all captures have finished.
  for(const [mode,i] of [['clear',1],['fog',1],['fog',2],['clear',2]]){
    const control=mode==='fog'
    const out=join(proof,(control?'fog-live-':'live-')+i+'.json')
    if(existsSync(out))throw Error('Use a fresh proof directory for '+out)
    console.log(mode,i)
    await measure(control?fog:source,out,true,control?previous:clear)
  }
}

if(import.meta.main)await compareGrid(resolve(process.argv[2]))
