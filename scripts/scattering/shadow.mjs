// M06-C · Ana ölçümün arka ışığını ve levhasını kullan. Kameranın göremediği
// bir engel eklenince sağ şeridin ortası koyulaşmalı, yanları aydınlık kalmalı.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {build} from 'esbuild'
import {web} from '../models/browser.mjs'
import {difference,rgb} from './pixels.mjs'
import {plate} from './plates.mjs'

const mode=process.argv[2]
assert(['--verify','--check','--record'].includes(mode))
const dest='output/scattering', meta=join(dest,'shadow.json')
const read=path=>JSON.parse(readFileSync(path,'utf8'))
const hash=bytes=>createHash('sha256').update(bytes).digest('hex')
const filename=p=>'thin-shadow-'+p+'.png'
const path='assets/m06/thin.gltf'
const base=resolve('.tools/m06/after')
const saved=mode==='--check'?read(meta):null
let ref, input, frames, shadow, builds
if(saved) {
  const after=read(join(dest,'measurements.json')).runs.after
  ref=after.rows['thin-back']
  builds=after.builds
  assert.deepEqual(saved.builds,builds)
  input=saved.packet
  frames=shadow=join(dest,'frames')
} else {
  const file=readFileSync(join(base,'latest.txt'),'utf8').trim()
  const capture=read(file)
  const {rows}=capture
  builds=capture.builds
  ref=rows.find(r=>r.id==='thin-back')
  for (const [name,hex] of Object.entries(builds)) assert.equal(hash(readFileSync(join(base,name))),hex)
  const stage=mkdtempSync(join(base,'shadow-'))
  frames=join(dirname(file),'frames')
  shadow=stage
  mkdirSync(join(stage,'assets/m06'),{recursive:true})
  writeFileSync(join(stage,path),plate('thin'))
  const {outputFiles:[bundle]}=await build({entryPoints:['ts/engine.ts'],bundle:true,write:false,format:'esm'})
  const {createScene}=await import('data:text/javascript;base64,'+Buffer.from(bundle.contents).toString('base64'))
  const packet=createScene(scene=>{
    scene.model(path)
    scene.box({position:[.72,1.58,-.5],size:[.26,1.18,.04]})
    scene.camera({target:[0,1.25,0],position:[0,1.25,2.6],fov:45})
    scene.sun({direction:[-.32,.66,-1]})
  },'{}')(Math.fround(1/60),0,0,0,0,0)
  input=[...packet]
  writeFileSync(join(stage,'packet.bin'),packet)
  execFileSync(join(base,'model_check'),[path,'packet.bin',filename('metal')],{cwd:stage})
  const row={path,id:'thin-shadow',packet:input}
  await web([row],new Map([[path,join(stage,path)]]),stage,base)
  assert.deepEqual(row.web.report.issues,ref.web.report.issues)
}
assert.deepEqual(input.slice(-32),ref.packet.slice(-32))
const result={packet:input,builds,measurements:{}}
const pair=[]
for(const p of ['metal','web']) {
  const name=filename(p)
  const data=readFileSync(join(shadow,name))
  const control=rgb(readFileSync(join(frames,(saved?'after-':'')+'thin-back-'+p+'.png')))
  const image=rgb(data)
  pair.push(image)
  // 16 × 16 ekran pikseli. Her iki yanda da aynı miktar ve renk dokusu var.
  const sample=(pixels,x)=>{
    let sum=0
    for(let y=148;y<164;y++) for(let i=x-8;i<x+8;i++) sum+=pixels[3*(768*y+i)+1]
    return +(sum/256).toFixed(2)
  }
  const strip=pixels=>[518,593,664].map(x=>sample(pixels,x))
  const [left,centre,right]=strip(image)
  const direct=strip(control)
  assert(Math.min(left,right)-centre>60 && direct[1]-centre>60)
  assert(Math.max(...direct)-Math.min(...direct)<20)
  result.measurements[p]={sha256:hash(data),direct,blocked:[left,centre,right]}
}
result.comparison=difference(...pair)
assert(result.comparison.mae<1)
if(saved) assert.deepEqual(saved,result)
if(mode==='--record') {
  assert.deepEqual(result.builds,read(join(dest,'measurements.json')).runs.after.builds)
  for(const p of ['metal','web']) copyFileSync(join(shadow,filename(p)),join(dest,'frames',filename(p)))
  writeFileSync(meta,JSON.stringify(result,null,2)+'\n')
}
console.log('M06-C · arka ışık engeli',result.measurements)
