// R14/R15. Validate only the selected, reviewed captures. Keep local game trees,
// browser profiles, full logs and build paths out of the published evidence.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync} from 'node:fs'
import {json} from '../projects/project.mjs'
import {circuit} from './create.mjs'
import {track} from './regent.mjs'
import {impact} from './impact.mjs'
import {playground} from './playground.mjs'
import {compare,compareMechanics} from './playground-web.mjs'

const root=new URL('../../output/impact/systems/',import.meta.url)
const keys=new Map()
function load(name){
  const bytes=readFileSync(new URL(name,root))
  keys.set(name,createHash('sha256').update(bytes).digest('hex'))
  if(name.endsWith('.png')){
    assert.equal(bytes.toString('hex',0,8),'89504e470d0a1a0a')
    assert(bytes.readUInt32BE(16)>=1100 && bytes.readUInt32BE(20)>=700 && bytes.length>50000)
    return
  }
  const text=bytes.toString()
  assert(!/\/Users\/|\/private\/|file:\/\/|localhost|127\.0\.0\.1/i.test(text))
  return name.endsWith('.json')?JSON.parse(text):text
}

const exportsFor=main=>({main,impact:impact(main)})
const hashes=load('scenes.json')
for(const [name,docs] of Object.entries({circuit:exportsFor(circuit()),regent:exportsFor(track()),playground:playground()})){
  assert.deepEqual(Object.keys(docs).sort(),Object.keys(hashes[name]).sort())
  for(const [id,doc] of Object.entries(docs)){
    assert.equal(createHash('sha256').update(json(doc)).digest('hex'),hashes[name][id],name+' '+id)
  }
}

const bodies=load('body.json'),systems=load('metal.json'),wear=load('wear.json')
assert.equal(systems.length,6)
assert.equal(wear.length,15)
assert.equal(bodies.length,3)
for(const prefix of ['','vela-','kora-']){
  const body=bodies.find(b=>b.name===prefix+'multi')
  assert.equal(body.hits,0)
  assert.equal(body.marks.length,8)
  assert.deepEqual(body.frameAndCount.map(pair=>pair[1]),[1,2,3,4,5,6,7,8])
  for(const zone of ['Left','Right'])assert.equal(body.marks.filter(m=>m.zone===zone).length,4)
  for(const [station,zone] of Object.entries({left:'Left',right:'Right',side:'Left',roof:'Top',glass:'Top'})){
    const {marks}=wear.find(row=>row.name===prefix+station)
    assert(marks.length>0 && marks.every(m=>m.zone===zone))
  }
  const rows=systems.filter(r=>r.scene===prefix+'mechanics')
  assert.deepEqual(rows.map(r=>r.idle),[false,true])
  assert.equal(rows[0].initialDelta,rows[1].initialDelta)
  for(const {hz,idle,initialDelta,warning,stopped,trace,reset} of rows){
    assert.equal(hz,15)
    assert(initialDelta>8 && initialDelta<12)
    assert(trace.every(t=>t.hits===1 && t.power>=0 && t.power<=1))
    const end=trace.at(-1)
    if(idle){
      assert.equal(warning,null)
      assert.equal(stopped,null)
      assert(end.tick>=15*hz && !end.disabled && end.temperature<108)
    }else{
      assert(warning>0 && stopped>warning && end.disabled)
      assert.equal(end.tick,stopped)
      assert.equal(end.rpm,0)
      assert.equal(end.power,0)
    }
    assert.equal(reset.hits,0)
    assert(!reset.disabled && !reset.smoking && !reset.exploded)
    const {temperatureC,power,...parts}=reset.systems
    assert.equal(temperatureC,88)
    assert.equal(power,1)
    assert(Object.values(parts).flat().every(x=>x===0))
  }
  load(prefix+'multi-left.png')
}
for(const image of ['multi-right','mechanics-hot','mechanics-idle','kora-mechanics-stop'])load(image+'.png')
const template=load('templates.json')
assert.equal(template.length,17)
const web=[],native=[]
for(const lang of ['ts','rust']){
  const {scenes}=template.find(t=>t.template==='playground' && t.language===lang)
  assert.equal(new Set(scenes).size,24)
  for(const row of systems)assert(scenes.includes(row.scene))
  const idle=load(lang+'-idle.json'),hot=load(lang+'-mechanics.json')
  const control=load(lang+'-control.json'),multi=load(lang+'-multi.json')
  const runs=load(lang+'-native.json')
  native.push(runs)
  assert.deepEqual(runs.map(r=>r.idle),[true,false])
  for(const run of runs){
    const {trace}=run.idle?idle:hot
    assert.equal(run.hz,trace.hz)
    assert.equal(run.hit,trace.hitTick)
    assert.equal(run.warning,trace.warningTick)
    assert.equal(run.stop,trace.stopTick)
    assert(Math.abs(run.peak-trace.peakTemperatureC)<.001)
    assert.deepEqual(run.samples.map(s=>s.tick),[30,130,280,460,475])
    assert.deepEqual(run.samples[0].damage,run.samples.at(-1).damage)
    assert.equal(run.samples[3].damage.disabled,!run.idle)
  }
  assert.deepEqual(runs[0].samples[1],runs[1].samples[1])
  compareMechanics(idle)
  compare(control)
  web.push({heat:compareMechanics(hot,idle),impacts:compare(multi,control)})
  load(lang+'-mechanics-warm.png')
  load(lang+'-multi-detail.png')
}
assert.deepEqual(web[0],web[1])
assert.deepEqual(native[0],native[1])

const {rounds}=load('timings.json')
assert.equal(rounds.length,4)
const timings={}
for(const version of ['baseline','latest']){
  const series=[[],[]]
  for(const round of rounds){
    const {draws,warmup,size,scene,samples}=round[version]
    assert.deepEqual({draws,warmup,size,scene},{draws:100,warmup:16,size:[1280,720],scene:'multi'})
    assert.deepEqual(samples.map(s=>s.marks),[0,8])
    for(const [i,s] of samples.entries()){
      assert.deepEqual(s.camera,rounds[0].baseline.samples[0].camera)
      assert(s.shiftMm<1 && s.turnDeg<.01 && s.msPerDraw>0)
      assert(Math.abs(s.totalMs/draws-s.msPerDraw)<1e-6)
      series[i].push(s.msPerDraw)
    }
  }
  timings[version]=series.map(xs=>{
    const [,a,b]=xs.sort((x,y)=>x-y)
    return (a+b)/2
  })
}
const batches=load('cpu.json')
assert.equal(batches.length,48)
for(const station of ['mechanics','multi']){
  const medians=[]
  for(const active of [false,true]){
    const selected=batches.filter(b=>b.station===station && b.active===active)
    assert.deepEqual(selected.map(b=>b.round),Array.from({length:12},(_,i)=>i+1))
    const rates=selected.map(({count,sumNs,p95Ns,maxNs})=>{
      assert(count===460 && maxNs>=p95Ns && p95Ns>0 && sumNs>=maxNs)
      return sumNs/count/1000
    }).sort((a,b)=>a-b)
    medians.push((rates[5]+rates[6])/2)
  }
  console.log('CPU · µs per four steps · off/on',station,medians)
}
const probe=load('probe.txt')
assert.match(probe,/12\/12 folds and shadow positions/)
assert.match(probe,/R14 pole\/wall depth/)
assert.match(probe,/R15 service brakes/)
const sums=[...keys.keys()].sort().map(name=>keys.get(name)+'  '+name+'\n').join('')
const file=new URL('SHA256SUMS',root)
if(process.argv[2]==='--reviewed')writeFileSync(file,sums)
else assert.equal(readFileSync(file,'utf8'),sums)
console.log('R14/R15 · Metal × 3, WebGPU TS/Rust',web[0].heat,timings)
