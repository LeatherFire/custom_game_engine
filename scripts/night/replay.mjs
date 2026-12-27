// Validate the engine's real ray picks against a replay of the TS packet.
// Compare logical steps too. Two renderers could otherwise agree on a miss.
import assert from 'node:assert/strict'
import {packet} from './static.mjs'
import {fields,route} from './route.mjs'

export function replay(hits){
  const lines=hits.trimEnd().split('\n')
  assert.equal(lines.length,route.length)
  const tick=packet(),dt=Math.fround(1/60)
  const models=new Map()
  let t=0,eye
  function frame(x=0,y=0,w=0,a=0,k=0,u=-1,v=-1,hit='') {
    const data=tick(dt,t,x,y,w,a,k,u,v,Number(u>=0),hit)
    for(let i=0;i<data.length;){
      const op=data[i]&~16
      const start=i+16+(data[i]&16?op===6?6:3:0)
      const end=start+data[i+15]
      if(op===5)models.set(data[i+1],Buffer.from(data.slice(start,end)).toString().split('/').at(-1).replace('.glb',''))
      if(op===6)eye=Array.from(data.slice(i+2,i+5))
      i=end
    }
    t+=dt
  }
  for(let i=0;i<32;i++)frame()
  const results=[]
  for(const entry of route){
    const [name,n,x,y,w,a,k,u,v]=fields(entry)
    const [step,hit]=lines.shift().split('\t')
    assert.equal(step,name)
    const part=hit==='-'?undefined:models.get(Number(hit.split(':')[0]))
    if(entry.part)assert.match(hit,/^\d+:\d+:/,name)
    else assert.equal(hit,'-')
    assert.equal(part,entry.part,name+' · '+hit+' selected '+part+' instead of '+entry.part)
    frame(x,y,w,a,k,u,v,entry.part?hit:'')
    for(let i=1;i<n;i++)frame(0,0,0,0,k)
    const state=JSON.parse(tick())
    if(name==='hold'||name==='online')assert.equal(state.hold,name==='hold')
    if(name==='stop'||name==='spin')assert.equal(state.still,name==='stop')
    if(name==='night'||name==='lit')assert.equal(state.dark,name==='night')
    if(name==='pass')assert.equal(state.card,true)
    if(name==='sit')assert.equal(eye[1],Math.fround(1.173))
    if(name==='open'||name==='close')assert.equal(state.opened,name==='open')
    if(name==='arrival')assert(eye[0]>7.5)
    if(name==='blocked')assert(eye[0]>6.3&&eye[0]<6.35)
    results.push({name,part:part??null,eye:eye.map(x=>+x.toFixed(4))})
  }
  return results
}
