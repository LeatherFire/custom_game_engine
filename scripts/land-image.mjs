import { crc32, deflateSync } from 'node:zlib'

export function u32(n, big = false) {
  const b = Buffer.alloc(4)
  if (big) b.writeUInt32BE(n)
  else b.writeUInt32LE(n)
  return b
}
export function rgbPng(n, rgb) {
  const chunk = (id, content) => {
    const payload = Buffer.concat([Buffer.from(id), content])
    return Buffer.concat([u32(content.length, true), payload, u32(crc32(payload), true)])
  }
  const header = Buffer.concat([u32(n,true), u32(n,true), Buffer.from([8,2,0,0,0])])
  const pixels = Buffer.alloc(n*(n*3+1))
  for (let i=0; i<n; ++i) {
    const start = i*(n*3+1)
    pixels[start] = 1 // PNG Sub
    for (let j=0; j<n*3; ++j) {
      const k = i*n*3+j
      pixels[start+j+1] = rgb[k] - (j<3 ? 0 : rgb[k-3])
    }
  }
  return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),
    chunk('IHDR',header), chunk('IDAT',deflateSync(pixels,{level:9})), chunk('IEND',Buffer.alloc(0))])
}
