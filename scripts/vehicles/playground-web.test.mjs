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
