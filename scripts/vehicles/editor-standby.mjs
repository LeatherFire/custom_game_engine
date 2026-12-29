// Production has neither the test commands nor the timer servicing stdin.
import assert from 'node:assert/strict'
import {spawn} from 'node:child_process'
import {once} from 'node:events'
import {createInterface} from 'node:readline'
import {setTimeout as delay} from 'node:timers/promises'
import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {engine,json} from '../projects/project.mjs'

import {testEditor} from './editor-live.mjs'

const [project,out,binary]=process.argv.slice(2)
assert(project&&out,'editor-standby.mjs PROJECT NEW_OUTPUT [TEST_BINARY]')
mkdirSync(out)
const state=resolve(out,'state')
mkdirSync(state)
const env={...process.env,LUMA_EDITOR_PROJECTS:join(state,'projects'),LUMA_EDITOR_EDITS:join(state,'edits'),
  LUMA_EDITOR_LAYOUT:join(state,'layout'),LUMA_EDITOR_SAMPLES:join(state,'samples')}
delete env.LUMA_EDITOR_DRIVE_TRACE
const file=resolve(project,'scenes/main.luma.scene.json')
const source=readFileSync(file)
const proc=spawn(testEditor(binary),['--document',file],
  {cwd:engine,env,stdio:['pipe','pipe','inherit'],timeout:90000})
const done=once(proc,'close')
const input=createInterface({input:proc.stdout})[Symbol.asyncIterator]()
const send=s=>proc.stdin.write(s+'\n')
const samples=[]
const start=performance.now()
async function stateAt(label,ready=()=>true){
  for(let i=0;i<140;i++){
    if(i)await delay(100)
    send('standby')
    const {value}=await input.next()
    assert(value?.startsWith('LUMA_TEST '),'No answer from --cfg luma_editor_check')
    const v=JSON.parse(value.slice(10))
    if(!ready(v))continue
    const item={ms:Math.round(performance.now()-start),label,...v}
    samples.push(item)
    console.log(label,item.ms,v.draws,v.overlays,v.idle)
    return item
  }
  throw Error('No state: '+label)
}
try{
  const a=await stateAt('settled',s=>s.idle)
  assert(a.editing&&!a.continuous && a.draws>=64)
  await delay(2200)
  const b=await stateAt('idle')
  assert(b.idle&&b.draws===a.draws)
  send('repaint')
  const c=await stateAt('overlay',s=>s.overlays>b.overlays)
  assert(c.idle&&c.draws===b.draws)
  send('light')
  const d=await stateAt('new-light',s=>s.draws>c.draws)
  assert.notDeepEqual(d.flags,c.flags)
  const e=await stateAt('settled-again',s=>s.idle)
  assert(e.draws>=b.draws+64)
  send('box')
  const added=await stateAt('placed',s=>s.dirty&&s.idle&&s.draws>e.draws)
  assert(added.objects>e.objects)
  send('focus')
  const focus=await stateAt('camera',s=>s.draws>added.draws&&s.idle)
  assert.notDeepEqual(focus.camera,added.camera)
  send('undo')
  const undone=await stateAt('undo',s=>s.idle&&!s.dirty&&s.draws>focus.draws)
  assert.equal(undone.objects,e.objects)
  send('continuous')
  const f=await stateAt('continuous',s=>s.draws>undone.draws+80)
  assert(!f.idle&&f.continuous)
  send('continuous')
  const g=await stateAt('back-to-idle',s=>s.idle)
  send('play')
  const h=await stateAt('play',s=>s.draws>g.draws+80 && !s.editing)
  assert(!h.idle&&!h.editing)
  // Use the real window event router, including a release over the dock.
  // Measure orientation, not world position. The car keeps travelling.
  const azimuth=({camera:{eye:e,target:t}})=>Math.atan2(t[0]-e[0],e[2]-t[2])
  const origin=azimuth(h)
  const result=[]
  async function look(label,offset,...events){
    for(const name of events)send('look-'+name)
    // The first reply only acknowledges that the input queue was drained.
    // A toolbar click is dispatched after the egui pass. The new camera is
    // applied by the following simulation step, not by MouseInput itself.
    let receipt
    const sample=await stateAt(label,s=>{
      receipt??=s.draws
      return s.draws>=receipt+2 && s.throttle
    })
    const angle=azimuth(sample)-origin-offset/320
    const error=Math.abs(Math.atan2(Math.sin(angle),Math.cos(angle)))*180/Math.PI
    console.log(label,offset,'px',error.toFixed(5),'degrees error',sample.speed,'m/s')
    assert(error<.15,label+' · wrong heading')
    result.push(sample)
  }
  await look('past-inspector',240,'gas','start','down','right','up')
  await look('regrab',0,'new','down','left','up')
  await look('away',240,'left','down','new','up')
  await look('toolbar-reset',0,'top','down','up')
  assert(result.at(-1).speed>0 && result.at(-1).speed>result[0].speed)
  send('look-coast')
  send('play')
  const j=await stateAt('stop',s=>s.idle)
  assert(j.editing)
  send('quit')
  assert.deepEqual(await done,[0,null])
  assert.deepEqual(readFileSync(file),source)
  writeFileSync(join(out,'standby.json'),json(samples),{flag:'wx'})
}finally{
  if(proc.exitCode===null&&proc.signalCode===null)proc.kill()
  await done
  rmSync(state,{recursive:true,force:true})
}
