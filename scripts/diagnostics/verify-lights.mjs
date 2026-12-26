// L08 · İki hedefte aynı komutları çalıştırıp doğrudan PNG piksellerini ölç.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {prepare} from './hosts.mjs'
import {session} from './session.mjs'
import {sha} from './compile.mjs'
import {rustLights} from './rust-lights.mjs'

const platforms=['metal','web']
const cases=['dark','lit','far','swapped','removed','limit','points','narrow','wide']
function source(name) {
  if(['narrow','wide','points'].includes(name))return `import type {Scene} from '../ts/engine'
export default function start(s:Scene) {
  s.camera({position:[0,2,7],target:[0,2,0],fov:43})
  s.sun({direction:[0,-1,0],intensity:0})
  s.box({position:[0,2,-.1],size:[12,6,.2],color:'#e0e0e0',roughness:.65})
  s.ground({color:'#aaaaaa'})
  for(const x of [-4,4])s.box({position:[x,2,2],size:[.1,6,4]})
  ${name==='points'?`
  const a=s.pointLight({position:[1,2,.95],color:'#ff0503',intensity:9,range:3})
  const b=s.pointLight({position:[-1,2,.95],color:'#0529ff',intensity:11,range:3})
  let step=0
  s.onUpdate(()=>{
    const t=Math.min(++step/16,1)
    a.set({position:[1-2.7*t,2,.95]})
    b.set({position:[-1+2.7*t*t,2,.95]})
  })`:`
  s.spotLight({position:[0,2,4],target:[0,2,0],color:'#ffffff',intensity:45,
    angle:${name==='narrow'?15:35},penumbra:${name==='narrow'?.15:.45},range:9})`}
}
`
  const x=name==='far'?100000.0005:0
  return `import type {Scene} from '../ts/engine'
export default function start(s:Scene) {
  const x=${x}
  s.camera({position:[x,1.8,6.2],target:[x,.8,0],fov:42})
  s.sun({direction:[0,-1,0],intensity:0})
  s.ground({position:[x,0,0],color:'#d2d2d2',roughness:.7})
  for(const sign of [-1,1]) s.box({position:[x+sign*1.4,.75,0],size:1.5,color:'#ebebeb',roughness:.45})
  ${name==='dark'?'return':''}
  const a=s.pointLight({position:[x-1.7,1.8,1.2],color:'#ff0503',intensity:10,range:3.2})
  const b=s.spotLight({position:[x+1.5,3,1.3],target:[x+1.5,.8,0],color:'#0529ff',intensity:22,range:8,angle:20})
  ${name==='limit'?"for(let i=0;i<65;i++) s.pointLight({position:[i+100,3,3],range:1})":''}
  let step=0
  s.onUpdate(()=>{
    if(++step===4) {
      ${name==='swapped'?'a.set({position:[1.7,1.8,1.2]}); b.set({position:[-1.5,3,1.3],target:[-1.5,.8,0]})':''}
      ${name==='removed'?'a.remove(); b.remove()':''}
    }
  })
}
`
}
function analyze(file) {
  const rgb=execFileSync('ffmpeg',['-nostdin','-v','error','-i',file,'-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:4*1024*1024})
  const w=768,h=512
  assert.equal(rgb.length,w*h*3)
  function sample(x){
    const channels=[0,0,0]
    for(let row=236;row<294;row++)for(let col=x;col<x+62;col++) {
      for(let c=0;c<3;c++) channels[c]+=rgb[(row*w+col)*3+c]
    }
    return channels.map(v=>+(v/(58*62)).toFixed(1))
  }
  return {left:sample(199),center:sample(353),right:sample(507),sha256:sha(readFileSync(file))}
}

async function run(){
  if(!process.argv.includes('--built')) prepare(platforms)
  mkdirSync('.tools/ai02',{recursive:true})
  const dir=mkdtempSync(resolve('.tools/ai02/lights-'))
  console.log('Kayıt',dir)
  const root=join(dir,'project'), out=join(dir,'review')
  for(const name of ['game','ts','assets'])mkdirSync(join(root,name),{recursive:true})
  for(const file of ['ts/engine.ts','ts/tsconfig.json'])copyFileSync(file,join(root,file))
  const entry='game/lights.ts'
  const live=session({root,entry,dir,platforms,steps:32})
  mkdirSync(out)
  const rows=[]
  try {
    for(const name of cases) {
      writeFileSync(join(root,entry),source(name))
      const result=await live.run()
      for(const side of platforms) {
        const {attempt,displayed,stale}=result[side]
        assert(!stale && displayed,JSON.stringify(attempt.issues))
        assert.equal(attempt.status,name==='limit'?'warning':'ok',JSON.stringify(attempt.issues))
        const dest=join(out,side+'-'+name+'.png')
        copyFileSync(join(dir,side,displayed.png),dest)
        const lights=displayed.inventory.lights??[]
        const row={name,side,sourceSha256:attempt.sourceSha256,issues:attempt.issues.map(i=>i.code),
          excluded:attempt.issues.flatMap(i=>i.lightIds??[]),
          count:lights.length,used:lights.filter(l=>l.active).map(l=>l.id),first:lights.slice(0,2),...analyze(dest)}
        rows.push(row)
        console.log(side,name,row.left,row.right,row.count,row.used.length)
      }
    }
  }finally{await live.close()}
  writeFileSync(join(out,'pixels.json'),JSON.stringify(rows,null,2)+'\n')
  return out
}

const check=process.argv.includes('--check')
const folder=check || process.argv.includes('--rust')?'output/lights':await run()
const rows=JSON.parse(readFileSync(join(folder,'pixels.json')))
assert.equal(rows.length,cases.length*platforms.length)
for(const name of cases) {
  const pair=platforms.map(side=>rows.find(r=>r.name===name && r.side===side))
  for(const row of pair) {
    assert.equal(sha(readFileSync(join(folder,row.side+'-'+name+'.png'))),row.sha256)
    if(name==='dark'||name==='removed') {
      assert.equal(row.count,0)
      assert(Math.max(...row.left,...row.right)<18,name)
      continue
    }
    if(name==='narrow'||name==='wide'){
      assert.equal(row.first[0].kind,'spot')
      assert.equal(row.count,1)
      assert(row.center[0]>70)
      assert(name==='narrow'?row.left[0]<32:row.left[0]>70)
      const other=rows.find(r=>r.name==='wide' && r.side===row.side)
      assert(Math.abs(row.center[0]-other.center[0])<20)
      continue
    }
    assert.equal(row.first[0].kind,'point')
    assert.equal(row.first[1].kind,name==='points'?'point':'spot')
    if(name==='far')assert(Math.abs(row.first[0].position[0]-99998.3005)<1e-7)
    if(name==='limit'){
      assert.equal(row.count,67)
      assert.deepEqual(row.issues,['LOCAL_LIGHT_LIMIT'])
      assert.deepEqual(row.used,Array.from({length:64},(_,i)=>i+1))
      assert.deepEqual(row.excluded,[65,66,67])
    } else {assert.deepEqual(row.used,[1,2]);assert.deepEqual(row.issues,[])}
    const [red,blue]=name==='swapped'?[row.right,row.left]:[row.left,row.right]
    assert(red[0]>60 && red[0]-red[2]>40,name)
    assert(blue[2]>60 && blue[2]-blue[0]>40,name)
  }
  assert.equal(pair[0].sourceSha256,pair[1].sourceSha256)
  for(const zone of ['left','right']) for(let c=0;c<3;c++) assert(Math.abs(pair[0][zone][c]-pair[1][zone][c])<8)
}
console.log('L08 · Metal ve WebGPU, 18 kare, taşıma, silme, 100 km ve 64 ışık seçimi doğrulandı.')
if(!process.argv.includes('--ts'))await rustLights(check,analyze)
