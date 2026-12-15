// B03 · one authored scene, one TS frame packet, two real GPU backends.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { basename, join, resolve } from 'node:path'
import { build } from 'esbuild'
import { recordDistances } from './distance-web.mjs'

const binary='target/release/examples/distance_check'
const sha=file=>createHash('sha256').update(readFileSync(file)).digest('hex')
const distances=[0,1000,10000,100000]
const save=(file,rows)=>writeFileSync(file,rows.map(row=>row.join('\t')).join('\n')+'\n')
const read=file=>readFileSync(file,'utf8').trim().split('\n').slice(1).map(line=>line.split('\t'))

async function bundle(scene) {
  const result=await build({stdin:{contents:`export { createScene } from './ts/engine'
    export {default as setup} from './game/${scene}'`,resolveDir:process.cwd()},
    bundle:true,write:false,format:'esm',platform:'node'})
  return import('data:text/javascript;base64,'+Buffer.from(result.outputFiles[0].contents).toString('base64'))
}

// A fixed world offset, independent of the camera, is applied to every
// authored point BEFORE the game's Float32 conversion. Distances are radial.
function packets({createScene,setup},d,dir,scene) {
  const valley=scene==='valley'
  const translate=([x,y,z]=[0,0,0])=>[x+.6*d,y,z-.8*d]
  const assets=new Set()
  const frames=[]
  const route=[['frame','shot','eye_x','eye_y','eye_z','focus_x','focus_y','focus_z']]
  let pose
  const tick=createScene(s=>{
    setup({...s,model(path,o={}) {
      assets.add(path==='assets/nature/valley.glb'?'assets/nature/valley/base.lum':path)
      return s.model(path,{...o,position:translate(o.position)})
    },camera(){}})
    s.onUpdate(()=>s.camera({position:translate(pose.slice(0,3)),target:translate(pose.slice(3)),fov:valley?52:54}))
  },'{}')
  function frame(value,shot=false) {
    pose=value
    const i=frames.length/2
    const packet=tick(Math.fround(1/60),Math.fround(i/60))
    const header=Buffer.alloc(8)
    header.writeUInt32LE(packet.length)
    header.writeUInt32LE(+shot,4)
    frames.push(header,Buffer.from(packet.buffer.slice(packet.byteOffset,packet.byteOffset+packet.byteLength)))
    route.push([i,+shot,...value])
  }
  const eye=(x,z)=>valley?[x,9.5,z,x,8.65,z-22]:[x,3.8,z,x,.35,z-24]
  for(let i=0;i<32;i++) frame(eye(0,30))
  for(let i=0;i<10;i++) frame(eye(.0005*i,30),[0,1,4,8,9].includes(i))
  for(let i=1;i<=8;i++) frame(eye(.0045,30+2*i/8),i>=7)
  frame(eye(.0045,32.0005),true)
  frame(eye(.0045,32.001),true)
  for(let i=1;i<=9;i++) frame(eye(.0045,32+6*i/9),i===9)
  for(let i=1;i<=30;i++) frame(eye(.0045,38-22*i/30),i>=29)
  frame(eye(.0045,15.9995),true)
  frame(eye(.0045,15.999),true)
  for(let i=1;i<=12;i++) frame(eye(.0045,16+14*i/12),i===12)
  mkdirSync(dir)
  writeFileSync(join(dir,'packets.bin'),Buffer.concat(frames))
  writeFileSync(join(dir,'assets.json'),JSON.stringify([...assets]))
  save(join(dir,'route.tsv'),route)
}

async function run(root,scene) {
  const code=await bundle(scene)
  const dirs=(scene==='valley'?distances:[0,100000]).map(d=>join(root,String(d)))
  mkdirSync(root)
  const files=[binary,'dist/luma_bg.wasm','ts/engine.ts','game/'+scene+'.ts']
  const state=()=>files.map(file=>sha(file)+'  '+file).join('\n')+'\n'
  const before=state()
  writeFileSync(join(root,'build.txt'),before)
  for(const dir of dirs) {
    packets(code,Number(basename(dir)),dir,scene)
    execFileSync(binary,['--record',dir],{stdio:'inherit'})
  }
  await recordDistances(dirs)
  assert.equal(state(),before)
  const rows=[['platform','distance_m','frame','mae','peak','gt3','gt10','gt32','temporal_mae']]
  for(const platform of ['metal','web','metal-web']) for(const dir of dirs) {
    if(dir===dirs[0] && platform!=='metal-web') continue
    const ref=platform==='metal-web'?join(dir,'metal'):join(dirs[0],platform)
    const result=execFileSync(binary,['--compare',ref,join(dir,platform==='metal-web'?'web':platform)],{encoding:'utf8'})
    for(const row of result.trim().split('\n').slice(1)) rows.push([platform,basename(dir),...row.split('\t')])
  }
  save(join(root,'comparisons.tsv'),rows)
  summarize(root,scene,true)
}

// Keep the entire table on failure. The visual threshold is intentionally
// separate from the subpixel camera projection and exact Metal depth tests.
export function summarize(root,scene,verify) {
  const rows=read(join(root,'comparisons.tsv'))
  const summary=[['platform','distance_m','shots','mean_mae','max_mae','peak','mean_temporal','max_temporal']]
  const mean=values=>(values.reduce((a,b)=>a+b,0)/values.length).toFixed(8)
  const expected=scene==='valley'?distances:[0,100000]
  for (const platform of ['metal','web','metal-web']) for (const d of expected) {
    if (!d && platform!=='metal-web') continue
    const group=rows.filter(r=>r[0]===platform && +r[1]===d)
    assert.equal(group.length,15)
    const values=i=>group.map(r=>Number(r[i]))
    const mae=values(3), motion=values(8).slice(1)
    assert(mae.every(Number.isFinite) && motion.every(Number.isFinite))
    summary.push([platform,d,group.length,mean(mae),Math.max(...mae),
      Math.max(...values(4)),mean(motion),Math.max(...motion)])
  }
  save(join(root,'summary.tsv'),summary)
  if(verify) for (const [platform,d,,,max,,,motion] of summary.slice(1)) {
    if (platform!=='metal-web') {
      assert(max<0.05 && motion<0.1,'Distance regression · '+platform+' · '+d)
    }
  }
}

if(import.meta.main) {
  assert(process.argv[2] && ['valley','ocean'].includes(process.argv[3]??'valley'))
  await run(resolve(process.argv[2]),process.argv[3]??'valley')
}
