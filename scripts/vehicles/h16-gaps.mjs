// Match each long interval to the *displayed* frame that ended it. A stall
// in a later drawable acquisition is often a consequence of the same gap.
// Don't misattribute that later wait to the already submitted image.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {gunzipSync} from 'node:zlib'
import {measure} from './h16.mjs'

export function gaps(frames){
  const rows=[]
  let last=0
  for(const f of frames){
    if(!(f.presentedUs>0) || f.presentedUs===last)continue
    const gapUs=f.presentedUs-last
    assert(gapUs>0)
    if(last && gapUs>Math.ceil(1e6/30)){
      const gpuEnd=f.gpuEndUs
      const gpuToDisplayUs=gpuEnd==null?null:f.presentedUs-gpuEnd
      const afterGpuUs=gpuEnd==null?null:Math.max(0,Math.min(gapUs,gpuToDisplayUs))
      rows.push({ageUs:f.age,gapUs,acquireUs:f.surfaceUs,
        gpuSpanUs:gpuEnd==null?null:gpuEnd-f.gpuStartUs,gpuToDisplayUs,afterGpuUs})
    }
    last=f.presentedUs
  }
  return rows
}
if(import.meta.main){
  const [mode,dir]=process.argv.slice(2)
  assert(dir && ['--save','--check'].includes(mode))
  const times=[1000,0,1000,34334,84334,184334]
  const test=times.map((presentedUs,i)=>({presentedUs,gpuEndUs:i===4?32000:null,gpuStartUs:1000}))
  assert.deepEqual(gaps(test).map(r=>[r.gapUs,r.afterGpuUs]),[[50000,50000],[100000,null]])
  const all=JSON.parse(gunzipSync(readFileSync(join(dir,'h16.gz'))))
  const result={}
  for(const [run,trial] of Object.entries(all)){
    const {display}=measure(trial)
    result[run]=gaps(trial.frames)
    assert.equal(result[run].length,display.over33ms)
  }
  const file=join(dir,'gaps.json')
  if(mode==='--check')assert.deepEqual(JSON.parse(readFileSync(file)),result)
  else writeFileSync(file,JSON.stringify(result,null,2)+'\n',{flag:'wx'})
  console.log('H16 ·',Object.values(result).flat().length,'long display intervals')
}
