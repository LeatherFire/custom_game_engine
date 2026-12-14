// Standalone local comparison. Only the two Three.js baselines and the
// current Luma capture are embedded. No UE5 image is bundled.
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const output = new URL('../output/',import.meta.url)
const read = name => readFileSync(new URL(name,output))
const names = ['metal.png','playwright/three.png','playwright/three-lit.png']
const bytes = {}
for (const name of names) {
  const png = read(name)
  if (png.subarray(0,8).toString('hex') !== '89504e470d0a1a0a' ||
      png.readUInt32BE(16)!==1920 || png.readUInt32BE(20)!==1080) {
    throw Error('1920 × 1080 PNG bekleniyor. Git LFS dosyalarını kontrol edin. ' + name)
  }
  bytes[name]=png.toString('base64')
}
const source=read('compare.html').toString()
const marker='<script src="alignment.js"></script>'
if (source.split(marker).length !== 2) throw Error('Galeri şablonu değişti.')
const offline=`<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src blob: data:; base-uri 'none'; form-action 'none'">`
const embedded=`<script>
${read('alignment.js')}
globalThis.lumaStills=Object.fromEntries(Object.entries(${JSON.stringify(bytes)}).map(([name,png])=>{
  const image=Uint8Array.from(atob(png),c=>c.charCodeAt(0))
  return [name,URL.createObjectURL(new Blob([image],{type:'image/png'}))]
}))
</script>`
const html=source.replace(marker,()=>embedded).replace('<meta charset="utf-8">',m=>m+'\n'+offline)
const destination=new URL('Luma-UE5.html',output)
writeFileSync(destination,html)
console.log('Çevrimdışı karşılaştırma ·',fileURLToPath(destination))
