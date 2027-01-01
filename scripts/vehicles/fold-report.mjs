// R13 · record only reviewed measurements and game captures. No project,
// shell output, window titles, application paths or browser profile.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {compare} from './playground-web.mjs'

const root=fileURLToPath(new URL('../../output/impact/folds/',import.meta.url))
const args=process.argv.slice(2),check=args.length===1 && args[0]==='--check'
assert(check || args.length===5,'fold-report.mjs --check | METAL COST TS_WEB RUST_WEB TEMPLATES')
const [metal,cost,ts,rust,templates]=args
const files=new Map()
function load(dir,name,key=name){
  const bytes=readFileSync(join(check?root:dir,check?key:name))
  files.set(key,bytes)
  if(key.endsWith('.png')){
    assert.equal(bytes.toString('hex',0,8),'89504e470d0a1a0a')
    assert(bytes.readUInt32BE(16)>=1100 && bytes.readUInt32BE(20)>=700 && bytes.length>50000)
    return bytes
  }
  return JSON.parse(bytes,(_,v)=>{
    if(typeof v==='string')assert(!/[\\/:]/.test(v),'Unexpected path in '+key)
    return v
  })
}
const cars=load(metal,'records.json','metal.json')
assert.deepEqual(cars.map(c=>c.name),['multi','vela-multi','kora-multi'])
for(const {name,hz,hits,amount,marks,frameAndCount:events} of cars){
  assert.equal(hz,15)
  assert.equal(amount,0)
  assert.equal(hits,0)
  assert.equal(marks.length,8)
  assert.deepEqual(events.map(e=>e[1]),[1,2,3,4,5,6,7,8])
  assert(events.every(([n],i)=>n>0 && n<=57 && (!i||n>events[i-1][0])))
  for(const sign of [-1,1]){
    const side=marks.filter(m=>m.zone===(sign===1?'Right':'Left'))
    assert.equal(side.length,4)
    for(const lane of [-1.68,-.56,.56,1.68]){
      assert(side.some(m=>m.severity>.15 && m.severity<=1 && m.length===0 &&
        m.point[0]*sign>0 && Math.abs(m.point[2]-lane)<.2))
    }
  }
  for(const side of ['left','right'])load(metal,name+'-'+side+'.png')
}
for(const tag of ['before','live','reset','panel-tr','panel-en'])load(metal,'multi-'+tag+'.png')
const metrics=load(cost,'cost.json')
assert.deepEqual(metrics.size,[1280,720])
assert.equal(metrics.draws,100)
assert.equal(metrics.warmup,16)
assert.deepEqual(metrics.samples.map(s=>s.marks),[0,8])
for(const s of metrics.samples){
  assert.deepEqual(s.camera,metrics.samples[0].camera)
  assert(s.totalMs>0 && s.msPerDraw===s.totalMs/metrics.draws)
}
function test(dir,lang){
  const ctl=load(dir,'control.json',lang+'-control.json')
  const hit=load(dir,'multi.json',lang+'-multi.json')
  assert.equal(ctl.station,'control')
  assert.equal(hit.station,'multi')
  compare(ctl,ctl)
  const {pulses}=compare(hit,ctl)
  assert.equal(pulses.length,8)
  load(dir,'multi-detail.png',lang+'-detail.png')
  load(dir,'multi-reset.png',lang+'-reset.png')
  return pulses
}
assert.deepEqual(test(ts,'ts'),test(rust,'rust'))
const runs=load(templates,'templates.json')
assert.equal(runs.length,17)
const labs=runs.filter(t=>t.template==='playground')
assert.deepEqual(labs.map(t=>t.language),['ts','rust'])
for(const project of labs){
  assert.equal(project.scenes.length,21)
  assert.equal(project.resources,100)
  for(const car of cars)assert(project.scenes.includes(car.name))
}
const probe=readFileSync(join(root,'metal-gpu.txt'))
assert.match(probe.toString(),/12\/12 folds and shadow positions, primer [1-9]\d*, exposed steel [1-9]\d*, last mark wear [1-9]\d*/)
files.set('metal-gpu.txt',probe)
const digest=[...files.keys()].sort().map(k=>createHash('sha256').update(files.get(k)).digest('hex')+'  '+k+'\n').join('')
if(check)assert.equal(readFileSync(join(root,'SHA256SUMS'),'utf8'),digest)
else{
  for(const [name,bytes] of files)writeFileSync(join(root,name),bytes)
  writeFileSync(join(root,'SHA256SUMS'),digest)
}
console.log('R13 · 3 × 8 Metal, TS + Rust WebGPU, 21 editable scenes')
