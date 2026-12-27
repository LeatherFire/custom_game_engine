// Flatten an ordinary tour packet stream into editable Blender tracks.
// No game logic is duplicated in Blender or executed when opening the file.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {same} from './inventory.mjs'
import {packet,instances} from './static.mjs'
import {duration,views} from '../../game/night-camera.ts'

export function trace(){
  const fps=60,dt=Math.fround(1/fps)
  const tick=packet(30)
  const models=new Map(),poses=[],cameras=[]
  const round=x=>Math.round(x*1e6)/1e6
  const starts=[]
  let last
  function advance(step){
    const data=tick(step?dt:0,step?dt*(step-1):0)
    for(let i=0;i<data.length;){
      const op=data[i]&~16,entity=data[i+1]
      const start=i+16+(data[i]&16?op===6?6:3:0),end=start+data[i+15]
      assert(end<=data.length)
      const pose=()=>Array.from(data.slice(i+2,i+9),round)
      if(op===5){
        const path=Buffer.from(data.slice(start,end)).toString()
        const id=path.split('/').at(-1).replace('.glb','')
        assert.equal(path,'assets/night/'+id+'.glb')
        const item={id,path,entity,start:step,keys:[[step,...pose()]]}
        assert(!models.has(entity))
        models.set(entity,item)
      }else if(op===7){
        const keys=models.get(entity).keys
        if(keys.at(-1)[0]===step)keys.pop()
        keys.push([step,...pose()])
      }else if(op===8){
        models.get(entity).end=step
      }else if(op===6){
        const shot=[...Array.from(data.slice(i+2,i+8),round),data[i+14],data[i+9],data[i+10]]
        const jump=last&&Math.hypot(...shot.slice(0,3).map((v,k)=>last[k]-v))
        if(!last||jump>.12)starts.push(Math.max(1,step))
        last=shot
      }
      i=end
    }
    if(step)cameras.push(last)
    else for(const {entity,id} of models.values())poses.push([entity,id])
  }
  for(let i=0;i<=fps*duration;i++)advance(i)
  assert.deepEqual(poses,instances().map(({entity,id})=>[entity,id]))
  return {fps,starts,cameras,models:[...models.values()]}
}

if(import.meta.main){
  const layout=JSON.parse(readFileSync('.tools/night/scene.json'))
  same(layout.objects,instances())
  assert.deepEqual(layout.views,views)
  const tour=trace()
  console.log(tour.cameras.length+' samples, cuts',tour.starts,'models',tour.models.length)
  writeFileSync('.tools/night/study.json',JSON.stringify({views,tour}))
}
