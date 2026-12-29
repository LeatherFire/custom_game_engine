// R03 · Designer data is the input. No test code is linked to game players.
import assert from 'node:assert/strict'
import {createRequire} from 'node:module'
import {execFileSync} from 'node:child_process'
import {closeSync,existsSync,mkdirSync,mkdtempSync,openSync,readFileSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {resolve,join} from 'node:path'
import {engine,json} from '../projects/project.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {circuit} from './create.mjs'

const rates=[30,60,120]
const native=join(engine,'target/release/examples/physics_steps')
const profile=['--locked','--release','--features','physics-check']
export function command(cmd,args,input){
  if(input==null)return execFileSync(cmd,args,{cwd:engine,stdio:['ignore','inherit','inherit']})
  // Both the scene and the replay can exceed a pipe buffer. A regular file
  // lets the probe read to EOF even during synchronous, repeated invocations.
  const work=mkdtempSync(join(tmpdir(),'luma-replay-'))
  try{
    const path=join(work,'input')
    writeFileSync(path,input)
    const fd=openSync(path,'r')
    try{
      return execFileSync(cmd,args,{cwd:engine,encoding:'utf8',timeout:30000,
        maxBuffer:24*1024*1024,stdio:[fd,'pipe','inherit']})
    }finally{closeSync(fd)}
  }finally{rmSync(work,{recursive:true})}
}

export function build(out){
  command('cargo',['build',...profile,'--example','physics_steps'])
  command('cargo',['build',...profile,'--lib','--target','wasm32-unknown-unknown'])
  const bind=join(engine,'.tools/wasm-bindgen')
  command(existsSync(bind)?bind:'wasm-bindgen',['--target','nodejs','--out-dir',out,'--out-name','sim',
    'target/wasm32-unknown-unknown/release/luma_engine.wasm'])
  writeFileSync(join(out,'package.json'),'{"type":"commonjs"}\n')
}

const repeat=(n,x)=>Array.from({length:n},()=>x)
const gas={throttle:1},stop={brake:1}
const max=values=>Math.max(...values)
const min=values=>Math.min(...values)
const round=(x,n=3)=>+x.toFixed(n)
const gates=(p,data)=>data.filter(p).length
const timed=(data,f)=>data.findIndex(f)<0?null:round((data.findIndex(f)+1)/30)
const wheel=(sample,index)=>sample.slice(10+index*14,24+index*14)
const wheels=s=>[0,1,2,3].map(i=>wheel(s,i))
const airborne=s=>wheels(s).every(w=>w[0]===0)
const pathError=([x,,z])=>Math.abs(Math.hypot(x-38,z-Math.max(-210,Math.min(30,z)))-40.33)

function layout(id,lane,course){
  const doc=course()
  const car=doc.nodes.find(n=>n.id===id)
  const other=doc.nodes.find(n=>n.vehicle && n.id!==id)
  // Additional isolation fixtures are derived from the same vehicle component.
  if(['bump','hold','ice','corner','handbrake','open','locked','limitedSlip'].includes(lane)){
    delete car.parent
    const slope=lane==='hold'||lane==='ice'?12*Math.PI/180:0
    const y=car.transform.position[1]
    const pose=(x,h,z=0)=>({position:[x,h*Math.cos(slope)-z*Math.sin(slope),h*Math.sin(slope)+z*Math.cos(slope)],rotation:[slope,0,0]})
    car.transform=pose(0,y)
    const box=(id,x,h,z,scale,grip)=>({id,mesh:'box',transform:{...pose(x,h,z),scale},body:{grip}})
    const split=['open','locked','limitedSlip'].includes(lane)
    const nodes=[car]
    if(split){
      // Same engine and tyres, low-grip left wheels. Isolate the differential.
      car.vehicle.transmission.differential=lane
      car.vehicle.tractionControl=false
      nodes.push(box('left',-90,-.125,0,[180,.25,360],.11),box('right',90,-.125,0,[180,.25,360],1))
    }else nodes.push(box('pad',0,-.125,0,[360,.25,360],lane==='ice'?.075:1))
    if(lane==='bump')nodes.push(box('step',car.vehicle.wheels[0].center[0],.044,-9,[.71,.09,1.1],1))
    return {schema:1,nodes}
  }
  const wet=lane==='jump'||lane==='low'
  car.transform.position[0]=wet?2.33:-2.33
  car.transform.position[2]=wet?5.64:4.1
  if(other)other.transform.position[0]=wet?-2.33:2.33
  if(lane==='low' || lane==='high'){
    // Isolate a single coefficient. Brake at the first 80 km/h crossing
    // on each long flat straight. Take-off points are identical.
    const surface=doc.nodes.find(n=>n.id==='grid' && n.body && !n.parent)
    if(surface)surface.body.grip=lane==='low'?.41:1
    for(const tile of doc.nodes.filter(n=>n.parent==='straight'||n.parent==='grip'||n.parent==='braking')){
      if(tile.transform.position[0]===-4 || tile.transform.position[0]===4)
        tile.body.grip=lane==='low'?.41:1
    }
    car.transform.position[0]=-2.33
    if(other)other.transform.position[0]=2.33
  }
  if(lane==='ray')for(const w of car.vehicle.wheels)w.contact='ray'
  if(lane==='wall'){
    doc.nodes.push({id:'barrier',mesh:'box',transform:{position:[-2.33,.57,-34],scale:[8,1.45,.48]},body:{}})
  }
  return doc
}

function testCase(wasm,course,id,kind,actions) {
  const doc=layout(id,kind,course)
  const source=JSON.stringify(doc)
  const replay=JSON.stringify(actions??JSON.parse(command(native,['60','lap',id],source)))
  let baseline,other
  const error={position:0,speed:0}
  for(const hz of rates){
    const data=JSON.parse(command(native,[String(hz),'vehicle',id],source+'\n'+replay))
    const web=JSON.parse(wasm.vehicle_trace(source,id,hz,replay))
    assert(data.length===web.length && data.every(row=>row.length===66 && row.every(Number.isFinite)))
    if(!baseline){baseline=data;other=web}
    else {
      assert(JSON.stringify(data)===JSON.stringify(baseline),'Native presentation-rate mismatch')
      assert(JSON.stringify(web)===JSON.stringify(other),'WASM presentation-rate mismatch')
    }
    for(const [i,a] of data.entries()){
      const b=web[i]
      error.position=Math.max(error.position,Math.hypot(a[0]-b[0],a[1]-b[1],a[2]-b[2]))
      error.speed=Math.max(error.speed,Math.abs(a[3]-b[3]))
    }
  }
  const metrics=samples=>{
    const peak=max(samples.map(s=>s[3]))
    const last=samples.at(-1)
    const info={time:round(samples.length/30),kmh:round(peak*3.6),zero100:timed(samples,s=>s[3]>=100/3.6),
      gears:[...new Set(samples.map(s=>s[5]))],abs:gates(s=>wheels(s).some(w=>w[11]),samples),
      traction:gates(s=>wheels(s).some(w=>w[12]),samples)}
    if(kind==='hold'||kind==='ice'){
      const first=samples[59]
      const creep=Math.hypot(last[0]-first[0],last[1]-first[1],last[2]-first[2])
      if(kind==='hold')assert(creep<.0001 && Math.abs(last[3])<1e-4,'Brake hold on a 12 degree slope')
      else assert(creep>5 && last[3]< -1,'No artificial parking lock on ice')
      return {time:info.time,creepMm:round(creep*1000),restKmh:round(last[3]*3.6,5)}
    }
    if(kind==='bump'){
      const hit=samples.findIndex(s=>wheel(s,0)[1]>.022)
      const left=samples.slice(Math.max(0,hit-2),hit+5)
      const close=max(left.map(s=>wheel(s,0)[1]))
      const across=max(left.map(s=>wheel(s,1)[1]))
      const up=max(samples.map(s=>s[9]))
      const rise=max(samples.map(s=>s[1]))-samples[0][1]
      assert(hit>0 && close>across+.035 && rise>.01 && up>.1)
      return {time:info.time,leftMm:round(1000*close),rightMm:round(1000*across),riseMm:round(rise*1000),upMps:round(up)}
    }
    if(kind==='corner'||kind==='handbrake'){
      const start=samples[actions.findIndex(a=>a.steer)-1]
      const heading=Math.atan2(last[6],-last[8])*180/Math.PI
      const rear=max(samples.map(s=>Math.abs(wheel(s,2)[7])))*180/Math.PI
      return {kmh:round(start[3]*3.6),turnDeg:round(heading),lateralM:round(last[0]),rearSlipDeg:round(rear)}
    }
    if(['open','locked','limitedSlip'].includes(kind)){
      const spec=doc.nodes.find(n=>n.id===id).vehicle.wheels
      const driven=[0,2].filter(i=>spec[i].driven&&spec[i+1].driven)
      assert(driven.length>0)
      const delta=samples.map(s=>Math.max(...driven.map(i=>Math.abs(wheel(s,i)[8]-wheel(s,i+1)[8]))))
      return {...info,forwardM:round(-last[2]),lateralM:round(last[0]),peakAxleDeltaRad:round(max(delta))}
    }
    if(kind==='lap'){
      const off=max(samples.map(pathError))
      assert(off<1.5 && last[0]<0 && Math.abs(last[2]-4.1)<1)
      assert(min(samples.map(r=>r[2]))< -248 && max(samples.map(r=>r[2]))>68)
      return {...info,maxLineError:round(off,5),gravel:gates(s=>wheels(s).some(w=>w[3]>0 && w[3]<.85),samples)}
    }
    if(kind==='wall'){
      const nearest=min(samples.map(s=>s[2]))
      assert(nearest> -32.5 && nearest< -30 && Math.abs(last[3])<.5)
      return {...info,forwardTravel:round(4.1-nearest),nearest:round(nearest)}
    }
    if(kind==='jump'){
      // The rumble strip can unweight all four wheels briefly. Only the
      // uninterrupted flight after the ramp counts toward jump duration.
      const allAir=samples.filter(airborne)
      const launch=samples.findIndex(s=>s[2]<-150 && airborne(s))
      const touch=samples.findIndex((s,i)=>i>launch && !airborne(s))
      assert(launch>0 && touch>launch)
      const air=samples.slice(launch,touch)
      const acrossRamp=samples.filter(s=>s[2]< -143 && s[2]>-220)
        .flatMap(s=>wheels(s).map(w=>w[1]))
      const rumble=samples.filter(s=>s[2]< -99&&s[2]> -128)
      const compression=rumble.flatMap(s=>wheels(s).map(w=>w[1]))
      const top=max(samples.map(s=>s[1]))
      const wet=samples.filter(s=>s[2]< -52&&s[2]> -88)
      const minGrip=min(wet.flatMap(s=>wheels(s).map(w=>w[3])))
      assert(air.length>=18 && allAir.every(s=>wheels(s).every(w=>w[2]===0&&w[4]===0&&w[5]===0)))
      assert(new Set(air.map(s=>s[5])).size===1 && max(compression)-min(compression)>.053)
      assert(allAir.length>air.length && air[0][1]>2 && samples[touch][1]<1.1)
      assert(max(acrossRamp)-min(acrossRamp)>.11)
      // Loss of contact must not teleport the wheels. A short, preloaded
      // spring can legitimately reach its end stop later during flight.
      const spec=doc.nodes.find(n=>n.id===id).vehicle.wheels
      const extension=spec.map((w,i)=>{
        const values=air.map(s=>wheel(s,i)[1])
        const limit=values.findIndex(v=>v<=-w.drop+1e-6)
        assert(values.every(v=>v>=-w.drop-1e-6))
        assert(values[0]>-w.drop+.003 && values[1]<values[0])
        const delta=max(values.slice(1).map((v,j)=>Math.abs(v-values[j])))
        assert(delta<(w.drop+w.raise)*.3, 'Abrupt suspension extension')
        if(limit>=0)assert(limit>=3,'Wheel snapped to the rebound stop')
        return {stopMs:limit<0?null:round(limit*1000/30),stepMm:round(delta*1000)}
      })
      // Keep the long-travel regression check when full droop requires
      // appreciably more than the mean static load of a wheel.
      const meanLoad=doc.nodes.find(n=>n.id===id).vehicle.mass*9.81/spec.length
      for(const [i,w] of spec.entries())if(w.spring*w.drop>1.28*meanLoad)
        assert(air.every(s=>wheel(s,i)[1]>-w.drop+.003))
      assert(top>2.5 && minGrip>0 && minGrip<.55 && wheels(last).every(w=>w[0]) && Math.abs(last[3])<.2)
      return {...info,extension,wetGrip:round(minGrip,5),
        rumbleMm:round(1000*(max(compression)-min(compression))),
        rampMm:round(1000*(max(acrossRamp)-min(acrossRamp))),
        otherAirSamples:allAir.length-air.length,
        airborne:round(air.length/30),airGear:air[0][5],peakY:round(top),restY:round(last[1])}
    }
    if(kind==='reverse'){
      assert(last[3]< -2.5 && last[5]===-1 && last[2]>7)
      return {time:info.time,gears:info.gears,reverseKmh:round(-last[3]*3.6)}
    }
    const brake=actions.findIndex(a=>a.brake)
    const start=samples[brake-1]
    const end=samples.slice(brake).find(s=>Math.abs(s[3])<.04)
    assert(end && Math.abs(last[3])<.04 && info.abs>0)
    return {...info,brakeKmh:round(start[3]*3.6),brakingMetres:round(start[2]-end[2])}
  }
  assert(error.position<.001 && error.speed<.001, `Cross-target drift for ${id} / ${kind}: ${JSON.stringify(error)}`)
  const result={id,kind,inputSha256:sha(replay),samples:baseline.length,native:metrics(baseline),wasm:metrics(other),
    maxErrorM:+error.position.toPrecision(4),maxSpeedErrorMps:+error.speed.toPrecision(4)}
  console.log(id,kind,JSON.stringify(result.native),result.maxErrorM,result.maxSpeedErrorMps)
  return result
}

export function measure(work,compile=true,course=circuit,obstacles=course){
  const probe=join(work,'probe')
  if(compile)build(probe)
  const wasm=createRequire(import.meta.url)(join(probe,'sim.js'))
  // Flat demo projects can reuse the reference circuit for two tests that
  // need real track features. Do not ship those assets or hidden colliders.
  const run=(id,kind,actions)=>testCase(wasm,kind==='jump'||kind==='lap'?obstacles:course,id,kind,actions)
  const log=[]
  for(const {id} of course().nodes.filter(n=>n.vehicle)){
    for(const kind of ['high','low','ray']){
      // Measure the braking interval from the first sampled 80 km/h crossing.
      const source=JSON.stringify(layout(id,kind,course))
      const trial=JSON.parse(command(native,['60','vehicle',id],source+'\n'+JSON.stringify(repeat(450,gas))))
      const n=1+trial.findIndex(s=>s[3]>=80/3.6)
      assert(n>0,`${id} / ${kind} did not reach 80 km/h`)
      log.push(run(id,kind,[...repeat(n,gas),...repeat(270,stop)]))
    }
    const [high,low,ray]=log.slice(-3).map(s=>s.native)
    assert([high,low,ray].every(s=>Math.abs(s.brakeKmh-80)<1.25))
    assert(low.brakingMetres>high.brakingMetres*1.6 && Math.abs(ray.brakingMetres-high.brakingMetres)<1.4)
    log.push(run(id,'straight',[...repeat(id==='regent'?304:id==='coupe'?180:252,gas),...repeat(210,stop)]))
    log.push(run(id,'jump',[...repeat(id==='regent'?322:id==='coupe'?210:297,gas),...repeat(225,stop)]))
    log.push(run(id,'wall',[...repeat(135,gas),...repeat(120,stop)]))
    log.push(run(id,'reverse',repeat(103,{throttle:-.5})))
    log.push(run(id,'lap'))
    log.push(run(id,'hold',repeat(360,stop)))
    log.push(run(id,'ice',repeat(180,stop)))
    log.push(run(id,'bump',repeat(id==='regent'?184:120,{throttle:.42})))
    const turn=JSON.parse(command(native,['60','vehicle',id],JSON.stringify(layout(id,'corner',course))+'\n'+JSON.stringify(repeat(240,gas))))
    const at=turn.findIndex(s=>s[3]>=60/3.6)+1
    assert(at>0)
    for(const kind of ['corner','handbrake'])log.push(run(id,kind,[...repeat(at,gas),...repeat(15,{steer:.5}),
      ...repeat(22,{steer:.5,handbrake:kind==='handbrake'?1:0})]))
    for(const kind of ['open','limitedSlip','locked'])log.push(run(id,kind,repeat(68,{throttle:.8})))
    for(const target of ['native','wasm']){
      const [turn,slide,open,lsd,lock]=log.slice(-5).map(s=>s[target])
      assert(turn.kmh===slide.kmh && Math.abs(turn.kmh-60)<1)
      assert(slide.rearSlipDeg>turn.rearSlipDeg*1.5 && slide.turnDeg>turn.turnDeg)
      assert(open.forwardM<lsd.forwardM && lsd.forwardM<lock.forwardM)
      assert(lock.peakAxleDeltaRad===0 && open.peakAxleDeltaRad>0)
      assert([open,lsd,lock].every(a=>a.traction===0))
    }
  }
  const record={schema:1,stepHz:120,sampleHz:30,rates,circuitSha256:sha(json(course())),log}
  if(obstacles!==course)record.obstaclesSha256=sha(json(obstacles()))
  writeFileSync(join(work,'physics.json'),json(record))
  return record
}
if(import.meta.main){
  const out=resolve(process.argv[2])
  mkdirSync(out,{recursive:true})
  measure(out,!process.argv.includes('--reuse'))
}
