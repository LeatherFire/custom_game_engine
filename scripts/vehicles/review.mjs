// Checks shared by the two driving projects. They use only checked-in
// measurements. Blender, Cargo, ffmpeg and a GPU are not needed by npm check.
import assert from 'node:assert/strict'
import {readFileSync,readdirSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {json} from '../projects/project.mjs'

// The archived R03/R07 deliveries predate R15. Check that the opt-in is
// exactly the expected default before reconstructing those original bytes.
// systems-report checks all current files against fresh TS and Rust exports.
export function recordedScene(doc,expected){
  if(sha(json(doc))===expected)return doc
  const archived=structuredClone(doc)
  for(const {vehicle} of archived.nodes)if(vehicle){
    assert.deepEqual(vehicle.damage.mechanics,{})
    delete vehicle.damage.mechanics
  }
  assert.equal(sha(json(archived)),expected)
  return archived
}

export function reviewedModels({read},assets,expected,report='inspection.json',generated=new Map()){
  const {files,validator}=read(report)
  assert.equal(validator,'2.0.0-dev.3.10')
  const names=expected?[...new Set(expected)].sort():readdirSync(assets).filter(x=>x.endsWith('.glb')).sort()
  assert.deepEqual(Object.keys(files).sort(),names)
  for(const [name,test] of Object.entries(files)){
    const b=generated.get(join(assets,name))??readFileSync(join(assets,name))
    assert.equal(test.sha256,sha(b),name)
    assert.equal(test.bytes,b.length)
    assert.equal(test.luma,'ok')
    assert.equal(test.warnings+test.errors,0,name)
    assert(test.infos>=0 && test.hints>=0)
    assert(test.frames>=test.normals && test.thick>=0)
  }
  return files
}

export function reviewedPhysics(data,doc,ids){
  assert.deepEqual([data.schema,data.stepHz,data.sampleHz,data.rates],[1,120,30,[30,60,120]])
  assert.equal(data.circuitSha256,sha(json(doc)))
  const rows=data.log
  const kinds=['high','low','ray','straight','jump','wall','reverse','lap','hold','ice',
    'bump','corner','handbrake','open','limitedSlip','locked']
  assert.equal(rows.length,kinds.length*ids.length)
  for(const row of rows){
    assert.match(row.inputSha256,/^[a-f0-9]{64}$/)
    assert(row.samples>0)
    assert.deepEqual(row.native,row.wasm)
    assert.equal(row.maxErrorM,0)
    assert.equal(row.maxSpeedErrorMps,0)
  }
  const samples=rows.reduce((sum,row)=>sum+row.samples,0)
  assert(samples>5000*ids.length)
  for(const id of ids){
    const cases=rows.filter(a=>a.id===id)
    assert.deepEqual(cases.map(r=>r.kind),kinds)
    const t=Object.fromEntries(cases.map(r=>[r.kind,r.native]))
    assert(t.high.brakingMetres*1.6<t.low.brakingMetres && t.high.abs && t.low.abs)
    assert([t.high,t.low,t.ray].every(r=>Math.abs(r.brakeKmh-80)<1))
    assert(t.straight.zero100>0 && t.straight.zero100<10 && t.straight.gears.includes(id==='regent'?2:3))
    assert(t.jump.airborne>1 && t.jump.rampMm>110 && t.jump.rumbleMm>70 && t.jump.otherAirSamples>0 && t.jump.wetGrip<.5)
    const wheels=doc.nodes.find(n=>n.id===id).vehicle.wheels
    assert.equal(t.jump.extension.length,wheels.length)
    for(const [i,{stopMs,stepMm}] of t.jump.extension.entries()){
      assert(stopMs===null || stopMs>=100)
      assert(stepMm>0 && stepMm<300*(wheels[i].raise+wheels[i].drop))
    }
    assert(t.wall.forwardTravel<37 && t.reverse.reverseKmh>10)
    assert(t.lap.maxLineError<1 && t.lap.gravel>0 && t.hold.creepMm<1 && t.ice.creepMm>1000)
    assert(t.bump.leftMm>20 && t.bump.rightMm<0 && t.handbrake.rearSlipDeg>1.5*t.corner.rearSlipDeg)
    assert(t.locked.peakAxleDeltaRad===0 && t.open.forwardM<t.limitedSlip.forwardM && t.limitedSlip.forwardM<t.locked.forwardM)
  }
  return samples
}

export function reviewedLamps(records,id){
  checkedPair(records,id,false)
  checkedPair(records,id+'-web',true)
}
function checkedPair({read,picture},id,web){
  const states=read(id+'-lamps.json')
  assert.deepEqual(states.map(s=>s.case),['off','brake','reverse','both','reset'])
  for(const {case:key,red,white,gear,brake,control,floor} of states){
    if(web)assert.equal(control,1)
    assert.equal(floor.length,2)
    for(const n of [...red,...white,...floor])assert(Number.isInteger(n) && n>=0)
    picture(id+'-lamps-'+key,[1600,900])
    assert.equal(gear,['reverse','both'].includes(key)?-1:1)
    assert.equal(brake,['brake','both'].includes(key))
    // Same GLBs in both halves. Only the left instance receives input.
    assert(red[1]<600 && white[1]<60)
    assert(brake?red[0]>4000:red[0]<600)
    assert(gear<0?white[0]>160:white[0]<60)
  }
}

export function reviewedWeb({read,picture},lang,sedan=false){
  const web=read(lang+'-web.json')
  assert.equal(web.lang,lang)
  assert.equal(web.format,'bgra8unorm')
  assert.deepEqual(web.size,[960,600])
  const stats=web.stats
  assert.equal(stats.length,sedan?1:2)
  assert(stats[0].maxSteer>.03 && stats[0].maxKmh>63)
  if(sedan)assert(stats[0].gears.includes(-1) && stats[0].gears.includes(2) && stats[0].abs)
  else assert(stats[1].wet && stats[1].landed && stats[1].gears.includes(3))
  assert(stats.every(s=>s.braking && s.maxRpm>2500))
  const a=web.audio
  assert(a.active>8 && a.stereo>4 && a.active<=a.blocks && a.meanSquare>0)
  assert(a.peak>.01 && a.peak<1 && a.sampleRate===48000)
  assert.deepEqual(a.files,sedan?['idle.wav','landing.wav','load.wav','slip.wav']:
    ['kora-idle.wav','kora-load.wav','landing.wav','slip.wav','vela-idle.wav','vela-load.wav'])
  const views=sedan?['start','closed','half','open','shut','coast','brake','reverse','driver-r','driver','speed','turn','front','side','back']:
    ['start','coast','brake','reverse','coupe','kora','jump','camera','overhead','wheel','exterior']
  assert.deepEqual(Object.keys(web.images),views)
  for(const view of views)assert.equal(picture(lang+'-web-'+view,[960,600]),web.images[view])
  assert.equal(new Set(Object.values(web.images)).size,views.length)
  return web
}

export function reviewedAudio({read},dir,sedan=false){
  const a=read('audio.json')
  assert.deepEqual([a.schema,a.sampleRate,a.channels,a.fps,a.frames,a.trimStartFrames],[1,48000,2,30,810,10])
  assert(a.maxRate<.0001 && a.maxDb<.002 && a.rmsError<.0005 && a.maxAmplitude<.01)
  for(const v of [a.ts,a.rust]){
    assert(v.peak>.02 && v.peak<1 && v.rmsDb<0 && v.differenceDb<0)
    assert.equal(v.secondsDb.length,27)
  }
  for(const id of sedan?[1]:[1,5]){
    const idle=a.voices[id],drive=a.voices[id+1],skid=a.voices[id+2]
    assert(idle.path.endsWith('idle.wav') && idle.first===0 && idle.fastest>1.5)
    assert(drive.path.endsWith('load.wav') && drive.fastest>1 && drive.slowest<.6 && drive.peakDb> -20)
    assert(skid.path.endsWith('slip.wav') && skid.frames>4 && skid.fastest>skid.slowest)
  }
  if(!sedan){
    const {airFrame,airSeconds}=read('ts-metal.json')
    const landing=airFrame+Math.round(airSeconds*a.fps)-a.trimStartFrames
    assert(a.hits.includes(landing) && a.hits.every(i=>i<airFrame-a.trimStartFrames||i>=landing))
  }
  const bytes=readFileSync(join(dir,sedan?'regent.mp4':'circuit.mp4'))
  assert(bytes.includes('avc1') && bytes.includes('mp4a'))
  assert.deepEqual(a.movie,{sha256:sha(bytes),frames:810,width:1280,height:720,hz:48000,channels:2,duration:27})
}

// Recompute rates and percentiles. These are update intervals, not display flips.
export function reviewedLive(trial,digest,sedan=false){
  assert.equal(trial.schema,1)
  assert.equal(trial.circuitSha256,digest)
  for(const target of [trial.metal,trial.web]){
    assert.deepEqual(target.size,[1440,900])
    assert(target.startZ<=0 && target.startZ> -3)
    if(sedan){
      assert(target.endZ<=-140 && target.endZ> -144)
      assert(target.landingZ===null && target.maxKmh>92)
    }else{
      assert(target.endZ<=-184 && target.endZ> -188)
      assert(target.landingZ< -190 && target.landingZ> -206 && target.maxKmh>100)
    }
    const sorted=target.intervalsUs.toSorted((a,b)=>a-b)
    const time=sorted.reduce((a,b)=>a+b,0)
    assert(sorted.every(t=>Number.isInteger(t) && t>0))
    assert.equal(sorted.length,target.frames)
    assert.equal(target.seconds,time/1e6)
    assert.equal(target.updatesPerSecond,+(target.frames/target.seconds).toFixed(3))
    assert.equal(target.over33,sorted.filter(t=>t>1e6/30).length)
    for(const [key,p] of [['medianMs',.5],['p95Ms',.95],['p99Ms',.99],['maxMs',1]]){
      assert.equal(target[key],sorted[Math.ceil(p*sorted.length)-1]/1e3)
    }
  }
}

export function summary(doc,rows,id){
  const {mass,engine,transmission}=doc.nodes.find(n=>n.id===id).vehicle
  const result=key=>rows.find(r=>r.id===id && r.kind===key).native
  return {mass,torque:Math.max(...engine.torqueCurve.map(p=>p[1])),
    gears:transmission.ratios.length,zero100:result('straight').zero100,
    brake:['high','low'].map(k=>result(k).brakingMetres),
    corner:['corner','handbrake'].map(k=>result(k).turnDeg),
    axle:['open','limitedSlip','locked'].map(k=>result(k).forwardM)}
}
