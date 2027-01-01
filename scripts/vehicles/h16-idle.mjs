// Compare the same fixed, uninterrupted minute of forced redraws. No
// stitching, fallback to submitted frames or polling of other applications.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {gzipSync,gunzipSync} from 'node:zlib'
import {join} from 'node:path'
import {displayTiming} from './editor-live.mjs'
const [dir,a,b]=process.argv.slice(2)
assert(dir && (a&&b || !a&&!b),'h16-idle.mjs EVIDENCE [BEFORE AFTER]')
const path=join(dir,'idle.gz'),report=join(dir,'idle.json')
const from=folder=>{
  const frames=JSON.parse(readFileSync(join(folder,'trace/frames.json')))
  const {drawables,viewport,profile}=JSON.parse(readFileSync(join(folder,'result.json')))
  assert.equal(drawables,3)
  assert.equal(profile,false)
  assert(frames.at(-1).age>=105e6 && frames.every(f=>f.phase==='edit'))
  const minute=frames.filter(f=>f.age>=1e6 && f.age<61e6)
  return {viewport,drawables,fullDurationUs:frames.at(-1).age,
    lostAfterWarmup:frames.filter(f=>f.age>1e6 && !f.focus).length,
    frames:minute.map(({age,time,presentedUs,focus})=>({age,time,presentedUs,focus}))}
}
const data=a?[from(a),from(b)]:JSON.parse(gunzipSync(readFileSync(path)))
assert.equal(data.length,2)
assert.deepEqual(data[0].viewport,data[1].viewport)
const result=data.map(({frames, ...condition})=>{
  const start=frames[0].age, last=frames.at(-1).age
  assert(start>=1e6 && start<1.05e6 && last>=60.95e6 && last<61e6)
  assert(frames.every((r,i)=>r.focus && (!i || r.age>frames[i-1].age)))
  const display=displayTiming(frames)
  assert(display.shown>100 && !display.missing && !display.zero)
  return {...condition,start,last,display}
})
if(a){
  writeFileSync(path,gzipSync(JSON.stringify(data)),{flag:'wx'})
  writeFileSync(report,JSON.stringify(result,null,2)+'\n',{flag:'wx'})
}else assert.deepEqual(result,JSON.parse(readFileSync(report)))
console.log('H16 · 1–61 s',result.map(r=>r.display.fps))
