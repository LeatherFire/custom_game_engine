// H09 · Keep the per-frame evidence separate from the paired unprofiled trials.
// The same reader verifies the offline archive without a GPU or browser.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {gunzipSync,gzipSync} from 'node:zlib'
import {gpuFrames,numbers,pacing,stats} from './stats.mjs'
import {active,readWindow,phase,phases} from './window.mjs'
import {metalGaps,probeEvents} from './probe-events.mjs'

const [dir,out='output/regions'] = process.argv.slice(2)
assert(dir,'node scripts/live/regions.mjs DIR|--check [OUTPUT]')
const check = dir==='--check'
const archive = join(out,'records.json.gz')
const raw = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {}
if (!check) mkdirSync(out,{recursive:true})
function read(file) {
  if (!check) raw[file]=readFileSync(join(dir,file),'utf8')
  return raw[file]
}
function emit(name,data) {
  const file=join(out,name)
  if (check) assert(readFileSync(file,'utf8')===data,'Güncel olmayan kayıt · '+name)
  else writeFileSync(file,data)
}
const tables = new Map()
const fmt = n=>typeof n==='number'? +n.toFixed(5):n??'NA'
function add(file,row) {
  const header=Object.keys(row).join('\t')
  if (!tables.has(file)) tables.set(file,[header])
  assert.equal(tables.get(file)[0],header)
  tables.get(file).push(Object.values(row).map(fmt).join('\t'))
}
// Paired, rotated offscreen experiment, kept out of all live pacing tables.
const isolate = read('isolate.tsv').trim().split('\n')
assert.equal(isolate.length,72)
const steps = new Map()
for (const line of isolate) {
  const [run,frame,mode,ms,fixed,live]=line.split('\t')
  assert([0,1,2].includes(+run) && +frame>=9 && +frame<=78 && +frame%3===0)
  assert.equal(mode,['reuse','full','record'][(+frame/3 + +run)%3])
  assert(Number.isFinite(+ms) && +ms>0 && +fixed>0 && +live>0)
  if (!steps.has(+frame)) steps.set(+frame,{frame:+frame,fixed:+fixed,live:+live})
  const step=steps.get(+frame)
  assert(step.fixed===+fixed && step.live===+live && !Object.hasOwn(step,mode))
  step[mode]=+ms
}
assert.equal(steps.size,24)
for (const {frame,fixed,live,reuse,full,record} of steps.values()) {
  add('isolate',{frame,fixed,live,reuse,full,record,draw_ms:full-reuse,write_ms:record-full,total_ms:record-reuse})
}
const duration=phases.at(-1).end
const timeline=[], times=[], hashes=new Map()
const measured = ['base','new']
let chrome
function trial(platform,variant,run) {
  const name=platform+'-'+run, web=platform==='web', gpu=run==='gpu'
  const path=measured.includes(variant)?'series/'+variant:variant
  const files=['run.json','host.tsv','probes.tsv','rss.tsv']
  if (web) files.push('trace.json')
  if (gpu) files.push('gpu.txt')
  const data=Object.fromEntries(files.map(f=>[f,read(path+'/'+name+'/'+f)]))
  const {host,meta,points,trace,origin} = readWindow(name,data)
  assert(meta.localReflections && (meta.frames!==undefined)===gpu)
  if (web) {
    chrome??=trace.version
    assert.equal(chrome,trace.version)
    if (gpu) {
      // These marks validate the frame trace only. No display ID is inferred.
      assert.equal(trace.links.marks.length,host.length)
      for (const [i,mark] of trace.links.marks.entries()) {
        assert.equal(mark.host,i)
        assert(Math.abs(mark.us/1000-(host[i].start-origin))<5)
      }
    }
  }
  if (!hashes.has(variant)) hashes.set(variant,meta.hashes)
  assert.deepEqual(hashes.get(variant),meta.hashes)
  times.push({name,variant,gpu,start:Date.parse(meta.started),end:Date.parse(meta.finished)})
  const rows=probeEvents(numbers(data['probes.tsv']))
  assert.equal(rows.length,host.length)
  // Track each generation separately. A second crossing can supersede
  // a pending list before the CPU sees a receipt, even on a successful run.
  for (const r of rows.filter(r=>r.record && active(host[r.id]))) {
    const end=rows.findIndex(q=>q.id>r.id && q.changed)
    const group=rows.slice(r.id,end===-1?undefined:end).filter(q=>active(host[q.id]))
    const first=group.find(q=>q.first), ack=group.find(q=>q.ack)
    const result=first?'used':group.some(q=>q.status===3)?'rejected':
      end!==-1 && active(host[end])?'superseded':'window-end'
    add('transitions',{platform,variant,run,serial:r.serial,record:r.id,center:+!!r.center,
      ack:ack?.id,first:first?.id,delay_frames:first?first.id-r.id:null,
      waiting:group.filter(q=>q.mode==='waiting').length,result,samples:first?.samples})
  }
  const profile = new Map((gpu?gpuFrames(data['gpu.txt'],host):[]).map(r=>[r.id,r]))
  const gaps=web?new Map():metalGaps(host,origin,duration)
  if (!web) assert.equal(gaps.size,points.length)
  const frames=[]
  for (const r of rows) {
    const h=host[r.id]
    if (!active(h)) continue
    const g=profile.get(r.id)
    const gap=gaps.get(r.id)??null
    const t=h.route, center=Number(r.center!==0)
    const key={platform,variant,run,id:r.id,t,phase:phase(t).key,mode:r.mode}
    const frame={...key,ack:r.ack,center,gap}
    frames.push(frame)
    if (r.record || r.first || r.ack || r.grid || r.mode==='rejected' || gap>30) {
      const recorded=r.recordId===undefined?null:host[r.recordId]
      add('events',{...key,serial:r.serial,record_id:r.recordId,status:r.status,ack:r.ack,
        first:r.first,center,faces:r.faces,samples:r.samples,
        frames_since_record:recorded?r.id-recorded.id:null,
        submit_delta_ms:recorded?h.submitted-recorded.submitted:null,
        render_cpu_ms:h.rendered-h.scripted,metal_gap_ms:gap})
    }
    if (gpu) {
      // An absent capture is not a zero-duration capture.
      const ms=k=>g?.stages.get(k)?.window
      Object.assign(frame,{span:g?.span,capture:ms('GI yüzey kaydı'),rays:ms('GI ışınları'),
        relight:ms('GI yeniden aydınlatma'),faces:ms('Yansıma yüzeyleri')})
    }
  }
  assert(frames.some(r=>r.mode==='record') && frames.some(r=>r.mode==='first'))
  if (!gpu) {
    const matched=frames.filter(r=>r.gap!==null).length
    if (!web) {
      // A queued warm-up presentation may be in the global window.
      // Never assign its gap to the first gameplay submission.
      const warmup=host.filter(r=>r.route<0 && gaps.has(r.id)).length
      assert.equal(matched+warmup,points.length)
    }
    add('timings',{platform,variant,run,...pacing(points),matched})
    for (const [key,rows] of Map.groupBy(frames,r=>r.phase)) {
      const count = mode=>rows.filter(r=>r.mode===mode).length
      const gaps=rows.map(r=>r.gap).filter(Number.isFinite)
      add('phases',{platform,variant,run,phase:key,frames:rows.length,grid:count('grid'),record:count('record'),
        waiting:count('waiting'),first:count('first'),intervals:gaps.length,mean_ms:avg(rows,'gap'),
        over30:gaps.length?gaps.filter(n=>n>30).length:null})
    }
    timeline.push({platform,variant,run,frames:frames.map(({id,t,mode,ack,center,gap})=>({id,t,mode,ack,center,gap})),points})
  }
  return {points,frames}
}
function avg(rows,k) {
  const v=rows.map(r=>r[k]).filter(Number.isFinite)
  return v.length?stats(v).mean:null
}

for (const platform of ['metal','web']) {
  for (const variant of ['base','interleaved','blocks','new']) {
    const {frames}=trial(platform,variant,'gpu')
    for (const [mode,rows] of Map.groupBy(frames,r=>r.mode)) {
      add('gpu',{platform,variant,mode,frames:rows.length,profiled:rows.filter(r=>r.span!=null).length,
        span_ms:avg(rows,'span'),capture_ms:avg(rows,'capture'),rays_ms:avg(rows,'rays'),
        relight_ms:avg(rows,'relight'),reflection_write_ms:avg(rows,'faces')})
    }
    if (!measured.includes(variant)) continue
    const runs=[1,2,3].map(i=>trial(platform,variant,i))
    const live=runs.flatMap(r=>r.frames)
    const points=runs.flatMap(r=>r.points)
    add('summary',{platform,variant,...pacing(points)})
    for (const [mode,all] of Map.groupBy(live,r=>r.mode)) {
      for (const center of ['all',0,1]) {
        const group=center==='all'?all:all.filter(r=>r.center===center)
        if (!group.length) continue
        const gaps=group.map(r=>r.gap).filter(Number.isFinite)
        const m=gaps.length?stats(gaps):{}
        add('modes',{platform,variant,mode,center,frames:group.length,intervals:gaps.length,
          mean_ms:m.mean,p95_ms:m.p95,max_ms:m.max,over30:gaps.length?gaps.filter(n=>n>30).length:null})
      }
    }
  }
}
for (const [key,value] of Object.entries(hashes.get('base'))) {
  for (const [v,h] of hashes) {
    if (v==='base'||key==='luma.js') continue
    if (key==='luma-live'||key==='luma_bg.wasm') assert.notEqual(h[key],value)
    else assert.equal(h[key],value,key)
  }
}
times.sort((a,b)=>a.start-b.start)
for (let i=0;i<times.length;i++) assert(times[i].start<times[i].end && (!i||times[i-1].end<times[i].start))
const controls=times.filter(t=>!t.gpu)
for (let i=0;i<controls.length;i+=2) assert.equal(controls[i].name,controls[i+1].name)
for (const [name,table] of tables) emit(name+'.tsv',table.join('\n')+'\n')
emit('data.js','globalThis.regions='+JSON.stringify(timeline)+'\n')
if (!check) writeFileSync(archive,gzipSync(JSON.stringify(raw),{level:9}))
console.log('H09 ·',controls.length,'canlı tur ve',times.length-controls.length,'GPU profili ·',check?'arşivle eşleşiyor':'rapor yazıldı')
