import assert from 'node:assert/strict'
import test from 'node:test'
import {buildSync} from 'esbuild'
import {runInNewContext} from 'node:vm'
import {inspectModel} from './ground-check.mjs'

const {outputFiles}=buildSync({entryPoints:['game/valley-contact.ts'],bundle:true,
  format:'iife',platform:'neutral',globalName:'contact',write:false})
const {seat,cachedSurface,grade}=runInNewContext(outputFiles[0].text+';contact')

test('the contact sampler caches shared corners per surface, including zero heights',()=>{
  let n=0
  const ground=cachedSurface(x=>{n++;return x})
  assert.equal(ground(0,0),0)
  assert.equal(n,3)
  assert.equal(ground(0,0),0)
  assert.equal(n,3)
  assert.equal(cachedSurface(()=>4)(0,0),4)
  assert.throws(()=>ground(1000,0),/Valley bounds/)
})

test('seating rejects unsupported cliffs and flooded planting sites on either side',()=>{
  for(const sign of [-1,1]) {
    const cliff=x=>1+Math.min(0,sign*x)*3
    assert.equal(grade(cliff,0,0,.5),3)
    for(const kind of ['pine','stone','shrub']) {
      assert.equal(seat(cliff,kind,0,0,1,.38),undefined,kind)
    }
  }
  for (const kind of ['pine','fern','grass','flower','shrub'])
    assert.equal(seat(()=>-.04,kind,0,0,1,.52),undefined)
})

test('each rotated stone crosses the ground and the audit catches both directions of error',()=>{
  const ground=(x,z)=>.4+.085*x-.052*z
  const inspect=inspectModel('stone',ground)
  for(const size of [.5,1.7]) for(const angle of [-.73,1.82]) {
    const item=seat(ground,'stone',.3,-.7,size,angle)
    assert(item)
    const rocks=inspect(item)
    assert.equal(rocks.length,4)
    assert(rocks.every(p=>p.crossing && p.exposure>=.19))
    for(const offset of [3,-3]) {
      const [x,y,z]=item.position
      const changed=inspect({...item,position:[x,y+offset,z]})
      assert(changed.every(p=>!p.crossing && (offset>0 ? p.minGap>0 : p.maxGap<0)))
    }
  }
})
