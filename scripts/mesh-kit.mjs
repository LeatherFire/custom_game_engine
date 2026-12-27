// Static glTF 2.0 geometry and periodic PBR maps in metres. No runtime dependencies.
import { crc32, deflateSync } from 'node:zlib'

const { min, max, floor, hypot } = Math
const mix = (a,b,t) => a + t * (b - a)
const smooth = t => t*t*(3-2*t)
const mul = (p,s) => p.map(x => x*s)
const unit = p => mul(p,1/hypot(...p))

function u32(n, big = false) {
  const b = Buffer.alloc(4)
  if (big) b.writeUInt32BE(n)
  else b.writeUInt32LE(n)
  return b
}
export function png(n, rgb) {
  const chunk = (id, content) => {
    const payload = Buffer.concat([Buffer.from(id), content])
    return Buffer.concat([u32(content.length, true), payload, u32(crc32(payload), true)])
  }
  const channels = rgb.length/(n*n)
  if(channels!==3&&channels!==4) throw Error('Expected 8-bit RGB or RGBA pixels')
  const header = Buffer.concat([u32(n,true), u32(n,true), Buffer.from([8,channels===3?2:6,0,0,0])])
  const pixels = Buffer.alloc(n*(n*channels+1))
  for (let i=0; i<n; ++i) {
    const start = i*(n*channels+1)
    pixels[start] = 1 // PNG Sub
    for (let j=0; j<n*channels; ++j) {
      const k = i*n*channels+j
      pixels[start+j+1] = rgb[k] - (j<channels ? 0 : rgb[k-channels])
    }
  }
  return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),
    chunk('IHDR',header), chunk('IDAT',deflateSync(pixels,{level:9})), chunk('IEND',Buffer.alloc(0))])
}

// Periodic value noise. Repeat identical fields in each PBR channel.
export function hash(x,y) {
  let m = Math.imul(45289+x,19349663) ^ Math.imul(1523+y,73856093)
  m = Math.imul(m^(m>>>16),0x45d9f3b)
  return ((m^(m>>>16))>>>0)/4294967296
}
export function noise(u,v,w,h=w) {
  const x = w*(u-floor(u)), y = h*(v-floor(v))
  const i = floor(x), j = floor(y), k=(i+1)%w, l=(j+1)%h
  const t = smooth(x-i)
  return mix(mix(hash(i,j),hash(k,j),t),mix(hash(i,l),hash(k,l),t),smooth(y-j))
}

export function surfaceMaps(size, strength, sample) {
  const albedo = new Uint8ClampedArray(3*size*size)
  const orm = new Uint8ClampedArray(albedo.length)
  const normal = new Uint8ClampedArray(albedo.length)
  let coat
  const height = new Float32Array(size*size)
  for (let i=0; i<height.length; ++i) {
    const x = i%size, y = floor(i/size)
    const [rgb,rough,metal,bump,occlusion=1,weight,varnish] = sample(x/size,y/size,hash(x,y))
    if (weight!==undefined) {
      coat ??= new Uint8ClampedArray(albedo.length)
      coat.set([255*weight,255*varnish,0],i*3)
    }
    albedo.set(rgb,i*3)
    orm.set(mul([occlusion,rough,metal],255),i*3)
    height[i] = bump
  }
  const at = (x,y) => height[((y+size)%size)*size + (x+size)%size]
  for (let i=0; i<height.length; ++i) {
    const x = i%size, y = floor(i/size)
    const n = unit([at(x-1,y)-at(x+1,y),at(x,y-1)-at(x,y+1),2/strength])
    normal.set(n.map(v=>127.5+127.5*v),i*3)
  }
  return {albedo, orm, normal, coat}
}

// Match the engine's indexed UV basis (src/mesh.rs). Publishing it in
// the mesh also avoids importer-specific reconstruction at pole vertices.
function tangentFrame(p,n,uv,idx) {
  const along=new Float64Array(p.length),across=new Float64Array(p.length)
  for(let j=0;j<idx.length;j+=3) {
    const a=idx[j],b=idx[j+1],c=idx[j+2]
    const u=uv[2*b]-uv[2*a],v=uv[2*b+1]-uv[2*a+1]
    const s=uv[2*c]-uv[2*a],t=uv[2*c+1]-uv[2*a+1]
    const det=u*t-s*v
    if(Math.abs(det)<=1e-12) continue
    for(let k=0;k<3;k++) {
      const x=p[3*b+k]-p[3*a+k],y=p[3*c+k]-p[3*a+k]
      const first=(t*x-v*y)/det,second=(u*y-s*x)/det
      for(let corner=j;corner<j+3;corner++) {
        along[idx[corner]*3+k]+=first
        across[idx[corner]*3+k]+=second
      }
    }
  }
  const out=[]
  for(let j=0;j<p.length;j+=3) {
    const [x,y,z]=n.slice(j,j+3)
    const d=x*along[j]+y*along[j+1]+z*along[j+2]
    let w=[along[j]-d*x,along[j+1]-d*y,along[j+2]-d*z]
    if(hypot(...w)<1e-9) w=Math.abs(z)<.94 ? [y,-x,0] : [0,z,-y]
    const [a,b,c]=unit(w)
    const sign=(y*c-z*b)*across[j]+(z*a-x*c)*across[j+1]+(x*b-y*a)*across[j+2]
    out.push(a,b,c,sign<0?-1:1)
  }
  return out
}

export function meshFile(generator, extensionsUsed) {
  const batches = []
  const doc = {
    asset: { version: '2.0', generator: generator },
    scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [] }], materials: [], textures: [], images: [],
    extensionsUsed,
    accessors: [], bufferViews: [], buffers: [],
  }
  const bytes = []
  let length = 0
  function view(data) {
    const pad = -data.length & 3
    const ref = { buffer: 0, byteOffset: length, byteLength: data.length }
    bytes.push(data, Buffer.alloc(pad))
    length += data.length + pad
    return doc.bufferViews.push(ref) - 1
  }

  const images = new Map()
  function texture(uri) {
    if (!images.has(uri)) {
      const source = doc.images.push({uri})-1
      images.set(uri, {index: doc.textures.push({source})-1})
    }
    return images.get(uri)
  }
  function embed(n, rgb) {
    const image = png(n,rgb)
    const source = doc.images.push({bufferView: view(image), mimeType: 'image/png'})-1
    return {index: doc.textures.push({source})-1}
  }

  function material(name, color, metal, rough, extensions) {
    const pbr = {baseColorFactor: [...color,1], metallicFactor: metal, roughnessFactor: rough}
    const material = doc.materials.push({name, pbrMetallicRoughness: pbr, extensions})-1
    const batch = {material, p: [], n: [], uv: [], idx: []}
    batches.push(batch)
    return batch
  }
  function mapped(name, size, strength, sample) {
    const batch = material(name,[1,1,1],1,1)
    const {albedo, orm, normal, coat} = surfaceMaps(size, strength, sample)
    const mat = doc.materials[batch.material]
    mat.pbrMetallicRoughness.baseColorTexture = embed(size,albedo)
    mat.pbrMetallicRoughness.metallicRoughnessTexture = mat.occlusionTexture = embed(size,orm)
    mat.normalTexture = embed(size,normal)
    if (coat) {
      const mask = embed(size,coat)
      mat.extensions = {KHR_materials_clearcoat: {
        clearcoatFactor:1,clearcoatRoughnessFactor:1,
        clearcoatTexture:mask,clearcoatRoughnessTexture:mask,
      }}
    }
    return batch
  }

  // Emit one indexed batch per material. Keep legacy workshop files byte-identical.
  function accessor(values,width,bounds=false) {
    // Reserve the restart index in the glTF index stream.
    const compact=width===1 && values.every(i=>i<65535)
    const data=width!==1 ? new Float32Array(values) :
      compact ? new Uint16Array(values) : new Uint32Array(values)
    if (!data.every(Number.isFinite)) throw Error('Non-finite vertex')
    const a={bufferView:view(Buffer.from(data.buffer)), componentType:width!==1?5126:compact?5123:5125,
      count:data.length/width,type:width===1?'SCALAR':'VEC'+width}
    if(bounds) {
      a.min = [Infinity,Infinity,Infinity]
      a.max = mul(a.min,-1)
      for(let i=0; i<data.length; ++i) {
        a.min[i%3]=min(a.min[i%3],data[i])
        a.max[i%3]=max(a.max[i%3],data[i])
      }
    }
    return doc.accessors.push(a)-1
  }
  function encode({explicit=false,finish}={}) {
    if (doc.buffers.length || !batches.length) throw Error('Expected a new nonempty mesh')
    for (const {material,p,n,uv,idx,tint} of batches) {
      if (!idx.length || idx.length%3 || p.length%3 || n.length!==p.length ||
          !idx.every(i=>Number.isInteger(i) && i>=0 && i<p.length/3)) throw Error('Invalid primitive')
      const attributes={POSITION:accessor(p,3,true),NORMAL:accessor(n,3)}
      if (doc.materials[material].pbrMetallicRoughness.baseColorTexture) {
        if (uv.length!==p.length/3*2) throw Error('Missing UV')
        attributes.TEXCOORD_0=accessor(uv,2)
        if(explicit&&doc.materials[material].normalTexture)
          attributes.TANGENT=accessor(tangentFrame(p,n,uv,idx),4)
      }
      if(tint){
        if(tint.length!==p.length/3*4) throw Error('Missing vertex color')
        attributes.COLOR_0=doc.accessors.push({bufferView:view(Buffer.from(tint)),componentType:5121,
          normalized:true,count:p.length/3,type:'VEC4'})-1
      }
      doc.meshes[0].primitives.push({material,attributes,indices:accessor(idx,1)})
    }
    if(explicit) for(const a of doc.accessors)
      doc.bufferViews[a.bufferView].target=a.type==='SCALAR'?34963:34962
    finish?.({doc,view,batches,texture})
    if (!doc.images.length) {
      delete doc.images
      delete doc.textures
    }
    doc.buffers.push({byteLength:length})
    const json=Buffer.from(JSON.stringify(doc))
    const text=Buffer.concat([json,Buffer.alloc(-json.length&3,32)])
    const glb=Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+length+text.length),
      u32(text.length),Buffer.from('JSON'),text,u32(length),Buffer.from('BIN\0'),...bytes])
    return glb
  }
  return {doc, batches, material, mapped, texture, encode}
}
