// R10. Run --reviewed after inspecting the images. Optional --pixels RUN
// recomputes even the pre-impact comparisons from the original captures.
import assert from 'node:assert/strict'
import {join} from 'node:path'
import {evidence} from '../scenes/report.mjs'
import {movie} from './impact-film.mjs'
import {compare} from './dent-times.mjs'
import {cars,measure,rawPair,views} from './fracture-record.mjs'

const dir='output/impact/fracture'
const {read,picture,fingerprint}=evidence(dir)
const records=read('runs.json'),images=read('pixels.json')
const arg=process.argv.indexOf('--pixels')
const source=arg>=0?process.argv[arg+1]:undefined
const decode=arg>=0 || process.argv.includes('--reviewed')
const hash=/^[a-f0-9]{64}$/

function impact(t,heavy){
  const d=t.damage
  assert.equal(d.hits,1)
  assert.equal(d.zone,'front')
  assert(d.point.length===3 && d.point.every(Number.isFinite))
  assert(d.lastImpactMps>0 && d.smoking)
  assert.equal(d.exploded,heavy)
  assert.equal(d.disabled,heavy)
  assert.equal(t.rpm===0,heavy)
  assert(heavy ? d.amount===1 : d.amount>=.4 && d.amount<.78)
  assert(d.detachedPanels.some(id=>id==='hood'||id==='bonnet'))
  assert.equal(d.detachedPanels.length+d.detachedWheels.length,heavy?4:1)
}
function intact(t){
  const d=t.damage
  assert(t.rpm>0 && !d.smoking && !d.disabled && !d.exploded)
  assert.equal(d.hits,0)
  assert.equal(d.amount,0)
  assert(!d.detachedPanels.length && !d.detachedWheels.length)
}
function checkPixels(p){
  assert(hash.test(p.oldSha256) && hash.test(p.newSha256))
  assert(Number.isInteger(p.peak) && p.peak>=0 && p.peak<=255)
  assert(p.mae>=0 && p.mae<=p.peak)
  for(const n of [p.pixels,p.over10,p.centerOver10])assert(Number.isInteger(n))
  assert(0<=p.centerOver10 && p.centerOver10<=640*360 && p.centerOver10<=p.over10)
  assert(p.over10<=p.pixels && p.pixels<=1280*720)
}

for(const id of cars){
  const {editor,old,detail,ts,rust}=records[id]
  for(const {before,first,stopped,reset,heights} of [old,detail]){
    assert.equal(before.frame,35)
    assert.equal(stopped.frame-first.frame,76)
    assert.equal(reset.frame-first.frame,120)
    intact(before)
    impact(first,false)
    impact(stopped,false)
    intact(reset)
    assert(reset.speed>1)
    assert(heights.length===83 && heights.every(Number.isFinite))
    assert.equal(heights[1],first.pos[1])
    assert.equal(heights[77],stopped.pos[1])
    assert(Math.max(...heights)-heights[0]<.1,id+' lifted by debris')
  }
  assert.deepEqual(old,detail,id+' · driving trace changed')
  assert.deepEqual(editor.map(s=>s.stage),['hit','disabled','reset'])
  impact(editor[0],true)
  impact(editor[1],true)
  intact(editor[2])
  assert(editor[2].speed>1)
  const impulses=[editor[0].damage.lastImpactMps]
  for(const [lang,run] of [['ts',ts],['rust',rust]]){
    assert.equal(run.car,id)
    assert.deepEqual(run.errors,[])
    impact(run.first,true)
    impact(run.stopped,true)
    assert(Math.abs(run.stopped.speed)<2)
    assert(run.stopped.position[1]-run.first.position[1]<.1)
    intact(run.reset)
    assert(run.reset.speed>2 && run.reset.contacts===4)
    impulses.push(run.first.damage.lastImpactMps)
    assert.equal(picture(lang+'-'+id,[1152,720]),run.hitSha256)
    if(id==='regent'){
      for(const stage of ['broken','reset']){
        const name='cabin-'+stage
        assert.equal(picture(lang+'-'+name,[1152,720]),run[name])
      }
      assert.notEqual(run['cabin-broken'],run['cabin-reset'])
    }
    assert(hash.test(run.resetSha256) && run.hitSha256!==run.resetSha256)
  }
  assert(Math.max(...impulses)-Math.min(...impulses)<.25)
  for(const view of views){
    const name=id+'-'+view
    const {before,after}=images[name]
    checkPixels(before)
    checkPixels(after)
    assert.equal(picture('old-'+name,[1280,720]),after.oldSha256)
    assert.equal(picture(name,[1280,720]),after.newSha256)
    if(decode)assert.deepEqual(measure(join(dir,'old-'+name+'.png'),join(dir,name+'.png')),after)
    if(source && !source.startsWith('--'))assert.deepEqual(measure(...rawPair(source,id,view,'before')),before)
    // Do not infer the shape of a crack from a global difference alone.
    // Small differences on intact surfaces can come from temporal sampling.
    assert(before.mae<.1 && before.over10<100,name+' · inspect intact camera alignment')
    assert(after.centerOver10>1000,name+' · inspect damage in the central crop')
    console.log(name,'· önce MAE',before.mae,'· değişen piksel',before.pixels,'→',after.pixels,
      '· Δ>10',before.over10,'→',after.over10,'· merkez Δ>10',before.centerOver10,'→',after.centerOver10)
  }
}

if(process.argv.includes('--video')){
  const row=records.regent.detail
  movie(join(dir,'regent.mp4'),'regent',row.reset.frame+1-10,row.first.frame-10)
}
const series=read('times.json')
assert.deepEqual(series.before,series.after,'benchmark driving trace changed')
assert.equal(series.pairs.length,6)
const pairs=series.pairs.map(([a,b])=>compare([
  {trace:series.before,samples:a},{trace:series.after,samples:b}
]))
for(const phase of ['drive','debris']){
  const mean=key=>pairs.reduce((s,p)=>s+p[phase][key],0)/pairs.length
  const maximum=key=>Math.max(...pairs.map(p=>p[phase][key]))
  const median=key=>{
    const values=series.pairs.flatMap(p=>p[key].filter(s=>s.phase===phase).map(s=>s.msPerFrame)).sort((a,b)=>a-b)
    const mid=values.length/2
    return (values[mid-1]+values[mid])/2
  }
  const a=mean('oldMs'),b=mean('newMs')
  console.log('R10',phase,a.toFixed(3),'→',b.toFixed(3),'ms',((b/a-1)*100).toFixed(2)+'%',
    '· ortanca',median(0).toFixed(3),'→',median(1).toFixed(3),'ms',
    '· en büyük göz/hedef/FOV farkı',maximum('maxSampledEyeShiftM'),maximum('maxSampledTargetShiftM'),maximum('maxSampledFovShiftDeg'))
}
fingerprint()
