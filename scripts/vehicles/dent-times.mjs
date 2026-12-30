// Compare two impact_check --bench recordings on the same Mac. Input and
// camera up to impact must match. After impact the chassis may be displaced
// by the debris itself, so report how far the mounted camera moved too.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'

export function compare(runs,partial=false){
  const [before,after]=runs.map(({trace,samples})=>{
    const hit=trace.findIndex(f=>f.damage.hits>0)
    assert(hit>111 && samples.length===16)
    const damage=trace[hit].damage
    assert.equal(damage.exploded,!partial)
    if(partial)assert(!damage.disabled && damage.detachedWheels.length===0 && damage.detachedPanels.length===1)
    assert.equal(trace.at(-1).damage.hits,0)
    for(const [i,s] of samples.entries()){
      assert.equal(s.phase,i<8?'drive':'debris')
      assert.equal(s.end,(i<8?47:hit)+8*(i%8+1))
      assert(Number.isFinite(s.msPerFrame) && s.msPerFrame>0)
      for(const v of [s.eye,s.target])assert(v.length===3 && v.every(Number.isFinite))
    }
    return {approach:trace.slice(0,hit),hit,samples}
  })
  assert.equal(before.hit,after.hit)
  assert.deepEqual(before.approach,after.approach)
  const mean=a=>a.reduce((x,y)=>x+y,0)/a.length
  const distance=(a,b)=>Math.hypot(...a.map((v,i)=>v-b[i]))
  const output={impactFrame:before.hit,framesPerPhase:64,framesPerBatch:8}
  for(const phase of ['drive','debris']){
    const [a,b]=[before,after].map(run=>run.samples.filter(s=>s.phase===phase))
    const maxDifference=key=>Math.max(...a.map((s,i)=>distance(s[key],b[i][key])))
    const eye=maxDifference('eye'), target=maxDifference('target')
    const fov=Math.max(...a.map((s,i)=>Math.abs(s.fov-b[i].fov)))
    if(phase==='drive')assert(eye<1e-5 && target<1e-5 && fov<1e-5)
    const [oldMs,newMs]=[a,b].map(rows=>mean(rows.map(s=>s.msPerFrame)))
    output[phase]={oldMs,newMs,changePercent:(newMs/oldMs-1)*100,
      maxSampledEyeShiftM:eye,maxSampledTargetShiftM:target,maxSampledFovShiftDeg:fov}
  }
  return output
}

if(import.meta.main){
  const partial=process.argv[2]==='--wheel'
  const dirs=process.argv.slice(partial?3:2)
  assert.equal(dirs.length,2,'node scripts/vehicles/dent-times.mjs [--wheel] BEFORE AFTER')
  const results=compare(dirs.map(dir=>{
    const load=file=>JSON.parse(readFileSync(join(dir,file+'.json'),'utf8'))
    return {trace:load('trace'),samples:load('timings')}
  }),partial)
  console.log(JSON.stringify(results,null,2))
}
