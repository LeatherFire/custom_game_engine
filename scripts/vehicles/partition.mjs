// R08 · Compare what the GPU can actually see in every closed piece.
// Match triangle corners in order (winding matters), not accessor numbers or
// GLB layout. Resource indices, buffer offsets and draw order may change.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {bodyAssets} from './breakaway.mjs'

const sha=b=>createHash('sha256').update(b).digest('hex')
function inspect(buf,batches){
  const end=20+buf.readUInt32LE(12),g=JSON.parse(buf.toString('utf8',20,end)),bin=buf.subarray(end+8)
  function bytes(i){
    const v=g.bufferViews[i],start=v.byteOffset??0
    return bin.subarray(start,start+v.byteLength)
  }
  function data(i){
    const a=g.accessors[i]
    const width=({SCALAR:1,VEC2:2,VEC3:3,VEC4:4})[a.type]*({5121:1,5123:2,5125:4,5126:4})[a.componentType]
    const start=a.byteOffset??0
    const stride=g.bufferViews[a.bufferView].byteStride??width
    assert(width&&stride>=width&&!a.sparse)
    return {width,stride,start,raw:bytes(a.bufferView),layout:[a.type,a.componentType,!!a.normalized]}
  }
  const textures=(g.textures??[]).map(t=>{
    const {bufferView,...image}=g.images[t.source]
    return {image,sha:sha(bytes(bufferView)),sampler:g.samplers?.[t.sampler]}
  })
  function resolve(obj){
    for(const [key,value] of Object.entries(obj))if(value&&typeof value==='object'){
      if(key.endsWith('Texture'))value.index=textures[value.index]
      else resolve(value)
    }
    return obj
  }
  const materials=g.materials.map(resolve)
  function visit(index,parents){
    const {mesh,children=[],...node}=g.nodes[index]
    const path=[...parents,node]
    for(const child of children)visit(child,path)
    for(const p of g.meshes[mesh]?.primitives??[]){
      const fields=Object.keys(p.attributes).sort()
      const attributes=fields.map(k=>data(p.attributes[k]))
      const key=sha(JSON.stringify([path,p.mode??4,materials[p.material],fields,attributes.map(a=>a.layout)]))
      if(!batches.has(key))batches.set(key,[])
      const group=batches.get(key)
      const ids=data(p.indices)
      const corners=g.accessors[p.indices].count
      assert.equal(corners%3,0)
      const size=attributes.reduce((n,a)=>n+a.width,0)
      const tri=Buffer.alloc(3*size)
      for(let i=0;i<corners;){
        let write=0
        for(let corner=0;corner<3;corner++,i++){
          const vertex=ids.raw.readUIntLE(ids.start+i*ids.stride,ids.width)
          for(const a of attributes){
            const offset=a.start+vertex*a.stride
            write+=a.raw.copy(tri,write,offset,offset+a.width)
          }
        }
        assert.equal(write,tri.length)
        group.push(tri.toString('base64'))
      }
    }
  }
  for(const i of g.scenes[g.scene].nodes)visit(i,[])
}

function summary(files){
  const batches=new Map(),h=createHash('sha256')
  let triangles=0
  for(const data of files)inspect(data,batches)
  for(const key of [...batches.keys()].sort()){
    h.update(key)
    const tris=batches.get(key)
    triangles+=tris.length
    for(const tri of tris.sort())h.update(tri)
  }
  return {surfaces:batches.size,triangles,content:h.digest('hex')}
}
const output=bodyAssets()
for(const car of ['coupe','kora']){
  const source=readFileSync(new URL('../../assets/vehicles/'+car+'.glb',import.meta.url))
  const parts=[...output].filter(([file])=>file.startsWith('assets/vehicles/'+car+'-')).map(([,bytes])=>bytes)
  const original=summary([source]),split=summary(parts)
  assert.deepEqual(split,original,car+' · changed geometry, node, texture or material')
  console.log(car,parts.length,'GLB',original)
}
