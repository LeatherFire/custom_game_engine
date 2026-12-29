// Compare two CAMetalLayer pool sizes on the same Metal probe. Do not
// record application identifiers, paths, input events or project data.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {gzipSync,gunzipSync} from 'node:zlib'
import {summarize} from './editor-live.mjs'

const order=['regent3a','regent2a','circuit2a','circuit3a','regent2b','regent3b','circuit3b','circuit2b']
const load=file=>JSON.parse(readFileSync(file))
const idle=run=>run.startsWith('circuit')
const count=run=>Number(run.at(-2))

export function comparePools(bytes){
  const runs=JSON.parse(gunzipSync(bytes))
  assert.deepEqual(Object.keys(runs),order)
  return order.map(run=>{
    const {drawables,viewport,frames}=runs[run]
    assert.equal(count(run),drawables)
    assert.deepEqual(viewport,[0,156,1920,972])
    // One timestamp per present, six components truncated to whole µs.
    // A truncated sample or missing stretch must not pass by looking long.
    let prev=0
    for(const f of frames){
      const dt=f.time-prev
      const diff=dt-f.us.reduce((sum,n)=>sum+n,0)
      assert(dt>0 && f.us.length===6 && diff>=0 && diff<=6,run+' · gap in trace')
      prev=f.time
    }
    const {rows}=summarize(frames.map(f=>({...f,viewport})),idle(run))
    for(const row of rows){
      assert.equal(row.outOfFocus,0)
      assert.equal(row.display.shown+row.display.duplicates+row.display.zero+row.display.missing,row.frames)
      assert(row.display.shown>0)
    }
    // Stop on elapsed wall time. The first acquired frame can be slower
    // than 750 ms. Check all 47 s including startup, then report steady seconds.
    if(idle(run)){
      assert(frames.every(f=>f.phase==='edit') && frames.at(-1).age>=47e6)
    }else assert(rows[3].peakMps>4 && rows[5].peakMps<1)
    return {run,drawables,rows:rows.map(({phase,frames,seconds,display})=>({phase,frames,seconds,...display}))}
  })
}

// Run once in each order on each project. A different scene can have a
// different GPU cost. No averages across projects, phases or dead time.
if(import.meta.main){
  const [regent,circuit,target]=process.argv.slice(2)
  const collect=regent==='--collect'
  const out=collect?circuit:target
  assert(out,'drawables.mjs REGENT CIRCUIT NEW_OUTPUT | --collect RECORDED_OUTPUT')
  if(!collect)mkdirSync(out)
  const runs={}
  for(const run of order){
    const dir=join(out,run)
    if(!collect)execFileSync(process.execPath,['scripts/vehicles/editor-live.mjs',idle(run)?circuit:regent,dir,
      '--binary','.tools/h01/luma-drive','--drawables',String(count(run)),...idle(run)?['--idle','47']:[]],
      {stdio:'inherit'})
    const {profile,viewport,drawables,rows}=load(join(dir,'result.json'))
    assert.equal(profile,false)
    const source=load(join(dir,'trace/frames.json'))
    assert.deepEqual(summarize(source,idle(run)).rows,rows)
    const frames=source.map(({age,focus,phase,speed,time,us,presentedUs})=>
      ({age,focus,phase,speed,time,us,presentedUs}))
    runs[run]={drawables,viewport,frames}
  }
  const bytes=gzipSync(JSON.stringify(runs),{level:9})
  const results=comparePools(bytes)
  console.table(results.flatMap(({run,rows})=>rows.map(row=>({run,...row}))))
  writeFileSync(join(out,'drawables.gz'),bytes,{flag:'wx'})
}
