// Yeniden üretilebilir vitrin kareleri. Yalnız bu iki tanıtım çekiminde oyun arayüzü kurulmaz.
import {execFileSync} from 'node:child_process'
import {mkdtempSync,mkdirSync,realpathSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {runInNewContext} from 'node:vm'
import {compile} from '../diagnostics/compile.mjs'
import {create,engine} from '../projects/project.mjs'
import {trail} from '../trail/create.mjs'

const root=realpathSync(mkdtempSync(join(tmpdir(),'luma-gallery-')))
console.log(root)
const target=JSON.parse(execFileSync('cargo',['metadata','--locked','--no-deps','--format-version=1'],{cwd:engine})).target_directory
execFileSync('cargo',['build','--locked','--release','--example','distance_check'],{cwd:engine,stdio:'inherit'})

async function render(dir,shot,walk) {
  const data=await compile(dir,'src/main.ts',{production:true})
  if (data.issues.length) throw Error(JSON.stringify(data.issues))
  const tick=runInNewContext(data.source)('{}',0)
  const frames=[]
  for(let i=0;i<=shot.at(-1);i++) {
    const packet=tick(1/60,i/60,0,0,0,0,walk && i>30?1:0)
    const header=Buffer.alloc(8)
    header.writeUInt32LE(packet.length)
    header.writeUInt32LE(Number(shot.includes(i)),4)
    frames.push(header,Buffer.from(new Uint8Array(packet.buffer,packet.byteOffset,packet.byteLength)))
  }
  writeFileSync(join(dir,'packets.bin'),Buffer.concat(frames))
  execFileSync(join(target,'release/examples/distance_check'),['--record',dir],{cwd:dir,stdio:'inherit'})
}
const coast=trail(join(root,'shore'))
writeFileSync(join(coast,'src/main.ts'),`import type {Scene} from 'luma'
import {shore,starts} from './shore'
export default function cover(scene: Scene) {
  scene.character({position: starts[0]})
  shore(scene)
}
`)
await render(coast,[30,114,230,305,358],true)
const first=create(join(root,'first'),'ts','First Light')
await render(first.root,[48],false)
const icons=join(root,'icons')
mkdirSync(icons)
execFileSync('swift',[join(engine,'scripts/icon.swift'),icons])
console.log('Kareleri seçmeden önce inceleyin. docs/images/ içindeki JPEG dosyaları için sips -s format jpeg -s formatOptions 91 kullanın.')
