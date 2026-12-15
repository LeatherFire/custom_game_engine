// H06/H07 · Keep live presentation stats separate from deterministic GPU-waiting
// captures. The archived measurements also work offline and on other devices.
import assert from 'node:assert/strict'
import { readFileSync,writeFileSync,mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { gzipSync,gunzipSync } from 'node:zlib'
import { readWindow, phases, phase } from './window.mjs'
import { numbers, pacing } from './stats.mjs'

const args = process.argv.slice(2)
const gi = args.at(-1)==='--gi'
if (gi) args.pop()
const [dir,out=gi?'output/gi-cache':'output/reflections'] = args
assert(dir && args.length<=2 && !out.startsWith('--'),'node scripts/live/reflections.mjs DIR|--check [OUTPUT] [--gi]')
const check = dir==='--check'
const archive = join(out,'records.json.gz')
const raw = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {}
const rows = {}
const round = value => typeof value==='number' ? +value.toFixed(5) : value
function read(file) {
  if (!check) raw[file] = readFileSync(join(dir,file),'utf8')
  return raw[file]
}
function emit(file,text) {
  const path = join(out,file)
  if (check) assert.equal(readFileSync(path,'utf8')===text,true,'Outdated: '+path)
  else writeFileSync(path,text)
}
function add(file,data) {
  const header = Object.keys(data).join('\t')
  const table = rows[file] ??= [header]
  assert.equal(table[0],header)
  table.push(Object.values(data).map(round).join('\t'))
}

let version
const hashes = {}, times = []
const platforms = []
for (const [prefix,name] of [['metal','Metal'],['web','WebGPU']]) {
  const pairs = []
  for (const n of [1,2,3]) {
    const run = prefix+'-'+n
    const pair = {}
    for (const [key,variant] of [['before','base'],['after','new']]) {
      const files = ['run.json','host.tsv','rss.tsv']
      if (prefix==='web') files.push('trace.json')
      const data = Object.fromEntries(files.map(f=>[f,read(join('series',variant,run,f))]))
      const {meta,trace,points,memory} = readWindow(run,data)
      assert.equal(meta.localReflections,true)
      assert.equal(meta.frames,undefined)
      if (trace) {
        version ??= trace.version
        assert.equal(version,trace.version)
      }
      hashes[variant] ??= meta.hashes
      assert.deepEqual(hashes[variant],meta.hashes)
      times.push({run,variant,start:Date.parse(meta.started),end:Date.parse(meta.finished)})
      const perf = pacing(points)
      const rssMiB = Math.max(...memory.map(r=>r.sum_KiB))/1024
      add('timings',{run,variant,...perf,rssMiB})
      for (const p of phases) {
        const group = points.filter(([end])=>phase(end)===p)
        add('phases',{run,variant,phase:p.key,...pacing(group)})
      }
      pair[key] = perf
    }
    pairs.push(pair)
  }
  platforms.push({name,pairs})
}
times.sort((a,b)=>a.start-b.start)
for (const [i,t] of times.entries()) {
  assert(t.start<t.end && (!i || times[i-1].end<t.start),'Overlapping runs')
  if (i%2===1) assert.equal(t.run,times[i-1].run)
}
for (const [key,hash] of Object.entries(hashes.base)) {
  if (key==='luma.js') continue // bindings can remain identical
  if (key==='luma-live'||key==='luma_bg.wasm') assert.notEqual(hashes.new[key],hash)
  else assert.equal(hashes.new[key],hash,key)
}

// Only H06 has a separate per-face replay. The masks can overlap.
const routes = []
const replays = gi ? [] : [['walk','Yürüyüş',547],['orbit','Kamera turu',265]]
for (const [key,name,count] of replays) {
  const data = numbers(read(join('new',key,'reflections.tsv')))
  assert.equal(data.length,count)
  for (const [index,row] of data.entries()) {
    assert.equal(row.frame,index)
    assert.equal(row.relit,63)
    assert.equal(row.requested,1)
    assert.equal(row.drawn,row.cold|row.moved|row.posed|row.prior|row.changed|row.fallback)
    assert(row.submitted<=row.clipped && row.clipped<=row.input)
    if (!row.drawn) assert.equal(row.submitted,0)
  }
  const sum = fn=>data.reduce((n,r)=>n+fn(r),0)
  for (const [axis,face] of ['+X','-X','+Y','-Y','+Z','-Z'].entries()) {
    const bits = k=>sum(r=>(r[k]>>axis)&1)
    const counts = Object.fromEntries(['relit','drawn','cold','moved','posed','prior','changed','fallback'].map(k=>[k,bits(k)]))
    add('faces',{route:key,face,...counts,reused:count-counts.drawn})
  }
  add('geometry',{route:key,frames:count,allReused:sum(r=>Number(!r.drawn)),
    input:sum(r=>r.input),clipped:sum(r=>r.clipped),submitted:sum(r=>r.submitted)})
  routes.push({name,frames:data.map(({drawn,posed,prior,moved,cold})=>({drawn,posed,prior,moved,cold}))})
}
if (!check) {
  mkdirSync(out,{recursive:true})
  writeFileSync(archive,gzipSync(JSON.stringify(raw),{level:9}))
}
for (const [label,table] of Object.entries(rows)) emit(label+'.tsv',table.join('\n')+'\n')
if (!gi) emit('data.js','globalThis.reflectionData='+JSON.stringify({platforms,routes,still:284},(_,v)=>round(v))+'\n')
const summary = gi ? 'H07 · 12 canlı tur' : 'H06 · 12 canlı tur, 812 sabit adım'
console.log(summary+' · '+(check?'arşivle eşleşiyor':'rapor yazıldı'))
