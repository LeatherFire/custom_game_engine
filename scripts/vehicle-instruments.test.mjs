import test from 'node:test'
import assert from 'node:assert/strict'
import {readCluster} from './vehicles/dial.mjs'

test('Düz direksiyonda parlak ön panel şeridi amblemin yerini değiştirmez',()=>{
  const pixels=new Uint8Array(140*208*3)
  const paint=(x,y,w,h)=>{
    for(let j=y;j<y+h;j++)for(let i=x;i<x+w;i++)
      pixels.fill(255,3*(j*140+i),3*(j*140+i+1))
  }
  paint(32,114,76,8)
  assert.equal(readCluster(pixels,true).badge,null)
  paint(45,149,50,10)
  assert.deepEqual(readCluster(pixels,true).badge,{x:479.5,y:453.5,n:500,angle:0})
  pixels.fill(0)
  paint(50,124,40,10)
  assert.equal(readCluster(pixels,true).badge.y,428.5)
  paint(45,149,50,10)
  assert.equal(readCluster(pixels,true).badge,null)
})
