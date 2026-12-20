// Yalnız deneyin Metal RGBA8 ve Chromium RGB8 PNG çıktıları. Renk değerleri
// ekranın 8 bit kodlarıdır. Bunları fiziksel ışık şiddeti olarak yorumlama.
import assert from 'node:assert/strict'
import {crc32,inflateSync} from 'node:zlib'

const width=768, height=512
function paeth(a,b,c) {
  const p=a+b-c, da=Math.abs(p-a), db=Math.abs(p-b), dc=Math.abs(p-c)
  return da<=db && da<=dc ? a : db<=dc ? b : c
}

export function rgb(bytes) {
  assert.equal(bytes.toString('hex',0,8),'89504e470d0a1a0a')
  assert.equal(bytes.toString('ascii',12,16),'IHDR')
  assert.equal(bytes.readUInt32BE(16),width)
  assert.equal(bytes.readUInt32BE(20),height)
  const channels=bytes[25]===6?4:3, stride=width*channels+1
  assert.deepEqual([...bytes.subarray(24,29)],[8,channels===4?6:2,0,0,0])
  const blocks=[]
  for(let i=8;i<bytes.length;) {
    const end=i+8+bytes.readUInt32BE(i)
    assert.equal(crc32(bytes.subarray(i+4,end)),bytes.readUInt32BE(end))
    if(bytes.toString('ascii',i+4,i+8)==='IDAT') blocks.push(bytes.subarray(i+8,end))
    i=end+4
  }
  const raw=inflateSync(Buffer.concat(blocks),{maxOutputLength:height*stride})
  assert.equal(raw.length,height*stride)
  const pixels=Buffer.alloc(height*width*3)
  for(let y=0, p=0;y<height;y++) {
    const filter=raw[y*stride]
    assert(filter<=4)
    for(let x=0, i=y*stride+1; x<stride-1; x++,i++) {
      const a=x>=channels?raw[i-channels]:0, b=y?raw[i-stride]:0
      const c=y && x>=channels?raw[i-stride-channels]:0
      raw[i]+=filter===0?0:filter===1?a:filter===2?b:filter===3?(a+b)>>1:paeth(a,b,c)
      if (x%channels!==3) pixels[p++]=raw[i]
    }
  }
  return pixels
}

export function difference(a,b) {
  let sum=0, peak=0, pixels=0
  for(let i=0;i<a.length;i+=3) {
    const r=Math.abs(a[i]-b[i]), g=Math.abs(a[i+1]-b[i+1]), bdiff=Math.abs(a[i+2]-b[i+2])
    sum+=r+g+bdiff
    peak=Math.max(peak,r,g,bdiff)
    if (r+g+bdiff>0) pixels++
  }
  return {mae:+(sum/a.length).toFixed(7),peak,pixels}
}

// 45° kamera, 2,6 m uzaklık. Levhanın altıda biri, ortası ve altıda beşi.
export function strip(image, v) {
  const scale=height/(2*2.6*Math.tan(Math.PI/8))
  const y=Math.round(height/2+(v-0.5)*1.7*scale)
  return [1/6,1/2,5/6].map(u=>{
    const x=Math.round(width/2+(u-0.5)*2.64*scale)
    const sum=[0,0,0]
    for(let j=y-12;j<y+12;j++) for(let i=x-12;i<x+12;i++) {
      for(let c=0;c<3;c++) sum[c]+=image[(j*width+i)*3+c]
    }
    return sum.map(s=>+(s/576).toFixed(3))
  })
}
