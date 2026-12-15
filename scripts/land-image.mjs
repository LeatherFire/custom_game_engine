import { crc32, deflateSync } from 'node:zlib'

export function u32(n, big = false) {
  const b = Buffer.alloc(4)
  if (big) b.writeUInt32BE(n)
  else b.writeUInt32LE(n)
  return b
}
export const rgbPng = (n,data) => png(n,data,3)
export const rgbaPng = (n,data) => png(n,data,4)
function png(n, rgb, channels) {
  if(rgb.length!==n*n*channels) throw Error('Invalid PNG pixel data')
  const chunk = (id, content) => {
    const payload = Buffer.concat([Buffer.from(id), content])
    return Buffer.concat([u32(content.length, true), payload, u32(crc32(payload), true)])
  }
  const header = Buffer.concat([u32(n,true), u32(n,true), Buffer.from([8,channels===3 ? 2 : 6,0,0,0])])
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

// Small procedural props. Positions are already in glTF coordinates.
// One node, one material per primitive, no texture atlas or external files.
export function coloredMesh(name, parts) {
  const blocks=[], bufferViews=[], accessors=[], materials=[], images=[], textures=[]
  let offset=0
  function view(data) {
    const bytes=Buffer.from(data.buffer,data.byteOffset,data.byteLength)
    const bufferView=bufferViews.push({buffer:0,byteOffset:offset,byteLength:bytes.length})-1
    const pad=-bytes.length & 3
    blocks.push(bytes,Buffer.alloc(pad))
    offset+=bytes.length+pad
    return bufferView
  }
  function entry(data,n,componentType,extra={}) {
    const bufferView=view(data)
    return accessors.push({bufferView,componentType,count:data.length/n,
      type:n===1?'SCALAR':'VEC'+n,...extra})-1
  }
  const primitives=parts.map(({positions,normals,colors,indices,material,uvs,image})=>{
    const points=Float32Array.from(positions)
    const n=points.length/3
    if(!Number.isInteger(n) || !n || !points.every(Number.isFinite) ||
      normals.length!==n*3 || !normals.every(Number.isFinite) || colors.length!==n*4 ||
      !colors.every(Number.isFinite) || !indices.length || indices.length%3 ||
      !indices.every(i=>Number.isInteger(i) && i>=0 && i<n)) throw Error('Invalid mesh '+name)
    const min=[Infinity,Infinity,Infinity],max=[-Infinity,-Infinity,-Infinity]
    points.forEach((v,i)=>{
      min[i%3]=Math.min(min[i%3],v)
      max[i%3]=Math.max(max[i%3],v)
    })
    const attributes={POSITION:entry(points,3,5126,{min,max}),
      NORMAL:entry(Float32Array.from(normals),3,5126),
      COLOR_0:entry(Uint8ClampedArray.from(colors),4,5121,{normalized:true})}
    if(image) {
      if(uvs?.length!==n*2 || !uvs.every(Number.isFinite)) throw Error('Invalid UVs '+name)
      attributes.TEXCOORD_0=entry(Float32Array.from(uvs),2,5126)
      const source=images.push({bufferView:view(image),mimeType:'image/png'})-1
      const index=textures.push({source})-1
      material={...material,pbrMetallicRoughness:{...material.pbrMetallicRoughness,baseColorTexture:{index}}}
    }
    return {attributes,indices:entry(Uint32Array.from(indices),1,5125),material:materials.push(material)-1}
  })
  const doc={asset:{version:'2.0',generator:'Luma'},scene:0,scenes:[{nodes:[0]}],
    nodes:[{mesh:0,name}],meshes:[{primitives}],materials,accessors,bufferViews,buffers:[{byteLength:offset}]}
  if(images.length) Object.assign(doc,{images,textures})
  const json=Buffer.from(JSON.stringify(doc))
  const text=Buffer.concat([json,Buffer.alloc(-json.length & 3,32)])
  return Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+text.length+offset),
    u32(text.length),Buffer.from('JSON'),text,u32(offset),Buffer.from('BIN\0'),...blocks])
}
