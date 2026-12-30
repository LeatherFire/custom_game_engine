// R09. Offline evidence is independent of the original R08 gallery.
import assert from 'node:assert/strict'
import {evidence} from '../scenes/report.mjs'
import {compare} from './dent-times.mjs'
import {movie} from './impact-film.mjs'

const dir='output/impact/dents'
const {read,picture,fingerprint}=evidence(dir)
const metal=[1280,720],web=[1152,720]
function crash(d,heavy){
  assert.equal(d.hits,1)
  assert.equal(d.zone,'front')
  assert.equal(d.exploded,heavy)
  assert.equal(d.disabled,heavy)
  assert(heavy ? d.amount===1 : d.amount>=.4 && d.amount<.78)
  assert(d.smoking && d.point.every(Number.isFinite))
  assert(d.detachedPanels.some(id=>['hood','bonnet'].includes(id)))
  assert.equal(d.detachedWheels.length+d.detachedPanels.length,heavy?4:1)
}
function restored(t){
  assert(t.rpm>0 && t.speed>1)
  assert(!t.damage.smoking && !t.damage.disabled && !t.damage.exploded)
  assert.equal(t.damage.hits,0)
  assert.equal(t.damage.amount,0)
  assert(!t.damage.detachedPanels.length && !t.damage.detachedWheels.length)
}
const records=read('runs.json')
for(const id of ['regent','coupe','kora']){
  const {editor,light,heavy,ts,rust,heights}=records[id]
  for(const [key,steps] of [['light',light],['heavy',heavy]]){
    const h=heights[key]
    assert(h.length===83 && h.every(Number.isFinite))
    assert.equal(h[1],steps[0].pos[1])
    assert.equal(h[77],steps[1].pos[1])
    // A deeply embedded cover previously wedged beneath the vehicle,
    // raising its chassis by 40 cm on this flat, head-on run.
    assert(Math.max(...h)-h[0]<.1, id+' '+key+' lifted by a detached part')
  }
  assert.deepEqual(editor.map(e=>e.stage),['hit','disabled','reset'])
  const impulses=[]
  for(const [timeline,hard] of [[editor,true],[light,false],[heavy,true]]){
    const [first,stopped,reset]=timeline
    crash(first.damage,hard)
    crash(stopped.damage,hard)
    assert.equal(stopped.rpm===0,hard)
    if(hard)impulses.push(first.damage.lastImpactMps)
    restored(reset)
  }
  for(const [lang,run] of [['ts',ts],['rust',rust]]){
    assert.equal(run.car,id)
    assert.deepEqual(run.errors,[])
    crash(run.first.damage,true)
    crash(run.stopped.damage,true)
    assert.equal(run.stopped.rpm,0)
    assert(run.stopped.position[1]-run.first.position[1]<.1)
    assert(Math.abs(run.stopped.speed)<2)
    restored(run.reset)
    assert.equal(run.reset.contacts,4)
    impulses.push(run.first.damage.lastImpactMps)
    picture(lang+'-'+id,web)
  }
  assert(Math.max(...impulses)-Math.min(...impulses)<.25)
  picture(id+'-panel',metal)
  picture(id+'-front',metal)
}
for(const angle of ['front','panel']){
  assert.notEqual(picture('original-'+angle,metal),picture('regent-'+angle,metal))
}
if(process.argv.includes('--video')){
  for(const [name,steps] of [['regent',records.regent.heavy],['regent-partial',records.regent.light]]){
    movie(dir+'/'+name+'.mp4',name,steps[2].frame+1-10,steps[0].frame-10)
  }
}
const series=read('times.json')
assert(series.pairs.length===6)
const pairs=series.pairs.map(([a,b])=>compare([
  {trace:series.before,samples:a},{trace:series.after,samples:b}
]))
for(const phase of ['drive','debris']){
  for(const p of pairs){
    const shot=p[phase]
    assert(Math.max(shot.maxSampledEyeShiftM,shot.maxSampledTargetShiftM,shot.maxSampledFovShiftDeg)<1e-5)
  }
  const mean=key=>pairs.reduce((s,p)=>s+p[phase][key],0)/pairs.length
  const median=key=>{
    const values=series.pairs.flatMap(p=>p[key].filter(s=>s.phase===phase).map(s=>s.msPerFrame)).sort((a,b)=>a-b)
    const mid=values.length/2
    return (values[mid-1]+values[mid])/2
  }
  const a=mean('oldMs'),b=mean('newMs')
  console.log('R09',phase,a.toFixed(3),'→',b.toFixed(3),'ms',((b/a-1)*100).toFixed(2)+'%',
    'batch median',median(0).toFixed(3),'→',median(1).toFixed(3),'ms')
}
fingerprint()
