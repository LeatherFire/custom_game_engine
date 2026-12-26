import assert from 'node:assert/strict'
import test from 'node:test'
import {summarize} from './live/pairs.mjs'
import {stats} from './live/quality.mjs'

function clock(enabled) {
  const order=enabled?'DD'+'IR'.repeat(148):'D'.repeat(150)
  return {enabled,order,dt:Array(150).fill(.02),
    ms:Array.from(order,(_,i)=>1+i*(enabled?10:20))}
}

test('H14 · generated presentations do not add game updates',()=>{
  const direct=summarize(clock(false))
  const paired=summarize(clock(true))
  assert.equal(direct.steadyDisplaysPerSecond,50)
  assert.equal(paired.steadyDisplaysPerSecond,100)
  for (const r of [direct,paired]) {
    assert.equal(r.rendered,150)
    assert.equal(r.realShown,150)
    assert.equal(r.updatesPerSimulationSecond,50)
    assert.equal(r.gameTimeRatio,1)
  }
  assert.equal(direct.generated,0)
  assert.equal(paired.generated,148)
})

test('H14 · missing and zero times stay in the record but do not count as displays',()=>{
  const input=clock(true)
  input.ms[82]=0     // I
  input.ms[107]=null // R
  const r=summarize(input)
  assert.equal(r.zero,1)
  assert.equal(r.missing,1)
  assert.equal(r.realShown,149)
  assert.equal(r.generatedShown,147)
  assert.equal(r.steadyDisplaysPerSecond,99.2)
  assert.equal(r.updatesPerSimulationSecond,50)
})

test('H14 · reject invalid frame order, damaged timestamps and simulation drift',()=>{
  const input=clock(true)
  for (const t of [-1,NaN,Infinity,'42',input.ms[41],input.ms[41]-1]) {
    const ms=input.ms.with(42,t)
    assert.throws(()=>summarize({...input,ms}),/timestamp/)
  }
  assert.throws(()=>summarize({...input,order:input.order.replace('IR','RI')}))
  assert.throws(()=>summarize({...input,dt:input.dt.slice(1)}))
  assert.throws(()=>summarize({...input,dt:Array(150).fill(.01)}),/real time/)
})

test('Quality · 180 complete samples, nanoseconds to milliseconds and nearest-rank p95',()=>{
  const sequence=Array.from({length:180},(_,i)=>(180-i)*1e6)
  assert.deepEqual(stats(sequence),{meanMs:90.5,p95Ms:171})
  assert.throws(()=>stats(sequence.slice(1)))
  assert.throws(()=>stats(sequence.with(27,0)))
})
