// Partition the two licensed sample GLBs while creating a new game. Never
// alter a source asset, produce geometry at runtime or send Blender to a player.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import groups from './breakaway.json' with {type:'json'}

const file=(car,key)=>'assets/vehicles/'+car+'-'+key+'.glb'

export function bodywork(car){
  const panels=Object.entries(groups[car].parts).map(([id,box])=>({id,...structuredClone(box)}))
  return {
    chassis:file(car,'shell'),
    panels:panels.map(({id})=>({id,model:file(car,id)})),
    breakaway:panels,
  }
}

// The Blender exporter batches the cage's surfaces by finish. Its original
// authoring groups map to triangle ranges, including the split tangent seams.
function sections(doc,bin,groups) {
  const batches=new Map()
  function data(i){
    const a=doc.accessors[i]
    const b=doc.bufferViews[a.bufferView]
    assert(!b.byteStride && !a.sparse && !a.byteOffset)
    const start=b.byteOffset??0
    return bin.subarray(start,start+b.byteLength)
  }
  for(const p of doc.meshes[0].primitives){
    const name=doc.materials[p.material].name
    const spans=groups[name]
    if(!spans)continue
    const source=data(p.indices)
    const component=doc.accessors[p.indices].componentType
    assert([5123,5125].includes(component))
    const indexes=component===5123?new Uint16Array(source.buffer,source.byteOffset,source.length/2)
      :new Uint32Array(source.buffer,source.byteOffset,source.length/4)
    const vertices=data(p.attributes.POSITION)
    const selected=[]
    for(let i=0;i<indexes.length/3;i++)selected[i]='shell'
    for(const [start,count,id] of spans)for(let i=start;i<start+count;i++){
      assert.equal(selected[i],'shell')
      let key=id
      if(id==='mirror') {
        const x=j=>vertices.readFloatLE(indexes[3*i+j]*12)
        assert(x(0)*x(1)>0 && x(0)*x(2)>0)
        key=x(0)<0?'mirror-left':'mirror-right'
      }
      selected[i]=key
    }
    const byPart=new Map()
    for(const key of new Set(selected)){
      const mapping=new Map(),ids=[]
      for(let i=0;i<indexes.length;i++){
        if(selected[Math.floor(i/3)]!==key)continue
        const j=indexes[i]
        if(!mapping.has(j))mapping.set(j,mapping.size)
        ids.push(mapping.get(j))
      }
      const attrs={}
      for(const [name,id] of Object.entries(p.attributes)){
        const a=doc.accessors[id],input=data(id)
        const stride=input.length/a.count
        assert(Number.isInteger(stride))
        const bytes=Buffer.alloc(mapping.size*stride)
        const attr={...a,count:mapping.size}
        if(name==='POSITION'){
          attr.min=[Infinity,Infinity,Infinity]
          attr.max=attr.min.map(()=>-Infinity)
        }
        for(const [src,dst] of mapping){
          input.copy(bytes,dst*stride,src*stride,src*stride+stride)
          if(name==='POSITION')for(let c=0;c<3;c++){
            const x=input.readFloatLE(src*stride+c*4)
            attr.min[c]=Math.min(x,attr.min[c])
            attr.max[c]=Math.max(x,attr.max[c])
          }
        }
        attrs[name]={attr,bytes}
      }
      assert(mapping.size<65536)
      byPart.set(key,{attrs,indices:Buffer.from(new Uint16Array(ids).buffer)})
    }
    batches.set(p,byPart)
  }
  return batches
}

function extract(doc,bin,batches,groups,part){
  const g={asset:doc.asset,scene:0,scenes:[{nodes:[]}],nodes:[],meshes:[],buffers:[{byteLength:0}],bufferViews:[],accessors:[]}
  const chunks=[]
  function push(bytes,target){
    const view={buffer:0,byteLength:bytes.length,byteOffset:g.buffers[0].byteLength,target}
    const padding=(-bytes.length)&3
    chunks.push(bytes,Buffer.alloc(padding))
    g.buffers[0].byteLength+=bytes.length+padding
    return g.bufferViews.push(view)-1
  }
  // Copy referenced resources just once per GLB. Vela has nested node
  // transforms, shared texture samplers and more than one root.
  const keep=(table,convert)=>{
    const ids=new Map()
    return i=>{
      if(i===undefined)return
      if(!ids.has(i)){
        const record=convert(doc[table][i])
        ids.set(i,(g[table]??=[]).push(record)-1)
      }
      return ids.get(i)
    }
  }
  const viewIds=new Map()
  function ref(i){
    if(!viewIds.has(i)){
      const v=doc.bufferViews[i],start=v.byteOffset??0
      const j=push(bin.subarray(start,start+v.byteLength),v.target)
      if(v.byteStride)g.bufferViews[j].byteStride=v.byteStride
      viewIds.set(i,j)
    }
    return viewIds.get(i)
  }
  const sampler=keep('samplers',s=>s)
  const image=keep('images',a=>({...a,bufferView:ref(a.bufferView)}))
  const texture=keep('textures',a=>({...a,source:image(a.source),sampler:sampler(a.sampler)}))
  const used=new Set()
  function visit(obj){
    for(const [k,v] of Object.entries(obj))if(v && typeof v==='object'){
      if(k.endsWith('Texture'))v.index=texture(v.index)
      else visit(v)
    }
    return obj
  }
  const material=keep('materials',m=>{
    for(const k of Object.keys(m.extensions??{}))used.add(k)
    return visit(structuredClone(m))
  })
  const accessor=keep('accessors',a=>{
    assert(!a.sparse)
    return {...a,bufferView:ref(a.bufferView)}
  })
  function primitive(p,group){
    assert(!p.targets && (p.mode??4)===4)
    const batch=batches.get(p)
    if(!batch && group!==part)return
    const attributes={}
    let indices
    if(batch){
      const cut=batch.get(part)
      if(!cut)return
      for(const [name,{attr,bytes}] of Object.entries(cut.attrs)){
        attributes[name]=g.accessors.push({...attr,bufferView:push(bytes,34962)})-1
      }
      indices=g.accessors.push({type:'SCALAR',componentType:5123,count:cut.indices.length/2,bufferView:push(cut.indices,34963)})-1
    }else{
      for(const [name,i] of Object.entries(p.attributes))attributes[name]=accessor(i)
      indices=accessor(p.indices)
    }
    return {...p,attributes,indices,material:material(p.material)}
  }
  function node(i,parent){
    const {mesh,children=[],...n}=doc.nodes[i]
    const key=groups?.[n.name]??parent
    const kids=children.map(c=>node(c,key)).filter(i=>i!==undefined)
    if(kids.length)n.children=kids
    if(mesh!==undefined){
      const m=doc.meshes[mesh],primitives=m.primitives.map(p=>primitive(p,key)).filter(Boolean)
      if(primitives.length)n.mesh=g.meshes.push({...m,primitives})-1
    }
    if(n.mesh!==undefined||kids.length)return g.nodes.push(n)-1
  }
  for(const i of doc.scenes[doc.scene].nodes){
    const next=node(i,'shell')
    if(next!==undefined)g.scenes[0].nodes.push(next)
  }
  assert(g.meshes.length>0,part)
  if(used.size)g.extensionsUsed=[...used]
  const raw=Buffer.from(JSON.stringify(g)),size=raw.length+(-raw.length&3)
  const header=Buffer.alloc(20+size+8,32)
  const len=g.buffers[0].byteLength
  ;[0x46546c67,2,header.length+len,size,0x4e4f534a].forEach((v,i)=>header.writeUInt32LE(v,i*4))
  raw.copy(header,20)
  header.writeUInt32LE(len,20+size)
  header.writeUInt32LE(0x004e4942,24+size)
  return Buffer.concat([header,...chunks])
}

function count(bytes){
  const end=20+bytes.readUInt32LE(12)
  const d=JSON.parse(bytes.toString('utf8',20,end))
  return d.meshes.flatMap(m=>m.primitives).reduce((sum,p)=>sum+d.accessors[p.indices].count/3,0)
}
export function bodyAssets(only){
  const out=new Map()
  for(const [car,info] of Object.entries(groups)){
    if (only && only!==car) continue
    const buf=readFileSync(new URL('../../assets/vehicles/'+car+'.glb',import.meta.url))
    assert.equal(createHash('sha256').update(buf).digest('hex'),info.sha,'Rebuild breakaway.json with Blender')
    const end=20+buf.readUInt32LE(12),doc=JSON.parse(buf.toString('utf8',20,end)),bin=buf.subarray(end+8)
    const batches=info.ranges?sections(doc,bin,info.ranges):new Map()
    let sum=0
    for(const key of ['shell',...Object.keys(info.parts)]){
      const bytes=extract(doc,bin,batches,info.groups,key)
      sum+=count(bytes)
      out.set(file(car,key),bytes)
    }
    assert.equal(sum,count(buf),car+' lost triangles')
  }
  return out
}
