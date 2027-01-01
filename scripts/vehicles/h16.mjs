// Compare the same two projects with two editor builds. Keep the 24 s drive
// intact (including the first input and each brake) and don't pool trials.
// Only instrumentation timings and synthetic-route telemetry leave .tools.
import assert from 'node:assert/strict'
import {existsSync, mkdirSync, readFileSync, writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {gzipSync, gunzipSync} from 'node:zlib'
import {parseArgs} from 'node:util'
import {linkStats,checkLink} from '../live/link-stats.mjs'
import {displayTiming, routeHealth, summarize, verifyLongRoute} from './editor-live.mjs'

const load=file=>JSON.parse(readFileSync(file))
const round=n=>Math.round(n*100)/100
const ms=us=>round(us/1000)
function distribution(samples){
  if(!samples.length)return null
  const a=samples.slice().sort((x,y)=>x-y)
  const quantile=p=>ms(a[Math.ceil(a.length*p)-1])
  return {median:quantile(.5),p95:quantile(.95),max:ms(a.at(-1))}
}

// Simulation deltas belong to the ending frame. A skipped presentation
// still advanced the car: accumulate those steps to the next real scanout.
// Discard a pair if *any* intermediate sample crosses a pedal or speed edge.
export function motionTiming(frames,priorStepUs){
  if(!frames.some(f=>'bodyZ' in f || 'simUs' in f))return null
  const mm=[],timeMs=[]
  const clockStart=priorStepUs??frames[0].stepUs
  let sim=0,clockDrift=0,displayDrift=0,first,last,eligible=false
  for(const f of frames){
    assert(Number.isFinite(f.bodyZ) && Number.isSafeInteger(f.simUs) && f.simUs>=0,'Incomplete rendered motion')
    if(priorStepUs!=null || f!==frames[0])sim+=f.simUs
    clockDrift=Math.max(clockDrift,Math.abs(sim-(f.stepUs-clockStart)))
    if(f.speed<=1 || f.braking!==last?.braking)eligible=false
    if(!(f.presentedUs>0) || f.presentedUs===last?.presentedUs)continue
    if(last){
      const interval=f.presentedUs-last.presentedUs
      assert(interval>0,'Non-monotonic presentation')
      if(eligible){
        const distance=Math.abs(f.bodyZ-last.bodyZ)*1000
        mm.push(Math.abs((last.speed+f.speed)*interval/2000-distance))
        timeMs.push(Math.abs(sim-last.sim-interval)/1000)
      }
    }
    last={sim,bodyZ:f.bodyZ,speed:f.speed,braking:f.braking,presentedUs:f.presentedUs}
    first??=last
    eligible=f.speed>1
    displayDrift=Math.max(displayDrift,Math.abs(sim-first.sim-(f.presentedUs-first.presentedUs)))
  }
  assert(mm.length,'No continuous motion over 1 m/s')
  const precise=x=>Math.round(x*1000)/1000
  const p95=a=>precise(a.sort((x,y)=>x-y)[Math.ceil(.95*a.length)-1])
  const rms=a=>precise(Math.sqrt(a.reduce((n,x)=>n+x*x,0)/a.length))
  return {pairs:mm.length,p95Mm:p95(mm),rmsMm:rms(mm),p95Ms:p95(timeMs),rmsMs:rms(timeMs),
    // Whole run, including all stops and throttle/brake transitions. The
    // simulation clock follows CPU step timestamps, not the display phase.
    maxClockDriftMs:precise(clockDrift/1000),maxDisplayDriftMs:precise(displayDrift/1000)}
}

function trial(dir,run,displayLink){
  const path=join(dir,run)
  const {viewport,drawables,profile,rows}=load(join(path,'result.json'))
  assert(!profile && drawables===3,'Use the same three-drawable editor probe without --profile')
  const source=load(join(path,'trace/frames.json'))
  const link={}
  if(displayLink){
    const log=readFileSync(path+'.log','utf8')
    const useLink=/-b2?$/.test(run)
    assert.equal(log.includes('LUMA_DISPLAY_LINK='),useLink,'Wrong presentation path for '+run)
    if(useLink)link.sessions=linkStats(log)
  }
  const check=summarize(source,false,true)
  assert.deepEqual(check.viewport,viewport)
  assert.deepEqual(check.rows,rows)
  const health=routeHealth(source)
  verifyLongRoute(health)
  const frames=[],stop=[]
  let prev=0,priorStepUs
  for(const f of source){
    const cpuUs=f.us.reduce((a,b)=>a+b)
    const gap=f.time-prev-cpuUs
    assert(gap>=0 && gap<=6 && f.us.length===6,'Missing CPU sample')
    if(f.phase==='park')priorStepUs=f.stepUs
    const pose='bodyZ' in f || 'simUs' in f?{bodyZ:f.bodyZ,simUs:f.simUs}:{}
    if(f.phase==='drive'){
      assert(f.focus)
      const {age,time,inputUs,stepUs,acquireStartUs,acquireEndUs,surfaceUs,presentedUs,
        gpuBuffers,gpuTimed,gpuStartUs,gpuEndUs,position,speed,braking}=f
      frames.push({age,time,cpuUs,focus:f.focus,inputUs,stepUs,acquireStartUs,acquireEndUs,surfaceUs,presentedUs,
        gpuBuffers,gpuTimed,gpuStartUs,gpuEndUs,position,speed,braking,...pose})
    }
    if(f.phase==='brake')stop.push({age:f.age,time:f.time,cpuUs,focus:f.focus,speed:f.speed,braking:f.braking,...pose})
    prev=f.time
  }
  // Optional aggregate counters, covering only this segment. No process,
  // device names, application identifiers, command lines or project files.
  const activity=join(path,'activity.json')
  const counters=existsSync(activity)?load(activity).filter(f=>
    f.timeMs*1000>=frames[0].inputUs && f.timeMs*1000<=frames.at(-1).time
  ).map(({timeMs,editorUs,otherUs})=>({timeMs,editorUs,otherUs})):[]
  const power=existsSync(path+'-power')?readFileSync(path+'-power','utf8').match(/'((?:AC|Battery) Power)'/)?.[1]:null
  return {viewport,drawables,power:power??null,counters,health,frames,stop,priorStepUs,...link}
}

export function measure({viewport,drawables,power,counters,health,frames,stop,priorStepUs}){
  assert.equal(drawables,3)
  const diagnostics=verifyLongRoute(health)
  const measured=routeHealth([...frames.map(f=>({...f,phase:'drive'})),...stop.map(f=>({...f,phase:'brake'}))],['drive','brake'])
  assert.deepEqual(measured,health.slice(3,5))
  assert(frames.length>12 && frames.at(-1).age>=24e6)
  let prev=0
  const shown=[],runs=[]
  for(const f of frames){
    const gap=f.time-prev-(f.cpuUs??f.us.reduce((a,b)=>a+b))
    assert(f.focus && (!prev || gap>=0 && gap<=6),'Lost focus or missing drive sample')
    assert(Math.abs((f.time-f.age)-(frames[0].time-frames[0].age))<=1,'Non-monotonic route clock')
    assert(prev<=f.stepUs && f.stepUs<=f.inputUs && f.inputUs<=f.time,'CPU input order')
    assert(prev<=f.acquireStartUs && f.acquireStartUs<=f.acquireEndUs && f.acquireEndUs<=f.time)
    assert(Math.abs(f.acquireEndUs-f.acquireStartUs-f.surfaceUs)<=1)
    assert(f.gpuBuffers>=f.gpuTimed && f.gpuBuffers>0)
    if(f.gpuStartUs!==null)assert(f.gpuTimed===f.gpuBuffers && f.gpuEndUs>=f.gpuStartUs)
    if(f.presentedUs>0 && shown.at(-1)?.presentedUs!==f.presentedUs)shown.push(f)
    const [x,y,z]=f.position
    assert(x>-7 && x<-1 && y>0 && y<1 && z>-207 && z<8,'Off the start straight')
    assert(Number.isFinite(f.speed))
    if(!runs.length || f.braking!==runs.at(-1).braking)
      runs.push({braking:f.braking,peak:0})
    const run=runs.at(-1)
    run.peak=Math.max(run.peak,Math.abs(f.speed))
    run.end=Math.abs(f.speed)
    prev=f.time
  }
  assert.equal(runs.length,12,'Expected six acceleration and service brake cycles')
  runs.forEach((r,i)=>assert(i%2 ? r.braking && r.end<1 : !r.braking && r.peak>2,'Drive/brake cycle '+i))
  for(const f of stop){
    const gap=f.time-prev-f.cpuUs
    assert(f.braking && gap>=0 && gap<=6,'Missing brake sample')
    prev=f.time
  }
  const display=displayTiming(frames)
  const timed=shown.filter(f=>f.gpuStartUs!==null)
  assert(timed.length>0 && timed.every(f=>f.gpuStartUs>=f.inputUs-100 && f.presentedUs>f.inputUs),'Check GPU/CPU clocks or frame IDs')
  const late=frames.filter(f=>f.acquireStartUs>f.inputUs).length
  // First GPU start through last GPU end can include idle gaps. Do not add
  // these spans to CPU time, or interpret them as exclusive busy periods.
  const fromSample=f=>f.time-f.inputUs
  const afterSampleWait=f=>Math.max(0,f.acquireEndUs-Math.max(f.inputUs,f.acquireStartUs))
  const gpuOverlap=f=>Math.max(0,Math.min(f.gpuEndUs,f.acquireEndUs)-Math.max(f.gpuStartUs,f.acquireStartUs))
  const worst=shown.slice(1).reduce((worst,f,i)=>{
    const interval=f.presentedUs-shown[i].presentedUs
    if(worst && interval<=worst.interval)return worst
    return {interval,ageUs:f.age,waitUs:f.surfaceUs,inputToDisplayUs:f.presentedUs-f.inputUs,
      gpuSpanUs:f.gpuEndUs!==null?f.gpuEndUs-f.gpuStartUs:null}
  },null)
  const seconds=frames.at(-1).age/1e6
  const counterSpan=counters.at(-1)?.timeMs-counters[0]?.timeMs
  const rate=key=>round(counters.slice(1).reduce((n,c)=>n+c[key],0)/counterSpan)
  return {viewport,drawables,power,health,diagnostics,
    gpuClientMsPerSec:counterSpan>0?{editor:rate('editorUs'),other:rate('otherUs')}:null,
    frames:frames.length,seconds:round(seconds),metres:round(frames[0].position[2]-frames.at(-1).position[2]),
    peaksMps:runs.filter(r=>!r.braking).map(r=>round(r.peak)),lateAcquires:late,
    display,worst,gpuMissing:shown.length-timed.length,motion:motionTiming(frames,priorStepUs),
    ms:{
      wait:distribution(frames.map(f=>f.surfaceUs)),
      inputToSubmit:distribution(frames.map(fromSample)),
      inputToSubmitLessWait:distribution(frames.map(f=>fromSample(f)-afterSampleWait(f))),
      inputToDisplay:distribution(shown.map(f=>f.presentedUs-f.inputUs)),
      inputToGpu:distribution(timed.map(f=>f.gpuStartUs-f.inputUs)),
      gpuSpan:distribution(timed.map(f=>f.gpuEndUs-f.gpuStartUs)),
      gpuSpanOverlapWait:distribution(timed.map(gpuOverlap)),
      gpuEndToDisplay:distribution(timed.map(f=>f.presentedUs-f.gpuEndUs))
    }}
}

function compare(data,partial,displayLink){
  const rows={}
  let viewport
  assert(Object.keys(data).length>0,'No completed trials')
  const second=Object.keys(data).some(key=>key.endsWith('2'))
  // In the display link experiment b2 bounds GPU work on the same
  // three-drawable layer. Both variants share one measured control.
  const modes=displayLink ? ['a','b','b2'] : second ? ['a','b','a2','b2'] : ['a','b']
  for(const mode of modes){
    for(const scene of ['regent','circuit']){
      const key=scene+'-'+mode
      if(partial && !data[key])continue
      assert(data[key],'Missing '+key)
      const row=rows[key]=measure(data[key])
      const {sessions}=data[key]
      assert.equal(!!sessions,displayLink && mode.startsWith('b'))
      if(sessions){
        checkLink(sessions)
        assert.equal(sessions[0].capacity,mode==='b2'?2:undefined)
        const frames=row.health.reduce((sum,h)=>sum+h.frames,0)
        assert.equal(sessions.reduce((sum,s)=>sum+s.delivered,0),frames,'Wrong number of display link frames')
        row.sessions=sessions
      }
      viewport??=row.viewport
      assert.deepEqual(row.viewport,viewport,'Viewport changed')
    }
  }
  assert.equal(Object.keys(data).length,Object.keys(rows).length)
  assert.equal(new Set(Object.values(rows).map(r=>r.motion!==null)).size,1,'Do not compare old traces with rendered motion traces')
  return rows
}

function testMotion(){
  const hidden=[0,null,0].map(presentedUs=>({presentedUs,focus:false}))
  assert.throws(()=>displayTiming(hidden),/0 of 3, 0 focused/)
  const timestamps=times=>times.map(presentedUs=>({presentedUs,time:0,focus:true}))
  assert.throws(()=>displayTiming(timestamps([5,5])),/1 of 2, 2 focused/)
  assert.throws(()=>displayTiming(timestamps([10,5])),/Non-monotonic/)
  const displayed=displayTiming(timestamps([5000,5000,15000]))
  assert.equal(displayed.fps,100)
  assert.equal(displayed.duplicates,1)
  const frames=[0,1,2,3,4].map(i=>({
    stepUs:(i+1)*10000,presentedUs:[30000,40000,48000,58000,68000][i],
    bodyZ:[0,-.028,-.064,-.104,-.144][i],simUs:[10000,9000,11000,10000,10000][i],
    speed:[2,4,4,4,1][i],braking:i>=3
  }))
  // First two pairs have signed errors +2 and -4 mm, -1 and +3 ms.
  // Neither the brake switch nor the 1 m/s threshold is a valid pair.
  assert.deepEqual(motionTiming(frames,0),{pairs:2,p95Mm:4,rmsMm:3.162,p95Ms:3,rmsMs:2.236,
    maxClockDriftMs:1,maxDisplayDriftMs:2})
  for(const missing of [0,null,30000]){
    frames[1].presentedUs=missing
    const result=motionTiming(frames,0)
    assert.equal(result.pairs,1)
    assert.equal(result.rmsMm,10)
    assert.equal(result.rmsMs,2)
  }
  // A control edge on a skipped frame invalidates the entire pair, even
  // if the visible endpoints happen to have matching pedal states.
  frames[1].braking=true
  assert.throws(()=>motionTiming(frames,0),/No continuous motion/)
  const cadence=[8333,16667,8333,16667]
  let stepUs=0
  const even=cadence.map(simUs=>{
    stepUs+=simUs
    return {simUs,stepUs,presentedUs:stepUs+40000,bodyZ:4-2*stepUs/1e6,speed:2,braking:false}
  })
  assert.deepEqual(motionTiming(even,0),{pairs:3,p95Mm:0,rmsMm:0,p95Ms:0,rmsMs:0,
    maxClockDriftMs:0,maxDisplayDriftMs:0})
  assert.equal(motionTiming([{}]),null)
  assert.throws(()=>motionTiming([...frames,{}]),/Incomplete/)
}

if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{check:{type:'boolean'},'display-link':{type:'boolean',default:false},save:{type:'string'},'self-test':{type:'boolean'}}})
  testMotion()
  if(values['self-test']){
    assert(!positionals.length && !values.save && !values.check)
    console.log('H16 · motion timing checks passed')
    process.exit(0)
  }
  assert(positionals.length===1 && !(values.check&&values.save),'h16.mjs RUNS [--save NEW_DIR] | --check EVIDENCE')
  const [dir]=positionals
  let data
  if(values.check)data=JSON.parse(gunzipSync(readFileSync(join(dir,'h16.gz'))))
  else{
    data={}
    for(const scene of ['regent','circuit'])for(const mode of ['a','b','a2','b2']){
      const run=scene+'-'+mode
      if(existsSync(join(dir,run,'result.json'))){
        try{data[run]=trial(dir,run,values['display-link'])}
        catch(error){throw new Error(run+' · '+error.message,{cause:error})}
      }
      else if(values.save)assert(!existsSync(join(dir,run)),'Incomplete '+run)
    }
  }
  const rows=compare(data,!values.save && !values.check,values['display-link'])
  if(values.check)assert.deepEqual(rows,load(join(dir,'h16.json')))
  for(const [run,row] of Object.entries(rows)){
    if(row.diagnostics)console.warn(run,'· Diagnostic phases only:',row.health
      .filter(h=>h.lostFocus || h.phase==='rest'&&h.moving)
      .map(h=>h.phase+' lost='+h.lostFocus+' moving='+h.moving).join(', '))
  }
  if(values.save){
    mkdirSync(values.save,{recursive:true})
    writeFileSync(join(values.save,'h16.gz'),gzipSync(JSON.stringify(data)),{flag:'wx'})
    writeFileSync(join(values.save,'h16.json'),JSON.stringify(rows,null,2)+'\n',{flag:'wx'})
  }
  console.table(Object.entries(rows).map(([run,{display:d,ms,metres,gpuMissing,gpuClientMsPerSec,power}])=>({
    run,metres,power,other:gpuClientMsPerSec?.other,fps:d.fps,p95:d.p95Ms,max:d.maxMs,over33:d.over33ms,
    wait95:ms.wait.p95,cpu95:ms.inputToSubmitLessWait.p95,gpu95:ms.gpuSpan.p95,missing:gpuMissing,
    input50:ms.inputToDisplay.median,input95:ms.inputToDisplay.p95})))
  if(Object.values(rows)[0].motion)console.table(Object.entries(rows).map(([run,{motion}])=>({run,...motion})))
}
