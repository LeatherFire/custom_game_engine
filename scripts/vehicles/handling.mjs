// Recompute the real Metal frame distributions and the shadow comparisons.
// These records contain no machine IDs or personal project paths.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {gunzipSync} from 'node:zlib'
import {json} from '../projects/project.mjs'
import {evidence} from '../scenes/report.mjs'
import {driveIntervals,summarize} from './editor-live.mjs'
import {comparePools} from './drawables.mjs'
import {measure} from './shadow-motion.mjs'

const dir='output/handling'
const {read,picture,fingerprint}=evidence(dir)
const results={}
for(const [key,level] of [['before',0],['after',3]]){
  const frames=read(key+'.json')
  const timing=summarize(frames)
  const shadow=measure(join(dir,'floor'+level+'.gz'))
  results[key]={timing,shadow}
  assert.deepEqual(timing.viewport,[0,156,1920,972])
  assert(timing.rows.every(v=>!v.outOfFocus && v.seconds>=3))
  assert(timing.rows[3].peakMps>4 && timing.rows[5].peakMps<1)
  for(const row of timing.rows){
    const section=frames.filter(f=>f.phase===row.phase).slice(-row.frames)
    row.refresh=section.filter(f=>f.gi[3]||f.reflection[0]).length
  }
}
const pointer=evidence(join(dir,'drag'))
const motions=pointer.read('drag.json')
assert.deepEqual(motions.map(t=>t.view),['chase','seat','studio'])
for(const {view,maxErrorDeg,speedMps,frames,reset} of motions){
  assert.equal(frames,128)
  assert.equal(reset,true)
  assert(maxErrorDeg>=0 && maxErrorDeg<.15,view)
  assert(view==='studio'?Math.abs(speedMps)<.1:speedMps>2)
  const hashes=['start','look','return','reset'].map(frame=>pointer.picture(view+'-'+frame,[2112,1528]))
  assert(hashes[0]!==hashes[1] && hashes[1]!==hashes[2])
}
const intervals=pointer.read('intervals.json')
assert.deepEqual(intervals,driveIntervals(JSON.parse(gunzipSync(readFileSync(join(dir,'repeat.gz'))))))
assert.equal(intervals.length,128)
assert.equal(intervals.filter(us=>us>100000).length,38)
const turning=pointer.read('turning.json')
assert.deepEqual(turning.map(t=>[t.view,t.key]),[
  ['chase','KeyA'],['chase','KeyD'],['seat','KeyA'],['seat','KeyD']
])
for(const {view,key,degrees,maxYawErrorDeg,maxDriftM,speedMps,maxBackM,longestStepM} of turning){
  const left=key==='KeyA'
  assert((left?-degrees:degrees)>180 && speedMps>2)
  assert(maxYawErrorDeg>=0 && maxYawErrorDeg<.001)
  assert(maxDriftM>=0 && maxDriftM<.00003)
  assert(maxBackM>=0 && maxBackM<.001 && longestStepM>0)
  pointer.picture('turn-'+view+'-'+(left?'left':'right'),[2112,1528])
}
pointer.fingerprint()
const idleFrames=JSON.parse(gunzipSync(readFileSync(join(dir,'idle75.gz'))))
results.longEdit=summarize(idleFrames,true)
const [long]=results.longEdit.rows
assert(long.seconds>74 && !long.outOfFocus && long.frames>1000)
assert.deepEqual(results.longEdit.viewport,results.after.timing.viewport)
// Separate CPU preparation from waiting for a drawable. GPU timestamp spans
// can overlap the wait and other applications. Never sum them with CPU time.
const inflate=name=>gunzipSync(readFileSync(join(dir,name+'.gz'))).toString()
function waits(name,{idle=false,activity=false,display=false}={}){
  const frames=JSON.parse(inflate(name))
  const counts=activity?read(name+'-activity.json'):[]
  if(activity)assert(counts.length>100)
  for(const item of counts){
    assert.deepEqual(Object.keys(item).sort(),['editorUs','otherUs','readMs','timeMs'])
    assert(Object.values(item).every(n=>Number.isSafeInteger(n)&&n>=0))
  }
  const span=new Map()
  if(name==='profile'){
    const [head,...rows]=inflate('passes.tsv').trim().split('\n')
    const [total,miss,pending]=head.split('\t').map(Number)
    for(const row of rows){
      const [index,ms]=row.split('\t',2).map(Number)
      assert(index>=0&&index<frames.length&&ms>=0)
      span.set(index,ms)
    }
    assert.equal(total,frames.length)
    assert.equal(span.size+miss+pending,total)
  }
  frames.forEach((f,i)=>{f.index=i})
  const data=summarize(frames,idle)
  if(idle)assert(data.rows[0].seconds>103)
  else assert(data.rows[3].peakMps>4 && data.rows[5].peakMps<1)
  assert.deepEqual(data.viewport,results.after.timing.viewport)
  for(const row of data.rows){
    const steady=frames.filter(f=>f.phase===row.phase).slice(-row.frames)
    const gpu=steady.map(f=>span.get(f.index)).filter(v=>v!==undefined)
    const ms=(array)=>Number((Math.max(...array)/1000).toFixed(3))
    row.surfaceOver33=steady.filter(f=>f.surfaceUs>1e6/30).length
    row.surfacePeakMs=ms(steady.map(f=>f.surfaceUs))
    row.preparePeakMs=ms(steady.map(f=>f.us[1]-f.surfaceUs))
    const total=f=>f.us.reduce((x,y)=>x+y)
    const longest=steady.reduce((a,b)=>total(b)>total(a)?b:a)
    row.surfaceInLongestFrameMs=Number((longest.surfaceUs/1000).toFixed(3))
    assert(row.surfaceOver33<=row.over33ms && !row.outOfFocus)
    if(display){
      const {shown,duplicates,zero,missing}=row.display
      assert.equal(shown+duplicates+zero+missing,row.frames)
      assert(shown>0 && row.display.fps>0)
    }
    if(gpu.length){
      row.gpuSamples=gpu.length
      row.gpuMedianMs=Number(gpu.sort((a,b)=>a-b)[Math.floor(gpu.length/2)].toFixed(2))
    }
  }
  if(!activity)return data
  // Fixed 5 s windows. Counters are grouped by the approximate end
  // of the sample, so short peaks cannot be assigned to one frame.
  data.windows=[]
  for(let start=0;start+5000<=frames.at(-1).time/1000;start+=5000){
    const window=ms=>ms>=start&&ms<start+5000
    const f=frames.filter(v=>window(v.time/1000)), a=counts.filter(v=>window(v.timeMs))
    const sum=(rows,k)=>Math.round(rows.reduce((n,r)=>n+r[k],0)/1000)
    data.windows.push({startMs:start,frames:f.length,waitMs:sum(f,'surfaceUs'),samples:a.length,
      editorMs:sum(a,'editorUs'),othersMs:sum(a,'otherUs')})
  }
  return data
}
results.idle105=waits('idle105',{idle:true,activity:true})
results.profile=waits('profile',{activity:true})
results.repeat=waits('repeat')
results.repeatIdle=waits('repeat-idle',{idle:true})
results.display=waits('display',{display:true})
results.displayIdle=waits('display-idle',{idle:true,display:true})
results.pools=comparePools(readFileSync(join(dir,'drawables.gz')))
// Same 240-frame window as the native replay. Cross-check the values
// in the held graph, independent of repaint times in the capture program.
assert.notEqual(picture('timing-en',[2112,1528]),picture('timing-tr',[2112,1528]))
{
  const frames=JSON.parse(inflate('repeat-idle'))
  const start=frames.findIndex(f=>f.age>=5e6)
  const peak=frames.reduce((i,f,k)=>k>=start&&f.surfaceUs>=frames[i].surfaceUs?k:i,start)
  const first=Math.max(start,Math.min(peak-120,frames.length-240))
  const subset=frames.slice(first,first+240)
  const durations=subset.map(f=>f.us.reduce((a,b)=>a+b)/1000).sort((a,b)=>a-b)
  const mean=fn=>Number((subset.reduce((a,f)=>a+fn(f),0)/subset.length/1000).toFixed(2))
  results.chart={first,count:subset.length,over:durations.filter(ms=>ms>1000/30).length,
    peakMs:durations.at(-1),p95Ms:durations[Math.ceil(.95*durations.length)-1],
    waitMs:mean(f=>f.surfaceUs),workMs:mean(f=>f.us.slice(2).reduce((a,b)=>a+b))}
  assert.equal(results.chart.count,240)
}
const {before,after}=results
for(const region of ['tail','contact','edge'])
  assert(after.shadow.travel[region].pixelDelta<before.shadow.travel[region].pixelDelta)
const {stillOn:on,stillOff:off}=after.shadow
assert(Math.abs(on.paint.mean-off.paint.mean)<1 && on.lamp.mean-off.lamp.mean>30)
for(const frame of [183,297,350])picture('f'+frame,[1280,720])
const sleep=read('standby.json')
const stage=name=>{
  const item=sleep.find(v=>v.label===name)
  assert(item,name)
  return item
}
const warm=stage('settled')
assert(warm.idle && warm.draws>=64 && !warm.continuous)
assert(stage('idle').ms-warm.ms>=2000)
for(const key of ['idle','overlay'])assert.equal(stage(key).draws,warm.draws)
assert(stage('overlay').overlays>stage('idle').overlays)
assert(stage('new-light').draws>warm.draws)
assert(stage('placed').dirty && !stage('undo').dirty)
assert.notDeepEqual(stage('camera').camera,stage('placed').camera)
assert(!stage('continuous').idle && stage('back-to-idle').idle)
assert(!stage('play').idle && !stage('play').editing && stage('stop').idle)
const yaw=({camera:{eye:e,target:t}})=>Math.atan2(t[0]-e[0],e[2]-t[2])
for(const [key,offset] of [['past-inspector',240],['regrab',0],['away',240],['toolbar-reset',0]]){
  const sample=stage(key)
  const diff=yaw(sample)-yaw(stage('play'))-offset/320
  assert(sample.throttle && !sample.idle && !sample.editing,key)
  assert(Math.abs(Math.atan2(Math.sin(diff),Math.cos(diff)))*180/Math.PI<.15,key)
}
assert(stage('toolbar-reset').speed>stage('past-inspector').speed)
const turns=read('turns.json')
assert.deepEqual(turns.rates,[30,60,120])
assert.equal(turns.stepHz,120)
assert.equal(turns.holdSeconds,30)
assert.equal(turns.results.length,18)
for(const id of ['coupe','kora','regent'])for(const steer of [-1,1])for(const sec of [0,5,10]){
  const row=turns.results.find(r=>r.id===id && r.runUpSeconds===sec && r.steer===steer)
  assert(row?.baseline)
  for(const run of [row.native,row.wasm]){
    assert(run.minKmh>12 && run.backwardsM===0 && run.turns*steer< -1)
    assert(Math.abs(run.minKmh-row.native.minKmh)<.01)
  }
}
if(process.argv.includes('--reviewed'))writeFileSync(join(dir,'results.json'),json(results))
else assert.deepEqual(read('results.json'),results)
fingerprint()
console.log('H15 · 2 × 6 Metal phases · 75s + 105s continuous edit · drawable + GPU trace · 3 camera modes · 4 steering and drag replays · standby · 18 turns × 3 rates × 2 hosts · brake and shadow pixels')
