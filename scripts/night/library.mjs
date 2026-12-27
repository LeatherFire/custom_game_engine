// Build once from the checked CC0 inputs. Only the finished meshes and
// textures are part of the game. Never execute third-party import scripts.
import {Vector3, Quaternion} from 'three'
import {meshFile} from '../mesh-kit.mjs'
import {record} from '../bake/atlas.mjs'
import {props,propAtlas} from './collection.mjs'
import {decode,jpeg,source} from './scan-codec.mjs'
import {clamp,hash} from './craft.mjs'
import {paper} from './ink.mjs'

function chart(m,rect) {
  const {size,gutter}=propAtlas,[x,y,side]=rect
  m.chartUV=Uint16Array.from(m.uv,(v,i)=>{
    if(v<-.001||v>1.001)throw Error('UV outside a reserved tile')
    const pos=(i%2?y:x)+gutter+.5+clamp(v)*(side-2*gutter-1)
    return Math.round(65535*pos/size)
  })
}

// Draw only on the open page of the book. Preserve the scan's paper
// fibres, toning, pen marks, rings and normal map beneath the new ink.
function stationLog(rgb,n) {
  const p=paper(n,'ffffff')
  const ink='343c4b',red='994333'
  const x=Math.round(n*.064),y=Math.round(n*.433)
  p.type('WATCH / 16',x,y,2.091,ink)
  p.line(x,y+17,x+137,y+17,1.4,red)
  for(let j=0;j<10;j++) {
    const top=y+43+18*j
    p.line(x,top,x+134,top,.65,'b2bfd2')
    if(j===3||j===7)continue
    for(let i=0;i<6;i++) {
      const from=x+23*i,w=8+hash(i,j)*11
      const at=k=>top-4+1.37*Math.cos(k*1.267+j*5)+1.76*Math.sin(2.933*k-i)
      for(let k=from;k<from+w;k+=.71) {
        const a=at(k),b=at(k+.71)
        p.line(k+(top-a)*.58,a,k+.71+(top-b)*.58,b,.916,j===4?red:ink,.89)
      }
    }
  }
  p.circle(x+49,y+113,13.47,1,red,.904)
  p.type('23:48',x+84,y+222,1.57,red)
  for(let j=0;j<rgb.length;j++)rgb[j]=Math.round(rgb[j]*(p.data[j]/255))
}

function recolor(input,n,kind) {
  const data=decode(input,n)
  for(let i=0;i<data.length;i+=3) {
    const r=data[i],g=data[i+1],b=data[i+2]
    const y=r*.27+g*.64+b*.09
    let c=[r,g,b]
    if(kind==='seat') {
      // Cool charcoal leather and stained veneer, preserve bare metal.
      const t=clamp((r-b-3)/13)
      const grey=.88*y+5
      const shade=y<77?y*.812+9:y*.645+21.9
      c=[grey,grey,grey].map((v,k)=>v*(1-t)+shade*[1,.944,1.065][k]*t)
    } else if(kind==='cover') {
      const d=.277*y+64,border=.358*y+22
      c=[d,border+14,d*.776]
    } else if(kind==='tuner')c=[.96*r,1.014*g,1.22*b]
    for(let j=0;j<3;j++)data[i+j]=Math.round(255*clamp(c[j]/255))
  }
  if(kind==='book')stationLog(data,n)
  return jpeg(n,data)
}

function piece(name,{id,nodes,rect,kind,size,material=0,offset},write,placement,range) {
  const read=file=>source(id,id+'/'+file)
  const d=JSON.parse(read('base.gltf')),blob=read(d.buffers[0].uri)
  const attr=index=>{
    const a=d.accessors[index],v=d.bufferViews[a.bufferView]
    const type={5123:Uint16Array,5125:Uint32Array,5126:Float32Array}[a.componentType]
    if(v.byteStride||v.buffer||a.normalized||!type)throw Error('Unsupported vertex format')
    return new type(blob.buffer,blob.byteOffset+(v.byteOffset??0)+(a.byteOffset??0),a.count*({VEC3:3,VEC2:2,SCALAR:1}[a.type]))
  }
  const mesh=meshFile(name)
  const m=mesh.material(name,[1,1,1],kind==='cover'?0:1,kind==='seat'?.913:1)
  const mat=mesh.doc.materials[0],pbr=mat.pbrMetallicRoughness
  function map(key,index) {
    const path='maps/'+name+'-'+key+'.jpg'
    const data=read(d.images[d.textures[index].source].uri)
    write(path,key==='albedo'?recolor(data,size,kind):size===1024?data:jpeg(size,decode(data,size)))
    return mesh.texture(path)
  }
  const sourceMat=d.materials[material]
  if(sourceMat.pbrMetallicRoughness.metallicFactor===0)pbr.metallicFactor=0
  pbr.baseColorTexture=map('albedo',sourceMat.pbrMetallicRoughness.baseColorTexture.index)
  pbr.metallicRoughnessTexture=mat.occlusionTexture=map('orm',sourceMat.pbrMetallicRoughness.metallicRoughnessTexture.index)
  mat.normalTexture=map('normal',sourceMat.normalTexture.index)
  mat.doubleSided=true
  for(const node of nodes) {
    const {mesh:index,rotation,translation,scale,children}=d.nodes[node]
    if(scale||children||d.meshes[index].primitives.length!==1)throw Error('Expected flat, rigid primitives')
    const p=d.meshes[index].primitives[0]
    if(p.material!==material)throw Error('Expected one material')
    const q=rotation?new Quaternion(...rotation).normalize():new Quaternion()
    const t=translation?new Vector3(...translation):new Vector3()
    if(offset)t.add(new Vector3(...offset))
    const points=attr(p.attributes.POSITION),normals=attr(p.attributes.NORMAL)
    const base=m.p.length/3
    const v=new Vector3()
    for(let i=0;i<points.length;i+=3) {
      v.fromArray(points,i).applyQuaternion(q).add(t)
      m.p.push(v.x,v.y,v.z)
      v.fromArray(normals,i).applyQuaternion(q).normalize()
      m.n.push(v.x,v.y,v.z)
    }
    for(const u of attr(p.attributes.TEXCOORD_0))m.uv.push(u)
    for(const j of attr(p.indices))m.idx.push(base+j)
  }
  let floor=Infinity
  for(let i=1;i<m.p.length;i+=3)floor=Math.min(floor,m.p[i])
  for(let i=1;i<m.p.length;i+=3)m.p[i]-=floor
  if(rect)chart(m,rect)
  const finish=rect?ctx=>record(ctx,'maps/props-light.png',placement,range):undefined
  write(name+'.glb',mesh.encode({explicit:true,finish}))
}

export function buildLibrary(write,objects,range){
  for(const [name,info] of Object.entries(props)){
    const items=objects.filter(o=>o.id===name)
    if(items.length!==1)throw Error('Expected an anchor for '+name)
    piece(name,info,write,items[0].matrix,range)
  }
}
