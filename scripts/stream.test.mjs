// B02 · Dağıtılan ikili dosyaları GLB'deki özgün örneklerle karşılaştır.
// Araziyi yükseklik işlevinden yeniden üretmek bu sınamanın dışında.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import test from 'node:test'
import {packValley} from './valley-stream.mjs'

const width=513, cells=64, side=cells+1, across=8
const load=name=>readFileSync(new URL('../assets/nature/'+name,import.meta.url))
const pageName=id=>String(id).padStart(2,'0')+'.lum'
const source=load('valley.glb'), base=load('valley/base.lum')
const axes=8+across*across*4, grid=axes+width*8, seams=grid+width*width*12

function glb(bytes) {
  assert.equal(bytes.toString('ascii',0,4),'glTF')
  assert.equal(bytes.readUInt32LE(8),bytes.length)
  const end=20+bytes.readUInt32LE(12)
  const doc=JSON.parse(bytes.subarray(20,end))
  const bin=bytes.subarray(end+8)
  function view(index) {
    const {byteOffset=0,byteLength}=doc.bufferViews[index]
    return bin.subarray(byteOffset,byteOffset+byteLength)
  }
  const attribute=name=>{
    const id=doc.meshes[0].primitives[0].attributes[name]
    const a=doc.accessors[id]
    assert.equal(a.count,width*width)
    return view(a.bufferView).subarray(a.byteOffset??0)
  }
  return {doc,attribute,images:doc.images.map(image=>view(image.bufferView))}
}
const original=glb(source)
const positions=original.attribute('POSITION'), uv=original.attribute('TEXCOORD_0')
const colors=original.attribute('COLOR_0')

test('vadi tabanı ve 64 bölge özgün GLB ile güncel',()=>{
  const missing=new Set(['base.lum',...Array.from({length:64},(_,i)=>pageName(i))])
  packValley(source,(name,bytes)=>{
    assert(missing.delete(name),name)
    assert(bytes.equals(name==='base.lum' ? base : load('valley/'+name)),name+' eskimiş')
  })
  assert.equal(missing.size,0)
})

test('513 × 513 taban konumları ve renkleri korur, UV hatası yarım adımla sınırlıdır',t=>{
  assert.equal(base.toString('ascii',0,4),'LV01')
  let offset=seams, quantization=0, reconstructed=0
  for(let z=0;z<width;z++) for(let x=0;x<width;x++) {
    const k=z*width+x, p=grid+12*k
    const a=base.readFloatLE(axes+4*x), b=base.readFloatLE(axes+4*(width+z))
    assert.equal(a,positions.readFloatLE(12*k))
    assert.equal(base.readUInt32LE(p),positions.readUInt32LE(12*k+4))
    assert.equal(b,positions.readFloatLE(12*k+8))
    assert.equal(base.readUInt32LE(p+4),colors.readUInt32LE(4*k))
    const shared=x%cells===0 || z%cells===0
    for(let c=0;c<2;c++) {
      const expected=uv.readFloatLE(8*k+4*c)
      const value=(c===0 ? 0.53*a : 0.57*b)+base.readInt16LE(p+8+2*c)/8192
      quantization=Math.max(quantization,Math.abs(value-expected))
      if(shared) {
        assert.equal(base.readFloatLE(offset),expected)
        offset+=4
      } else {
        assert(Math.abs(value)<256)
        reconstructed=Math.max(reconstructed,Math.abs(Math.fround(value)-expected))
      }
    }
  }
  // |UV| < 256, dolayısıyla f64 → f32 dönüşümü en çok 2⁻¹⁷ ekler.
  assert(quantization<=0.5/8192)
  assert(reconstructed<=0.5/8192+2**-17)
  assert.equal((offset-seams)/8,9153)
  const embedded=glb(base.subarray(offset))
  assert.deepEqual(embedded.doc.nodes[1],original.doc.nodes[1])
  assert.deepEqual(embedded.doc.materials,original.doc.materials)
  assert.deepEqual(embedded.doc.textures,original.doc.textures)
  assert.equal(embedded.images.length,original.images.length)
  embedded.images.forEach((image,i)=>assert(image.equals(original.images[i])))
  t.diagnostic('En büyük UV farkı · f64 '+quantization+' · f32 '+reconstructed)
})

test('65 × 65 sayfalarda UV, renk, normal ve teğet ile ortak kenarlar birebir aynı',t=>{
  const normals=original.attribute('NORMAL'), tangents=original.attribute('TANGENT')
  const visits=new Uint8Array(width*width)
  // Her sütunun son sayfası üst komşuyu doğrulamak için yeterli.
  const row=[]
  for(let id=0;id<across*across;id++) {
    const page=load('valley/'+pageName(id)), col=id%across, line=Math.floor(id/across)
    assert.equal(page.toString('ascii',0,4),'LR01')
    assert.equal(page.readUInt32LE(4),id)
    assert.equal(page.length,8+32*side*side)
    for(let j=0;j<side;j++) for(let i=0;i<side;i++) {
      const k=(line*cells+j)*width+col*cells+i, p=8+32*(j*side+i)
      visits[k]++
      for(let c=0;c<8;c+=4) {
        assert.equal(page.readUInt32LE(p+c),uv.readUInt32LE(8*k+c))
        assert.equal(page.readUInt32LE(p+24+c),tangents.readUInt32LE(16*k+c))
      }
      assert.equal(tangents.readFloatLE(16*k+8),0)
      assert.equal(tangents.readFloatLE(16*k+12),-1)
      assert.equal(page.readUInt32LE(p+8),colors.readUInt32LE(4*k))
      for(let c=0;c<12;c+=4)
        assert.equal(page.readUInt32LE(p+12+c),normals.readUInt32LE(12*k+c))
      if(i===0 && col>0) {
        const left=p+32*cells
        assert(page.subarray(p,p+32).equals(row[col-1].subarray(left,left+32)))
      }
      if(j===0 && line>0) {
        const top=p+32*cells*side
        assert(page.subarray(p,p+32).equals(row[col].subarray(top,top+32)))
      }
    }
    row[col]=page
  }
  const counts=[0,0,0,0,0]
  for(const n of visits) counts[n]++
  assert.deepEqual(counts,[0,256036,7084,0,49])
  t.diagnostic('İki sayfada ortak '+counts[2]+' kenar noktası · dört sayfada ortak '+counts[4]+' köşe')
})
