// Six native phases. No frame capture or synthesis. Only explicit --activity
// samples system GPU counters and keeps aggregate durations.
import assert from 'node:assert/strict'
import {execFileSync,spawn} from 'node:child_process'
import {readFileSync,writeFileSync,rmSync,mkdirSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {activity} from './activity.mjs'
import {engine,json} from '../projects/project.mjs'

const stages=['edit','studio','park','drive','brake','rest']
const percentile=(a,p)=>a.slice().sort((a,b)=>a-b)[Math.ceil(p*a.length)-1]
const value=n=>Math.round(n*100)/100
// H16 compares only the 24 s run and checks its entire 4 s stop. Retain
// activity and focus in the surrounding phases, including their warmups.
export function routeHealth(frames,phases=stages){
  return phases.map(phase=>{
    const samples=frames.filter(f=>f.phase===phase)
    assert(samples.length,'Missing route phase '+phase)
    return {phase,frames:samples.length,elapsedUs:samples.at(-1)?.age,
      lostFocus:samples.filter(f=>!f.focus).length,
      moving:samples.filter(f=>Math.abs(f.speed)>.1).length,
      missingSpeed:samples.filter(f=>!Number.isFinite(f.speed)).length,
      peakMps:value(Math.max(...samples.map(f=>Math.abs(f.speed))))}
  })
}
export function verifyLongRoute(health){
  assert.deepEqual(health.map(h=>h.phase),stages)
  const [,,,drive,brake,rest]=health
  assert(drive.elapsedUs>=24e6 && brake.elapsedUs>=4e6,'Incomplete H16 drive or stop')
  assert(!drive.lostFocus && !brake.lostFocus,'Focus lost during the H16 drive or stop')
  assert(!drive.missingSpeed && !brake.missingSpeed && drive.peakMps>4 && !brake.moving,
    'Incomplete speed telemetry, no acceleration or movement during the final stop')
  return health.some(h=>h.lostFocus) || rest.moving>0
}
// One callback per submitted drawable. A zero timestamp means Metal did not
// present it. Missing callbacks and the first interval are kept out of the rate.
export function displayTiming(steady) {
  // Two callbacks may refer to the same scanout. Preserve the first
  // submission (longer wait) and count the duplicate separately. Don't
  // sort timestamps, which would hide an inversion.
  const callbacks=steady.filter(r=>r.presentedUs>0)
  const shown=callbacks.filter((r,i)=>!i || callbacks[i-1].presentedUs!==r.presentedUs)
  if(shown.length<2){
    const focused=steady.filter(r=>r.focus).length
    assert.fail(`Too few distinct Metal presentations (${shown.length} of ${steady.length}, ${focused} focused). Check display visibility and window focus. No display FPS.`)
  }
  const times=shown.map(r=>r.presentedUs)
  const intervals=times.slice(1).map((t,i)=>(t-times[i])/1000)
  assert(intervals.every(t=>t>0),'Non-monotonic Metal presented times')
  const delay=shown.map(r=>(r.presentedUs-r.time)/1000)
  // Presented times are rounded to the nearest microsecond, so an exact
  // 30 Hz scan may alternate between 33333 and 33334.
  const above=us=>times.reduce((n,t,i)=>n+Number(i>0 && t-times[i-1]>Math.ceil(us)),0)
  let slowest=0
  for(let i=32;i<times.length;i++)slowest=Math.max(slowest,times[i]-times[i-32])
  return {
    shown:shown.length,duplicates:callbacks.length-shown.length,zero:steady.filter(r=>r.presentedUs===0).length,
    missing:steady.filter(r=>r.presentedUs==null).length,
    fps:value(intervals.length*1e6/(times.at(-1)-times[0])),
    medianMs:value(percentile(intervals,.5)),p95Ms:value(percentile(intervals,.95)),
    maxMs:value(Math.max(...intervals)),over33ms:above(1e6/30),over50ms:above(50000),
    worst32fps:slowest?value(32e6/slowest):null,
    medianSubmitToDisplayMs:value(percentile(delay,.5)),p95SubmitToDisplayMs:value(percentile(delay,.95))
  }
}
export function summarize(frames,idle=false,long=false) {
  const viewport=frames[0].viewport
  assert(frames.every(f=>f.viewport.every((x,i)=>x===viewport[i])),'Viewport changed during the measurement')
  const rows=[]
  for(const phase of idle?['edit']:stages){
    const section=frames.filter(f=>f.phase===phase)
    const steady=section.filter((_,i)=>i>0 && section[i-1].age>=750000)
    // Each phase ends on elapsed time. A slow GPU can miss a 32-frame
    // window even though it recorded the entire phase. Never discard a
    // stall or manufacture a 32-frame rate from a shorter window.
    const seconds=idle?5:[9,7,7,long?24:6,4,6][stages.indexOf(phase)]
    assert(steady.length>=2 && section.at(-1).age>=seconds*1e6,phase+' · incomplete')
    const times=steady.map(r=>r.us.reduce((a,b)=>a+b)/1000)
    const sum=times.reduce((a,b)=>a+b)
    let worst32=0
    for(let n=32;n<=times.length;n++)
      worst32=Math.max(worst32,times.slice(n-32,n).reduce((a,b)=>a+b))
    const drops=steady.filter((_,i)=>times[i]>1000/30)
    const p95=[0,1,2,3,4,5].map(i=>value(percentile(steady.map(row=>row.us[i]/1000),.95)))
    rows.push({phase,frames:steady.length,seconds:value(sum/1000),fps:value(steady.length*1000/sum),
      worst32fps:worst32?value(32000/worst32):null,medianMs:value(percentile(times,.5)),p95Ms:value(percentile(times,.95)),
      maxMs:value(Math.max(...times)),over33ms:drops.length,firstMs:value(section[0].us.reduce((a,b)=>a+b)/1000),
      outOfFocus:steady.filter(r=>!r.focus).length,
      peakMps:value(Math.max(...steady.map(r=>Math.abs(r.speed)))),p95,
      ...('presentedUs' in steady[0]?{display:displayTiming(steady)}:{})})
  }
  const deferred=frames.some(f=>f.acquireStartUs>f.inputUs)
  const columns=deferred?['events','toStep','script','renderWithAcquire','panel','submit']
    :['events','acquire','script','render','panel','submit']
  return {viewport,warmupMsPerPhase:750,columns,rows}
}

// Use the simulation timestamp, reconstructing it from rounded wall times
// only for historical runs recorded before the deferred-acquire experiment.
// The replay keeps the time deltas but replaces scripted braking with W + A/D.
export function driveIntervals(frames) {
  const result=[]
  let previous
  for(const f of frames){
    const step=f.stepUs??(f.time-f.us.slice(2).reduce((sum,n)=>sum+n,0))
    if(f.phase==='drive'||f.phase==='brake'){
      assert(f.focus && step>previous)
      result.push(step-previous)
    }
    previous=step
  }
  return result
}

export function testEditor(binary) {
  if(binary)return resolve(binary)
  execFileSync('cargo',['rustc','--release','--locked','--features','editor','--bin','luma-engine','--','--cfg','luma_editor_check'],{cwd:engine,stdio:'inherit'})
  return join(engine,'target/release/luma-engine')
}

if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{profile:{type:'boolean'},activity:{type:'boolean'},idle:{type:'string'},long:{type:'boolean'},binary:{type:'string'},drawables:{type:'string'}}})
  assert.equal(positionals.length,2,'editor-live.mjs PROJECT NEW_OUTPUT [--idle 30 | --long] [--profile] [--activity] [--binary PROBE --drawables 2|3]')
  assert(!(values.long&&values.idle),'Use either --idle or --long')
  const [project,out]=positionals.map(p=>resolve(p))
  const document=join(project,'scenes/main.luma.scene.json')
  assert(JSON.parse(readFileSync(document)).nodes[0].vehicle,'First scene object must be a car')
  if(values.idle)assert(Number(values.idle)>=5 && Number(values.idle)<=120)
  mkdirSync(out)
  const state=join(out,'state')
  mkdirSync(state)
  const trace=join(out,'trace')
  const env={...process.env,LUMA_EDITOR_DRIVE_TRACE:trace,LUMA_EDITOR_PROJECTS:join(state,'projects'),
    LUMA_EDITOR_EDITS:join(state,'edits'),LUMA_EDITOR_LAYOUT:join(state,'layout'),LUMA_EDITOR_SAMPLES:join(state,'samples')}
  if(values.idle)env.LUMA_EDITOR_IDLE_SECONDS=values.idle
  else delete env.LUMA_EDITOR_IDLE_SECONDS
  if(values.long)env.LUMA_EDITOR_LONG_DRIVE='1'
  else delete env.LUMA_EDITOR_LONG_DRIVE
  const exe=testEditor(values.binary)
  delete env.LUMA_PROBE_DRAWABLES
  if(values.drawables!==undefined){
    assert(['2','3'].includes(values.drawables)&&values.binary,'The pool comparison requires a Metal presentation probe')
    env.LUMA_PROBE_DRAWABLES=values.drawables
  }
  const stderr=values.activity||values.drawables?'pipe':'inherit'
  const proc=spawn(exe,['--document',document,...values.profile?['--profile']:[]],{cwd:engine,env,stdio:['pipe','ignore',stderr],timeout:180000})
  const finish=values.activity?activity(proc):null
  let messages=''
  if(values.drawables)proc.stderr.on('data',chunk=>{messages+=chunk})
  if(proc.stderr) proc.stderr.pipe(process.stderr,{end:false})
  try{
    await new Promise((ok,fail)=>{
      proc.on('error',fail)
      proc.on('close',(code,sig)=>code===0?ok():fail(Error('Editor '+(sig??code))))
    })
  }finally{rmSync(state,{recursive:true,force:true})}
  const frames=JSON.parse(readFileSync(join(trace,'frames.json')))
  const report=summarize(frames,!!values.idle,!!values.long)
  if(values.long)report.health=routeHealth(frames)
  if(values.drawables){
    const counts=[...messages.matchAll(/^LUMA_PROBE_DRAWABLES=(\d+)$/gm)].map(match=>Number(match[1]))
    assert(counts.length>0 && counts.every(n=>n===Number(values.drawables)) && report.rows.every(row=>row.display),
      'Unexpected CAMetalLayer pool size or missing Metal timestamps')
    report.drawables=counts.at(-1)
  }
  report.profile=!!values.profile
  if(finish){
    const data=finish()
    if(data.length)writeFileSync(join(out,'activity.json'),json(data),{flag:'wx'})
    else console.warn('GPU counters unavailable. No activity report written.')
  }
  writeFileSync(join(out,'result.json'),json(report),{flag:'wx'})
  console.table(report.rows)
  if(report.rows[0].display)console.table(report.rows.map(({phase,display})=>({phase,...display})))
  if(values.long){
    console.table(report.health)
    if(verifyLongRoute(report.health))console.warn('Focus loss or movement outside the H16 drive and stop. Other phases are diagnostic only.')
  }else{
    assert(!report.rows.some(r=>r.outOfFocus),'Focus lost. Retain for diagnostics only.')
    if(!values.idle)assert(report.rows[3].peakMps>4 && report.rows[5].peakMps<1,'Drive/release failed')
  }
}
