// Strip the parked running gear from the licensed, unbranded Car Concept.
// The untouched source car remains available for the U03 regression.
import {readFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import assert from 'node:assert/strict'

const input=readFileSync(new URL('../../assets/car/concept.glb',import.meta.url))
assert.equal(createHash('sha256').update(input).digest('hex'),'feca23e7e22de71aeb407150b0c8b2e2a89b1e4f6bbf260ec691fa6356232d6d')
const end=20+input.readUInt32LE(12)
const source=JSON.parse(input.toString('utf8',20,end))
const bin=input.subarray(end+8)
function pack(doc,bytes){
  const raw=Buffer.from(JSON.stringify(doc))
  const json=Buffer.concat([raw,Buffer.alloc(-raw.length&3,32)])
  const header=Buffer.alloc(20),binary=Buffer.alloc(8)
  ;[0x46546c67,2,28+json.length+bytes.length,json.length,0x4e4f534a].forEach((x,i)=>header.writeUInt32LE(x,4*i))
  binary.writeUInt32LE(bytes.length)
  binary.writeUInt32LE(0x004e4942,4)
  return Buffer.concat([header,json,binary,bytes])
}

export function coupe(){
  assert.equal(source.nodes[90].name,'WheelRearL')
  const root={name:'Vela GT',rotation:[0,1,0,0],translation:[0,-.62,0]}
  const g={asset:{...source.asset,generator:'Luma · R03 · Vela GT',
      copyright:source.asset.copyright+' Materials, aero kit and running gear adapted by Luma.'},
    scene:0,scenes:[{nodes:[0]}],nodes:[root],buffers:[{byteLength:0}],extensionsUsed:source.extensionsUsed}
  const chunks=[],maps={}
  function copy(key,transform=x=>x){
    const map=maps[key]=new Map(),out=[]
    return i=>{
      if(i==null)return
      if(!map.has(i)){
        g[key]=out
        map.set(i,out.push(null)-1)
        out[map.get(i)]=transform(structuredClone(source[key][i]),i)
      }
      return map.get(i)
    }
  }
  const view=copy('bufferViews',a=>{
    const from=a.byteOffset??0
    chunks.push(bin.subarray(from,from+a.byteLength),Buffer.alloc(-a.byteLength&3))
    a.byteOffset=g.buffers[0].byteLength
    g.buffers[0].byteLength+=a.byteLength+(-a.byteLength&3)
    return a
  })
  const acc=copy('accessors',a=>{
    assert(!a.sparse)
    return {...a,bufferView:view(a.bufferView)}
  })
  const image=copy('images',a=>({...a,bufferView:view(a.bufferView)}))
  // Match Luma's trilinear filtering on the paint's fine flake normal.
  const sampler=copy('samplers',a=>({...a,magFilter:9729,minFilter:9987}))
  const tex=copy('textures',a=>({...a,source:image(a.source),sampler:sampler(a.sampler)}))
  function mapsIn(a){
    for(const [k,v] of Object.entries(a))if(v && typeof v==='object'){
      if(k.endsWith('Texture'))v.index=tex(v.index)
      else mapsIn(v)
    }
    return a
  }
  const mat=copy('materials',m=>{
    const pbr=m.pbrMetallicRoughness
    if(m.name==='Paint 1 Carmine'){
      pbr.metallicFactor=.574
      pbr.roughnessFactor=.243
      m.normalTexture.scale=.031
      m.extensions.KHR_materials_clearcoat={clearcoatFactor:.92,clearcoatRoughnessFactor:.147}
    }
    if(m.name==='Glass'){
      pbr.metallicFactor=.74
      pbr.baseColorFactor=[.017,.022,.028,.702]
    }
    if(m.name==='Brakelight')m.emissiveFactor=[.61,.005,.002]
    if(m.name==='Signallight')m.emissiveFactor=[.21,.027,.003]
    return mapsIn(m)
  })
  const mesh=copy('meshes',a=>{
    for(const p of a.primitives){
      assert(!p.targets)
      p.indices=acc(p.indices)
      p.material=mat(p.material)
      for(const k of Object.keys(p.attributes))p.attributes[k]=acc(p.attributes[k])
    }
    return a
  })
  function addNode(i){
    const a=structuredClone(source.nodes[i])
    const index=g.nodes.push(a)-1
    a.mesh=mesh(a.mesh)
    if(a.children)a.children=a.children.filter(n=>![80,85,90,95].includes(n) && source.nodes[n].name!=='Axles').map(addNode)
    return index
  }
  root.children=[addNode(0)]
  return pack(g,Buffer.concat(chunks))
}

export function dress(base,addon){
  function read(bytes){
    const end=20+bytes.readUInt32LE(12)
    return [JSON.parse(bytes.toString('utf8',20,end)),bytes.subarray(end+8)]
  }
  const [car,a]=read(base),[kit,b]=read(addon)
  const offsets={}
  for(const k of ['bufferViews','accessors','images','textures','materials','meshes']){
    offsets[k]=car[k]?.length??0
    car[k]??=[]
  }
  for(const v of kit.bufferViews)car.bufferViews.push({...v,byteOffset:v.byteOffset+a.length})
  for(const v of kit.accessors)car.accessors.push({...v,bufferView:v.bufferView+offsets.bufferViews})
  for(const v of kit.images)car.images.push({...v,bufferView:v.bufferView+offsets.bufferViews})
  for(const v of kit.textures)car.textures.push({...v,source:v.source+offsets.images})
  for(const m of kit.materials){
    for(const t of [m.normalTexture,m.pbrMetallicRoughness.baseColorTexture])if(t)t.index+=offsets.textures
    car.materials.push(m)
  }
  for(const mesh of kit.meshes){
    for(const p of mesh.primitives){
      p.indices+=offsets.accessors
      p.material+=offsets.materials
      for(const k of Object.keys(p.attributes))p.attributes[k]+=offsets.accessors
    }
    car.meshes.push(mesh)
  }
  car.scenes[0].nodes.push(car.nodes.length)
  car.nodes.push({mesh:offsets.meshes,name:'Vela · aero',translation:[0,-.62,0]})
  car.extensionsUsed=[...new Set([...car.extensionsUsed,...kit.extensionsUsed])]
  car.buffers[0].byteLength=a.length+b.length
  return pack(car,Buffer.concat([a,b]))
}
