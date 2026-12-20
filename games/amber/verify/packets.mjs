import {build} from 'esbuild'
import {writeFileSync,mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
const dir=process.argv[2]
if(!dir) throw Error('Deney klasörü gerekli')
mkdirSync(dir,{recursive:true})
const {outputFiles:[file]}=await build({entryPoints:[fileURLToPath(new URL('reference.ts',import.meta.url))],bundle:true,write:false,format:'esm'})
writeFileSync(join(dir,'reference.js'),file.contents)
const {start}=await import('data:text/javascript;base64,'+Buffer.from(file.contents).toString('base64'))
for(const distance of [0,100000]){
  const tick=start(distance), pack=[],dt=Math.fround(1/60)
  for(let i=0;i<32;i++){
    const values=tick(dt,i*dt,0,0,0,0,8)
    const b=Buffer.alloc(4+values.length*4)
    b.writeUInt32LE(values.length)
    values.forEach((x,j)=>b.writeFloatLE(x,4+j*4))
    pack.push(b)
  }
  writeFileSync(join(dir,distance+'.bin'),Buffer.concat(pack))
}
// Aynı TS kaynağını sistem JavaScriptCore'unda da çalıştır. Motorun dist/ klasörüne dokunma.
const jsc = join(dir,'jsc','dist')
mkdirSync(jsc,{recursive:true})
await build({
  entryPoints:[fileURLToPath(new URL('reference.ts',import.meta.url))],
  bundle:true, format:'iife', platform:'neutral', globalName:'__amber',
  footer:{js:'((state, slot) => __amber.start(slot === 0 ? 0 : 100000));'},
  outfile:join(jsc,'game.js')
})
