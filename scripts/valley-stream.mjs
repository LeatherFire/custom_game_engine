// B02. Bake a small, always available height field plus original surface
// samples. Nothing in the runtime needs to open the source GLB in this mode.
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { u32 } from './land-image.mjs'
import { tileCells, xs, zs } from '../game/valley-field.ts'

const width = 513, step = 64, side = step+1
const folder = 'assets/nature/valley'
function checksum(data) {
  let h = 2166136261
  for (const n of data) h = Math.imul(h^n,16777619)
  return h >>> 0
}

export function packValley(bytes, write) {
  const n = bytes.readUInt32LE(12)
  const doc = JSON.parse(bytes.subarray(20,20+n))
  const bin = bytes.subarray(28+n)
  const read = i => {
    const {byteOffset:offset,byteLength:length} = doc.bufferViews[i]
    return bin.subarray(offset,offset+length)
  }
  assert.equal(tileCells*2,step)
  assert.equal(xs.length,width)
  assert.equal(zs.length,width)
  assert.equal(doc.nodes[0].extensions.LUMA_terrain.trianglesPerTile,2048)
  const prim=doc.meshes[0].primitives[0]
  assert.deepEqual(prim.attributes,{POSITION:0,NORMAL:1,TANGENT:2,TEXCOORD_0:3,COLOR_0:4})
  assert.equal(prim.indices,5)
  assert.deepEqual(read(5),Buffer.from(indices().buffer))
  const [positions,normals,tangents,uv,colors]=[0,1,2,3,4].map(read)
  // Preserve the source PBR images, material and lake marker in a small GLB.
  // Its valid triangle is replaced with the grid before any GPU upload.
  const blocks = [0,1,2,3,4,5,6,7].map(i=>read(i))
  for (let i=0;i<5;i++) {
    doc.accessors[i].count=3
    const stride=[12,12,16,8,4][i]
    blocks[i]=Buffer.concat([0,width,1].map(j=>blocks[i].subarray(j*stride,(j+1)*stride)))
  }
  doc.accessors[5].count=3
  blocks[5]=Buffer.concat([u32(0),u32(1),u32(2)])
  for (const kind of ['min','max']) doc.accessors[0][kind]=[0,4,8].map(off=>
    Math[kind](...[0,12,24].map(i=>blocks[0].readFloatLE(i+off))))
  doc.nodes[0].extensions.LUMA_terrain.trianglesPerTile=1
  let length=0
  const packed=blocks.map((chunk,i)=>{
    const entry=doc.bufferViews[i]
    entry.byteOffset=length
    entry.byteLength=chunk.length
    const data=Buffer.concat([chunk,Buffer.alloc(-chunk.length&3)])
    length+=data.length
    return data
  })
  doc.buffers[0].byteLength=length
  const json=Buffer.from(JSON.stringify(doc))
  const text=Buffer.concat([json,Buffer.alloc(-json.length&3,32)])
  const glb=Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+text.length+length),
    u32(text.length),Buffer.from('JSON'),text,u32(length),Buffer.from('BIN\0'),...packed])

  const grid=Buffer.alloc(width*width*12)
  const seams=[]
  for (let j=0;j<width;j++) for(let i=0;i<width;i++) {
    const k=j*width+i, offset=k*12
    assert.equal(positions.readFloatLE(offset),xs[i])
    assert.equal(positions.readFloatLE(offset+8),zs[j])
    positions.copy(grid,offset,offset+4,offset+8)
    colors.copy(grid,offset+4,k*4,k*4+4)
    for (const [c,d] of [[0,.53*xs[i]],[1,.57*zs[j]]]) {
      const sample = uv.readFloatLE(k*8+c*4)
      grid.writeInt16LE(Math.round((sample-d)*8192),offset+8+c*2)
    }
    if (i%step===0 || j%step===0) seams.push(uv.subarray(k*8,k*8+8))
  }
  const hashes=[]
  for (let id=0;id<64;id++) {
    const payload=Buffer.alloc(side*side*32)
    for(let j=0;j<side;j++) for (let i=0;i<side;i++) {
      const k=((id>>3)*step+j)*width+(id%8)*step+i, o=32*(j*side+i)
      assert.equal(tangents.readFloatLE(k*16+8),0)
      assert.equal(tangents.readFloatLE(k*16+12),-1)
      uv.copy(payload,o,k*8,k*8+8)
      colors.copy(payload,o+8,k*4,k*4+4)
      normals.copy(payload,o+12,k*12,k*12+12)
      tangents.copy(payload,o+24,k*16,k*16+8)
    }
    const page=Buffer.concat([Buffer.from('LR01'),u32(id),payload])
    hashes.push(u32(checksum(page)))
    write(String(id).padStart(2,'0')+'.lum',page)
  }
  const data=Buffer.concat([...hashes,Buffer.from(new Float32Array([...xs,...zs]).buffer),
    grid,...seams,glb])
  write('base.lum',Buffer.concat([Buffer.from('LV01'),u32(checksum(data)),data]))
}

export function indices() {
  const stride=xs.length
  const result=new Uint32Array((xs.length-1)*(zs.length-1)*6)
  let cursor=0
  for (let j=0;j<zs.length-1;j+=tileCells) for(let i=0;i<stride-1;i+=tileCells) {
    for(let v=j;v<j+tileCells;v++) for(let u=i;u<i+tileCells;u++) {
      const a=v*stride+u,c=a+stride
      result.set([a,c,a+1,a+1,c,c+1],cursor)
      cursor+=6
    }
  }
  return result
}

export function writeValley(source,check=false) {
  if (!check) mkdirSync(folder,{recursive:true})
  let total=0
  packValley(source,(name,bytes)=>{
    if(check) assert(bytes.equals(readFileSync(join(folder,name))),name+' eskimiş')
    else writeFileSync(join(folder,name),bytes)
    total+=bytes.length
    if(name==='base.lum') console.log('base_bytes',bytes.length,'all_bytes',total)
  })
}

if(import.meta.main) writeValley(readFileSync(folder+'.glb'),process.argv.includes('--check'))
