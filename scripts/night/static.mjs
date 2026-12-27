import {fileURLToPath} from 'node:url'
import {runInNewContext} from 'node:vm'
import {buildSync} from 'esbuild'
import {builder} from '../interiors/geometry.mjs'
import {pack,record} from '../bake/atlas.mjs'
import {surface} from './surface.mjs'
import {propAtlas} from './collection.mjs'
import {models} from './models.mjs'

// Build in memory. A stale dist/game.js can never silently affect a bake.
export function packet(slot=26){
  const {outputFiles}=buildSync({absWorkingDir:fileURLToPath(new URL('../../',import.meta.url)),entryPoints:['ts/entry.ts'],bundle:true,format:'iife',globalName:'demo',write:false})
  const start=runInNewContext(outputFiles[0].text+';demo.default')
  return start('{}',slot)
}
export function instances(tick=packet()){
  const data=tick(0)
  const placed=[]
  for(let i=0;i<data.length;) {
    const wide=!!(data[i]&16),op=data[i]&~16
    const begin=i+16+(wide?op===6?6:3:0),end=begin+data[i+15]
    if(end>data.length)throw Error('Invalid frame')
    if(op===5) {
      const path=Buffer.from(data.slice(begin,end)).toString()
      const id=path.split('/').at(-1).replace('.glb','')
      const [x,y,z,a,b,c,r]=data.slice(i+2,i+9)
      const u=Math.cos(r),v=Math.sin(r)
      const matrix=[u*a,0,-v*a,0,0,b,0,0,v*c,0,u*c,0,x,y,z,1]
      placed.push({id,path,entity:data[i+1],matrix})
    }
    i=end
  }
  return placed
}
const sets={
  unit:{size:4096,parts:{shell:1,bulkhead:1.18,pedestal:1.35}},
  fixtures:{size:3072,parts:{capsule:1,locker:1,dock:.828,console:1.29,operator:1.28,board:1,chart:.72,grille:.8}},
  soft:{size:3072,parts:{sofa:.9,bed:1.382,table:1.364,manuals:1.43,cup:2.18,bottle:1.74,remote:2,towel:1.21,shots:1.83}},
}
export const range=4
export function geometry(enabled=true){
  const files={},layout={},objects=instances()
  for(const [id,[label,make,finish]] of Object.entries(models)){
    const g=builder(label,surface)
    make(g)
    files[id]={mesh:g.file,finish}
  }
  if(enabled)for(const [atlas,{size,parts}] of Object.entries(sets)){
    const items=[]
    for(const [id,weight] of Object.entries(parts)){
      const item=files[id],anchors=objects.filter(q=>q.id===id)
      if(anchors.length!==1||item.finish)throw Error('Expected one fixed placement of '+id)
      item.weight=weight
      items.push(item)
      item.finish=ctx=>record(ctx,'maps/'+atlas+'-light.png',anchors[0].matrix,range)
    }
    layout[atlas]=pack(items,size)
    console.log(atlas,layout[atlas])
  }
  if(enabled)layout.props=propAtlas
  return {files,layout,objects,range}
}
