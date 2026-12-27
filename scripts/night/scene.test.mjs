import test from 'node:test'
import assert from 'node:assert/strict'
import {runInNewContext} from 'node:vm'
import {buildSync} from 'esbuild'
import {createScene} from '../../ts/engine.ts'
import {canStand,stand,cameraRig,views,duration} from '../../game/night-camera.ts'
import {fields,route} from './route.mjs'

const dt=Math.fround(1/60)
const bundle=buildSync({entryPoints:['game/night.ts'],bundle:true,write:false,format:'iife',globalName:'room'})
const setup=runInNewContext(bundle.outputFiles[0].text+';room.build')
function decode(data) {
  const list=[]
  let i=0
  while(i<data.length){
    const op=data[i]&~16
    const start=i+16+(data[i]&16?op===6?6:3:0)
    const next=start+data[i+15]
    list.push({op,id:data[i+1],p:[...data.slice(i+2,i+5)],f:[...data.slice(i+5,i+8)],
      manual:data[i+8],focus:data[i+9],fStop:data[i+10],natural:data[i+13],fov:data[i+14],
      text:Buffer.from(data.slice(start,next)).toString()})
    i=next
  }
  assert.equal(i,data.length)
  return list
}
function visitor(view=0,state={}) {
  let room,camera,time=0
  const notices=[],ids=new Map()
  const tick=createScene(s=>{room=setup(s,view,(...msg)=>notices.push(msg))},JSON.stringify(state))
  function frame(x=0,y=0,wheel=0,axis=0,keys=0,u=-1,v=-1,part) {
    const id=ids.get(part)
    if(part)assert.ok(id,'unregistered mesh '+part)
    const cmd=decode(tick(dt,time,x,y,wheel,axis,keys,u,v,Number(u>=0),id?id+':0:test':''))
    for(const row of cmd) {
      if(row.op===5)ids.set(row.text.split('/').at(-1).replace('.glb',''),row.id)
      if(row.op===6)camera=row
    }
    time+=dt
    return cmd
  }
  const first=frame()
  return {room,ids,notices,first,frame,get camera(){return camera},get state(){return JSON.parse(tick())}}
}
function replay(v,entry) {
  const [,n,x,y,w,a,k,u,t]=fields(entry)
  const out=v.frame(x,y,w,a,k,u,t,entry.part)
  if(entry.part)assert.ok(v.room.usedClick,entry.name+' was not handled')
  for(let i=1;i<n;i++)out.push(...v.frame(0,0,0,0,k))
  return out
}

test('night · all four views start in manual mode and can be taken over on foot',()=>{
  for(const [i,view] of views.entries()) {
    const v=visitor(i)
    assert.deepEqual(v.camera.p,view.position.map(Math.fround))
    assert.equal(v.camera.manual,1)
    assert.equal(v.camera.natural,1)
    assert.equal(v.camera.focus,0)
    assert.equal(v.camera.fStop,0)
    assert.equal(v.first.filter(c=>c.op===12).length,1)
    for(const keys of [1,2,4,8,9,6]) {
      v.room.select(i)
      v.frame(0,0,0,0,keys)
      const [x,,z]=v.camera.p
      const [sx,sz]=stand(view.position[0],view.position[2],false)
      assert.ok(Math.hypot(x-sx,z-sz)<=.0291)
      assert.ok(canStand(x,z,false))
    }
  }
})

test('night · the visitor can leave every second of every shot without entering a solid',()=>{
  const frame=(dt,keys=0)=>({dt,input:{move:{x:0,y:-keys},axis:0,zoom:0,orbitX:0,orbitY:0}})
  assert.equal(duration,48)
  for(let i=0;i<duration*4;i++) {
    let pose
    const rig=cameraRig({camera:c=>{pose=c}},4,()=>{})
    rig.update(frame(i/4),false)
    if(pose.fStop) {
      assert.ok(pose.focusDistance>.25&&pose.focusDistance<6)
      assert.ok(pose.fStop>1)
    }
    const [x,,z]=pose.position
    rig.update(frame(dt,1),false)
    assert.equal(rig.time,-1)
    assert.equal(pose.fStop,undefined)
    const [u,,v]=pose.position
    assert.ok(canStand(u,v,false),'blocked at '+i/4)
    assert.ok(Math.hypot(x-u,z-v)<1,'discontinuous takeover at '+i/4)
  }
})

test('night · no passage through a closed lift, blocked steps are silent',()=>{
  const v=visitor()
  v.room.act('door')
  assert.deepEqual(v.notices.at(-1),['locked',false])
  assert.equal(v.state.opened,undefined)
  for(const entry of route) {
    if(entry.name==='pass')continue
    if(entry.name==='open')break
    replay(v,entry)
  }
  const hits=replay(v,{name:'wall',keys:1,steps:140})
  assert.ok(v.camera.p[0]>6.3&&v.camera.p[0]<6.35)
  assert.ok(hits.some(c=>c.op===11&&/heel|sole/.test(c.text)))
  const silent=replay(v,{name:'wall',keys:1,steps:90})
  assert.ok(!silent.some(c=>c.op===11&&/heel|sole/.test(c.text)))
})

test('night · shared interaction route opens the lift, protects the threshold and closes behind the visitor',()=>{
  const v=visitor()
  for(const entry of route) {
    const packets=replay(v,entry)
    if(entry.name==='hold')assert.ok(v.state.hold&&packets.some(c=>c.text.endsWith('hold.glb')))
    if(entry.name==='online')assert.equal(v.state.hold,false)
    if(entry.name==='stop')assert.ok(v.state.still&&packets.some(c=>c.op===10&&c.text==='Stop'))
    if(entry.name==='spin')assert.equal(v.state.still,false)
    if(entry.name==='night')assert.equal(v.state.dark,true)
    if(entry.name==='lit')assert.equal(v.state.dark,false)
    if(entry.name==='turn')assert.ok(packets.some(c=>c.op===7&&c.id===v.ids.get('sentinel')))
    if(entry.name==='radio')assert.ok(packets.some(c=>c.op===11&&c.text.includes('radio.wav')))
    if(entry.name==='pass')assert.equal(v.room.hasCard,true)
    if(entry.name==='open')assert.equal(v.state.opened,true)
    if(entry.name==='arrival'){
      assert.ok(v.camera.p[0]>7.5)
      assert.deepEqual(v.notices.at(-1),['inside',true])
      v.room.act('door')
      assert.deepEqual(v.notices.at(-1),['clearance',false])
      assert.equal(v.state.opened,true)
    }
    if(entry.name==='close')assert.equal(v.state.opened,false)
  }
  assert.equal(v.state.card,true)
  assert.ok(v.camera.p[0]>6.3&&v.camera.p[0]<6.35)
  const again=visitor(0,v.state)
  assert.equal(again.room.hasCard,true)
  assert.equal(again.ids.has('pass'),false)
  assert.ok(again.ids.has('ready'))
})

test('night · an interrupted tour returns the previous switches and releases the lens',()=>{
  for(const [seconds,restored] of [[18.9,'hold'],[33.6,'unlit']]){
    const saved={dark:true,hold:true}
    const v=visitor(4,saved)
    for(let i=1;i<seconds*60;i++)v.frame()
    assert.deepEqual(v.state,saved)
    const end=v.frame(12)
    assert.ok(end.some(c=>c.op===5&&c.text.endsWith('/'+restored+'.glb')))
    assert.equal(v.room.filming,false)
    assert.equal(v.camera.focus,0)
    assert.deepEqual(v.state,saved)
  }
})

test('night · a full tour leaves the start view, display and real clock intact',()=>{
  const v=visitor(4)
  let clockUpdates=0,lensUpdates=0
  const drums=new Set(v.first.filter(c=>c.text.endsWith('/digit.glb')).map(c=>c.id))
  assert.equal(drums.size,6)
  for(let i=1;i<=duration*60;i++)for(const c of v.frame()){
    if(c.op===7&&drums.has(c.id))clockUpdates++
    if(c.op===6&&c.focus>0)lensUpdates++
  }
  assert.equal(v.room.filming,false)
  assert.equal(clockUpdates,54)
  assert.ok(lensUpdates>900)
  assert.deepEqual(v.state,{})
  assert.deepEqual(v.camera.p,views[0].position.map(Math.fround))
  assert.equal(v.camera.focus,0)
})

test('night · Blender tracks use the real tour, including every cut and both display swaps',async()=>{
  const {trace}=await import('./study.mjs')
  const {models,cameras,starts,fps}=trace()
  assert.equal(cameras.length,duration*fps)
  assert.deepEqual(starts,[1,300,540,780,1020,1200,1440,1680,1860,2100,2340,2580])
  for(const [i,c] of cameras.entries()) {
    assert.equal(c.length,9)
    assert.ok(c.every(Number.isFinite))
    if(c[7]>0)assert.ok(c[8]>.7)
    if(!i||starts.includes(i+1))continue
    const move=Math.hypot(...c.slice(0,3).map((v,j)=>v-cameras[i-1][j]))
    assert.ok(move<.05,'Unexpected dolly jump at '+i)
  }
  for(const model of models) {
    assert.ok(model.keys.every(([n,...values],i)=>values.length===7&&
      (!i||n>model.keys[i-1][0])&&values.every(Number.isFinite)))
  }
  for(const ids of [['online','hold'],['strips','unlit']]) {
    const rows=models.filter(m=>ids.includes(m.id))
    assert.deepEqual(rows.map(m=>m.id),[...ids,ids[0]])
    assert.equal(rows[0].end,rows[1].start)
    assert.equal(rows[1].end,rows[2].start)
    assert.equal(rows[2].end,undefined)
  }
})
