// Held W+A / W+D with a cold launch and with a run-up. A presentation
// step never changes the 120 Hz tyre / drivetrain integration.
import assert from 'node:assert/strict'
import {createRequire} from 'node:module'
import {mkdirSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {json,engine} from '../projects/project.mjs'
import {build,command} from './physics.mjs'
import {track} from './regent.mjs'
import {vehicle} from './create.mjs'

const rates=[30,60,120]
const rounded=v=>+v.toFixed(3)
function readout(data,start){
  const after=data.slice(start+150)
  const speeds=after.map(s=>s[3]*3.6)
  const heading=([,,,,,,x,,z])=>Math.atan2(-x,-z)
  let turn=0
  let back=0
  for(let i=1;i<after.length;i++){
    const a=after[i-1],b=after[i],delta=heading(b)-heading(a)
    turn+=Math.atan2(Math.sin(delta),Math.cos(delta))
    back=Math.max(back,-(b[0]-a[0])*a[6]-(b[2]-a[2])*a[8])
  }
  return {minKmh:rounded(Math.min(...speeds)),maxKmh:rounded(Math.max(...speeds)),
    finalKmh:rounded(speeds.at(-1)),backwardsM:rounded(back),turns:rounded(turn/(2*Math.PI)),
    samplesKmh:data.filter((_,i)=>i%90===89).map(s=>rounded(s[3]*3.6))}
}

export function turns(dir,previous){
  mkdirSync(dir)
  const probe=join(dir,'probe')
  build(probe)
  const wasm=createRequire(import.meta.url)(join(probe,'sim.js'))
  const current=join(engine,'target/release/examples/physics_steps')
  const results=[]
  for(const id of ['regent','coupe','kora']){
    const doc=track()
    const car=doc.nodes[0]
    if(id!=='regent')car.vehicle=vehicle(id==='kora')
    // Identical pre-damage data for the optional older binary.
    delete car.vehicle.damage
    car.id=id
    const wheel=car.vehicle.wheels[0]
    car.transform.position[1]=wheel.radius-wheel.center[1]
    const source=JSON.stringify(doc)
    for(const steer of [-1,1])for(const straight of [0,150,300]){
      const actions=Array.from({length:straight+900},(_,i)=>i<straight?{throttle:1}:{steer,throttle:1})
      const input=JSON.stringify(actions)
      const run=(binary,hz)=>JSON.parse(command(binary,[String(hz),'vehicle',id],source+'\n'+input))
      let mac,web
      for(const hz of rates){
        const a=run(current,hz)
        const b=JSON.parse(wasm.vehicle_trace(source,id,hz,input))
        if(mac){
          assert.deepEqual(a,mac,'Metal host input-rate mismatch')
          assert.deepEqual(b,web,'WASM input-rate mismatch')
        }else{mac=a;web=b}
      }
      const row={id,steer,runUpSeconds:straight/30,
        native:readout(mac,straight),wasm:readout(web,straight),
        baseline:previous?readout(run(previous,60),straight):undefined}
      console.log(id,steer,row.runUpSeconds,row.baseline?.minKmh,row.native.minKmh,row.wasm.minKmh,row.native.turns,row.native.backwardsM)
      results.push(row)
    }
  }
  writeFileSync(join(dir,'turns.json'),json({stepHz:120,rates,holdSeconds:30,excludeFirstSeconds:5,results}),{flag:'wx'})
  for(const {steer,native,wasm} of results)for(const data of [native,wasm]){
    assert(data.minKmh>12 && data.backwardsM===0)
    assert(Math.sign(data.turns)===-steer && Math.abs(data.turns)>1)
  }
}
if(import.meta.main){
  assert(process.argv[2],'turns.mjs NEW_OUTPUT [OLDER_NATIVE_BINARY]')
  turns(resolve(process.argv[2]),process.argv[3]&&resolve(process.argv[3]))
}
