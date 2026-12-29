// Reconcile the fixed-step native trajectories, both WebGPU games and the
// detachable pieces defined by the actual projects. No path into test folders.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {join} from 'node:path'
import {evidence} from '../scenes/report.mjs'
import {impact} from './impact.mjs'
import {circuit} from './create.mjs'
import {track} from './regent.mjs'

const dir='output/impact'
const {read,picture,fingerprint}=evidence(dir)
const parts=d=>d.detachedPanels.length+d.detachedWheels.length
function restored(sample) {
  const d=sample.damage
  assert(!d.hits&&!d.amount&&!d.disabled&&!d.exploded&&!d.smoking)
  assert.equal(parts(d),0)
  assert.equal(d.zone,null)
  assert(sample.rpm>0)
}
function inspect({damage:d},spec,partial){
  assert.equal(d.zone,'front')
  assert.equal(d.hits,1)
  assert(d.point.every(Number.isFinite)&&d.point[2]<0)
  assert.equal(d.disabled,!partial)
  assert.equal(d.exploded,!partial)
  assert(d.smoking)
  const delta=d.lastImpactMps
  const high=spec.damage.destroyMps??23
  const low=spec.damage.thresholdMps??3.5
  assert(Math.abs(d.amount-Math.min(1,(delta-low)/(high-low)))<1e-6)
  assert.equal(parts(d),partial?1:4)
  for(const panel of d.detachedPanels)assert(spec.damage.panels.some(p=>p.id===panel))
  for(const wheel of d.detachedWheels)assert(Number.isInteger(wheel)&&wheel>=0&&wheel<spec.wheels.length)
  assert.equal(new Set(d.detachedPanels).size,d.detachedPanels.length)
  assert.equal(new Set(d.detachedWheels).size,d.detachedWheels.length)
  if(partial)assert(d.amount<.78 && d.amount>=.4)
  else{
    assert(d.detachedWheels.length>0&&d.detachedPanels.length>0)
    assert(d.detachedPanels.some(p=>p==='hood'||p==='bonnet'))
  }
}
function movie(id,frames,hit) {
  const path=join(dir,'metal-'+id+'.mp4')
  const {streams,format}=JSON.parse(execFileSync('ffprobe',['-loglevel','error','-show_streams','-show_format','-of','json',path]))
  const [v,a]=streams
  assert.deepEqual([streams.length,v.width,v.height,v.avg_frame_rate,+v.nb_frames],[2,1280,720,'30/1',frames])
  assert.deepEqual([a.channels,+a.sample_rate],[2,48000])
  assert(Math.abs(+v.duration- +a.duration)<.04)
  if(id==='coupe')assert.match(format.tags.comment,/Eric Chadwick.*Darmstadt Graphics Group.*CC BY 4.0/)
  // The exported sound is the ordinary engine mix. Check for a non-silent
  // collision and recovery without interpreting it as a hardware recording.
  const mix=execFileSync('ffmpeg',['-nostdin','-v','error','-threads','1','-i',path,'-map','0:a','-f','f32le','-'],{maxBuffer:8<<20})
  const peak=(start,end)=>{
    let max=0
    for(let i=start*12800;i<end*12800;i+=4)max=Math.max(max,Math.abs(mix.readFloatLE(i)))
    return max
  }
  const levels=[peak(hit-26,hit-10),peak(hit-1,hit+7),peak(frames-17,frames-1)]
  assert(levels.every(n=>n>.001 && n<=1.05),String(levels))
  console.log(id,frames,'frames, approach / hit / reset',levels.map(n=>n.toFixed(3)))
}
for(const id of ['regent','coupe','kora']){
  const scene=impact(id==='regent'?track():circuit())
  const spec=scene.nodes.find(n=>n.id===id).vehicle
  const delta=[]
  const preview=read('editor-'+id+'.json')
  assert.deepEqual(preview.map(s=>s.stage),['hit','disabled','reset'])
  assert.deepEqual(preview.map(s=>s.frame-preview[0].frame),[0,66,106])
  for(const sample of preview.slice(0,2)){
    inspect(sample,spec,false)
    assert.equal(sample.rpm,0)
    delta.push(sample.damage.lastImpactMps)
  }
  restored(preview.at(-1))
  assert(preview.at(-1).speed>1)
  const images=preview.map(({stage})=>picture('editor-'+id+'-'+stage,[2112,1528]))
  assert.equal(new Set(images).size,3)
  for(const partial of [false,true]){
    const prefix=(partial?'partial-':'metal-')+id
    const trace=read(prefix+'.json')
    const hit=trace.findIndex(s=>s.damage.hits>0)
    assert(hit>100 && trace.length===hit+121)
    for(const [i,s] of trace.entries()){
      assert.equal(i,s.frame)
      assert(s.pos.every(Number.isFinite)&&Number.isFinite(s.speed))
      if(i<hit||i>=hit+82)restored(s)
      else inspect(s,spec,partial)
    }
    const last=trace[hit+76]
    assert(partial?last.rpm>0:last.rpm===0 && Math.abs(last.speed)<2)
    assert(trace.at(-1).speed>1)
    if(!partial){
      delta.push(last.damage.lastImpactMps)
      if(process.argv.includes('--video'))movie(id,trace.length-10,hit-10)
    }
    for(const name of partial?['10','76']:['before','03','10','26','76','91'])
      picture(prefix+'-'+name,[1280,720])
    console.log(prefix,'·',last.damage.lastImpactMps.toFixed(3),'m/s',last.damage.detachedPanels,last.damage.detachedWheels)
  }
  for(const lang of ['ts','rust']){
    const prefix=lang+'-'+id
    const {car,first,stopped,reset,errors}=read(prefix+'.json')
    assert.equal(car,id)
    assert.deepEqual(errors,[])
    for(const value of [first,stopped])inspect(value,spec,false)
    assert(stopped.rpm===0 && Math.abs(stopped.speed)<2)
    restored(reset)
    assert(reset.speed>2&&reset.contacts===4)
    for(const name of ['hit','smoke','reset'])picture(prefix+'-'+name,[1152,720])
    delta.push(first.damage.lastImpactMps)
  }
  assert(Math.max(...delta)-Math.min(...delta)<.25,id+' · Metal/WebGPU · '+delta)
}
fingerprint()
