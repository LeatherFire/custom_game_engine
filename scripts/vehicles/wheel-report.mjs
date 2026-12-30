// R11 · --reviewed decodes the published wheel pairs. With --pixels RUN
// also check the original images taken before the car struck the barrier.
import assert from 'node:assert/strict'
import {join} from 'node:path'
import {evidence} from '../scenes/report.mjs'
import {cars,measure} from './fracture-record.mjs'
import {compare} from './dent-times.mjs'
import {pair,sides} from './wheel-record.mjs'

const dir='output/impact/wheels'
const {read,picture,fingerprint}=evidence(dir)
const hash=/^[a-f0-9]{64}$/

function clean(w){
  assert.equal(w.pressure,1)
  assert.equal(w.rimDamage,0)
  assert.equal(w.toeOffset,0)
}

function drive({before,approach,first,stopped,reset},legacy=false,web=false){
  for(const s of [before,approach,first,stopped,reset]){
    assert.equal(s.wheels.length,4)
    assert(s.rpm>0 && !s.damage.disabled && !s.damage.exploded)
    assert.deepEqual(s.damage.detachedWheels,[])
  }
  for(const s of [before,approach,reset]){
    assert(s.damage.hits===0 && s.damage.amount===0 && !s.damage.smoking)
    assert.deepEqual(s.damage.detachedPanels,[])
    if(!legacy)s.wheels.forEach(clean)
  }
  for(const s of [first,stopped]){
    if(web && s===stopped && s.damage.hits===2){
      assert(s.damage.lastImpactMps<5 && s.damage.amount>first.damage.amount)
      assert.deepEqual(s.damage.detachedPanels,first.damage.detachedPanels)
    }else assert.equal(s.damage.hits,1)
    assert(s.damage.zone==='front' && s.damage.smoking)
    assert(s.damage.amount>0 && s.damage.amount<1 && s.damage.lastImpactMps>0)
    assert.equal(s.damage.detachedPanels.length,1)
    assert(['hood','bonnet'].includes(s.damage.detachedPanels[0]))
  }
  assert(Math.abs(approach.speed-13.9)<1 && Math.abs(stopped.speed)<2 && reset.speed>1)
  for(const [i,w] of stopped.wheels.entries()){
    const intact=before.wheels[i],repaired=reset.wheels[i]
    assert(intact.contact && w.contact && repaired.contact && w.load>0)
    if(legacy)continue
    if(i<2){
      assert(w.pressure>=0 && w.pressure<1)
      assert(w.rimDamage>0 && w.rimDamage<=1)
      assert(i===0 ? w.toeOffset<0 : w.toeOffset>0)
      // Straight approach. A damaged steering arm changes the actual tyre
      // heading under neutral input and a flat lowers the loaded hub.
      assert(Math.abs(w.steer-w.toeOffset)<1e-6)
      assert(w.center[1]<intact.center[1]-.005)
      assert(w.grip>0 && w.grip<intact.grip)
    }else clean(w)
    assert(Math.abs(repaired.steer)<1e-6)
    assert(Math.abs(repaired.grip-intact.grip)<1e-6)
  }
}

export function metal({old,new:current,pressures}){
  for(const run of [old,current]){
    const {before,approach,first,stopped,reset}=run
    assert.equal(before.frame,35)
    assert.equal(first.frame-approach.frame,1)
    assert.equal(stopped.frame-first.frame,76)
    assert.equal(reset.frame-first.frame,120)
    drive(run,run===old)
  }
  assert.equal(old.first.frame,current.first.frame)
  assert(Math.abs(old.first.damage.lastImpactMps-current.first.damage.lastImpactMps)<.01)
  assert.equal(pressures.length,13)
  assert.deepEqual(pressures[0],current.first.wheels.map(w=>w.pressure))
  assert.deepEqual(pressures.at(-1),current.stopped.wheels.map(w=>w.pressure))
  // The loss must span multiple game updates without reinflating either tyre.
  for(const [step,row] of pressures.entries()){
    assert.deepEqual(row.slice(2),[1,1])
    for(const i of [0,1]){
      const previous=step===0?1:pressures[step-1][i]
      assert(row[i]>=0 && row[i]<=previous && previous-row[i]<.101)
    }
  }
}

function checkPixels(p){
  assert(hash.test(p.oldSha256) && hash.test(p.newSha256))
  assert(Number.isInteger(p.peak) && p.peak>=0 && p.peak<=255 && p.mae>=0 && p.mae<=p.peak)
  assert([p.pixels,p.over10,p.centerOver10].every(Number.isInteger))
  assert(0<=p.centerOver10 && p.centerOver10<=640*360 && p.centerOver10<=p.over10)
  assert(p.over10<=p.pixels && p.pixels<=1280*720)
}

if(import.meta.main){
  const records=read('runs.json'),images=read('pixels.json')
  const arg=process.argv.indexOf('--pixels')
  const source=arg<0?undefined:process.argv[arg+1]
  const decode=arg>=0 || process.argv.includes('--reviewed')
  for(const id of cars){
    const entry=records[id]
    metal(entry)
    assert.equal(picture('editor-'+id,[2112,1528]),entry.editorSha256)
    assert.deepEqual(entry.editor.map(t=>t.stage),['hit','flat','reset'])
    const [,flat,reset]=entry.editor
    assert(flat.damage.hits===1 && !flat.damage.disabled && !flat.damage.detachedWheels.length)
    assert(flat.wheels.slice(0,2).every(w=>w.pressure<1 && w.rimDamage>0 && Math.abs(w.toeOffset)>.01))
    flat.wheels.slice(2).forEach(clean)
    assert(reset.damage.hits===0 && reset.speed>1)
    reset.wheels.forEach(clean)
    assert.equal(picture(id+'-alignment',[1280,720]),entry.alignment)
    if(id==='regent')assert.equal(picture(id+'-wheel-reset',[1280,720]),entry.repaired)
    for(const lang of ['ts','rust']){
      const run=entry[lang]
      assert.equal(run.car,id)
      assert.deepEqual(run.errors,[])
      drive(run,false,true)
      assert(run.reset.speed>2 && run.reset.contacts===4 && run.stopped.contacts===4)
      assert.equal(picture(lang+'-'+id,[1152,720]),run.hitSha256)
      if(id==='regent')assert.equal(picture(lang+'-'+id+'-opposite',[1152,720]),run.oppositeSha256)
      const hashes=[run.beforeSha256,run.hitSha256,run.resetSha256]
      assert(hashes.every(h=>hash.test(h)) && new Set(hashes).size===3)
    }
    for(const [i,side] of sides.entries()){
      const name=id+'-'+side
      const {before,after}=images[name]
      checkPixels(before)
      checkPixels(after)
      assert.equal(picture('old-'+name,[1280,720]),after.oldSha256)
      assert.equal(picture(name,[1280,720]),after.newSha256)
      if(decode)assert.deepEqual(measure(join(dir,'old-'+name+'.png'),join(dir,name+'.png')),after)
      if(source && !source.startsWith('--'))assert.deepEqual(measure(...pair(source,id,side,'before')),before)
      assert(before.mae<.1 && before.over10<100,name+' · inspect intact camera alignment')
      assert(after.centerOver10>1000,name+' · inspect wheel crop')
      const w=entry.new.stopped.wheels[i]
      console.log(name,'· önce MAE',before.mae,'· merkez Δ>10',before.centerOver10,'→',after.centerOver10,
        '· basınç',w.pressure.toFixed(3),'· jant',w.rimDamage.toFixed(3),'· açı °',(w.toeOffset*180/Math.PI).toFixed(2))
    }
  }
  const {before,after,pairs}=read('times.json')
  assert.equal(pairs.length,6)
  // Timing and inspection must use the same two builds. Matching approach
  // traces alone would also accept two runs of the intact-wheel binary.
  for(const [trace,car] of [[before,records.regent.old],[after,records.regent.new]]){
    assert.deepEqual(trace[car.stopped.frame].pos,car.stopped.pos)
    assert.deepEqual(trace[car.first.frame].damage,car.first.damage)
  }
  assert(records.regent.new.stopped.pos[1]<records.regent.old.stopped.pos[1]-.01)
  const results=pairs.map(([a,b])=>compare([{trace:before,samples:a},{trace:after,samples:b}],true))
  for(const phase of ['drive','debris']){
    const median=side=>{
      const samples=pairs.flatMap(pair=>pair[side].filter(t=>t.phase===phase).map(t=>t.msPerFrame)).sort((a,b)=>a-b)
      return ((samples[23]+samples[24])/2).toFixed(3)
    }
    const peak=key=>Math.max(...results.map(o=>o[phase][key]))
    console.log('R11',phase,'· ortanca ms',median(0),'→',median(1),'· bakış farkları',
      peak('maxSampledEyeShiftM'),peak('maxSampledTargetShiftM'),peak('maxSampledFovShiftDeg'))
  }
  fingerprint()
}
