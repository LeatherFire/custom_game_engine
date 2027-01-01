import test from 'node:test'
import assert from 'node:assert/strict'
import {compare} from './playground-web.mjs'

// Synthetic feedback tests the gate itself, not the renderer or the physics.
const reference={
  station:'control',errors:[],gpu:{format:'bgra8unorm',width:1152,height:720},
  rest:{contacts:4},approach:{speed:10,position:[0,.626,-16]},
  clear:{speed:18,position:[0,.626,-46]},stop:{speed:.01},
  reset:{position:[0,.626,0],damage:{amount:0},contacts:4},
  velocity:Array.from({length:96},(_,i)=>[0,i===20?-.005:0]),
}
test('Sürtme, rayın ters yönünde sapma gerektirir',()=>{
  compare(reference,reference)
  for(const station of ['left','right']){
    const input={...structuredClone(reference),station}
    assert.throws(()=>compare(input,reference),/lateral/)
    input.clear.position[0]=station==='left'?1.61:-1.61
    compare(input,reference)
    input.clear.position[0]*=-1
    assert.throws(()=>compare(input,reference),/lateral/)
  }
})
test('Yük tepkisi boş şeritle aynı adımda karşılaştırılır',()=>{
  for(const station of ['side','glass','roof']){
    const input={...structuredClone(reference),station}
    const side=station==='side',index=side?63:24
    assert.throws(()=>compare(input,reference),/contact/)
    input.velocity[index][side?0:1]=side?.002:-.002
    assert.deepEqual(compare(input,reference),{axis:side?'right':'down',tick:index+1,deltaMps:.002})
    input.velocity[0][side?0:1]=side?.004:-.004
    assert.throws(()=>compare(input,reference),/contact/)
  }
})
test('Sekiz darbenin yatay hız farkı ve ivmesi aynı saatli denetimden çıkarılır',()=>{
  const control=structuredClone(reference)
  const ticks=[58,62,67,70,74,77,81,84]
  for(let i=0;i<96;i++)control.velocity[i][0]=i%2?.002:-.002
  const input={...structuredClone(control),station:'multi'}
  assert.throws(()=>compare(input,control),/lateral pulses/)
  for(const [index,tick] of ticks.entries()){
    const sign=index%2?-1:1
    input.velocity[tick-1][0]+=sign*.004
    input.velocity[tick][0]+=sign*.005
  }
  input.velocity[90][0]+=.00035
  const {pulses}=compare(input,control)
  assert.deepEqual(pulses.map(p=>p.tick),ticks)
  for(const [index,p] of pulses.entries()){
    assert.equal(p.axis,index%2?'left':'right')
    assert.equal(p.deltaMps,index%2?-.004:.004)
    assert.equal(p.accelerationMps2,index%2?-.12:.12)
  }
  // Moving a hit into spring settling must not replace a missing one.
  input.velocity[8][0]+=.004
  for(const i of [57,58])input.velocity[i][0]=control.velocity[i][0]
  assert.throws(()=>compare(input,control),/lateral pulses/)
})
test('Tek yan darbe sonrası yavaşlama karşı yönde bir temas sayılmaz',()=>{
  const input={...structuredClone(reference),station:'multi'}
  for(let i=49;i<95;i+=5){
    input.velocity[i][0]=.004
    input.velocity[i+1][0]=.001
  }
  assert.throws(()=>compare(input,reference),/lateral pulses/)
})
