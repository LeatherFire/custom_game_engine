import test from 'node:test'
import assert from 'node:assert/strict'
import {validateChart,same} from './inventory.mjs'
import {png} from '../mesh-kit.mjs'

test('lightmaps · reject partial, incorrectly sized, and unsupported charts before installation',()=>{
  for(const channels of [3,4]) {
    const bytes=png(2,Buffer.alloc(4*channels,200))
    validateChart(bytes,'corner',2)
    const reject=b=>assert.throws(()=>validateChart(b,'corner',2),/chart corner/)
    const damaged=Buffer.from(bytes)
    damaged[42]^=1
    reject(damaged)
    reject(bytes.subarray(0,-8))
    reject(bytes.subarray(0,6))
    assert.throws(()=>validateChart(bytes,'corner',3),/chart corner/)
    for(const [at,value] of [[0,1],[12,0],[19,3],[23,4],[24,16],[25,0]]){
      const changed=Buffer.from(bytes)
      changed[at]=value
      reject(changed)
    }
  }
})

test('lightmaps · preprocessing rejects changed positions and missing, added or stale dependencies',()=>{
  const stamp={assets:{bed:'x',floor:'y'},anchor:[0,0,1],lamps:[{power:.921}]}
  same(stamp,structuredClone(stamp))
  for(const [copy,path] of [
    [{...stamp,anchor:[0,1,1]},/anchor\/1/],
    [{...stamp,lamps:[{power:.9}]},/lamps\/0\/power/],
    [{...stamp,assets:{bed:'x'}},/assets\/floor/],
    [{...stamp,assets:{...stamp.assets,lamp:'y'}},/assets\/lamp/],
    [{...stamp,assets:{...stamp.assets,bed:'z'}},/assets\/bed/],
  ]) assert.throws(()=>same(stamp,copy),path)
})
