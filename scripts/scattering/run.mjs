// M06-C · Ölçüm Q03'ün gerçek Metal örneği ve Chrome oynatıcısıyla yapılır.
// Kullanıcının varlıklarına dokunma. İki derlemeyi ve ham kareleri ayrı tut.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {build} from 'esbuild'
import {web} from '../models/browser.mjs'
import {models} from '../models/corpus.mjs'
import {validate} from '../models/validation.mjs'
import {samples,lights,plate} from './plates.mjs'

const {values:{before,built,scatter}}=parseArgs({options:{
  before:{type:'boolean'}, built:{type:'boolean'}, scatter:{type:'boolean'},
}})
assert(!before || (!built && !scatter),'--before yalnız kullanılır')
const phase=before?'before':scatter?'scatter':'after'
const root=resolve('.tools/m06'), binDir=join(root,phase)
const binary=join(binDir,'model_check')
const run=(tool,...args)=>execFileSync(tool,args,{stdio:'inherit'})
const hash=data=>createHash('sha256').update(data).digest('hex')
mkdirSync(binDir,{recursive:true})
if (!before && !built) {
  const flags=scatter?['--features','scattering-check']:[]
  run('cargo','build','--release','--locked','--example','model_check',...flags)
  run('cargo','build','--release','--locked','--target','wasm32-unknown-unknown','--lib',...flags)
  copyFileSync('target/release/examples/model_check',binary)
  run('.tools/wasm-bindgen','--target','web','--out-dir',binDir,'--out-name','luma','target/wasm32-unknown-unknown/release/luma_engine.wasm')
}
const builds=()=>Object.fromEntries(['model_check','luma_bg.wasm','luma.js'].map(file=>[file,hash(readFileSync(join(binDir,file)))]))
const initial=builds()
const stage=mkdtempSync(join(binDir,'run-')), frames=join(stage,'frames')
mkdirSync(frames)
const files=new Map(), rows=[]
console.log('M06-C',phase,stage)
function add(path,data) {
  assert(path.startsWith('assets/') && !path.includes('..') && !files.has(path))
  const file=join(stage,path)
  mkdirSync(dirname(file),{recursive:true})
  writeFileSync(file,data,{flag:'wx'})
  files.set(path,file)
}

// Tek tip TS paketi. Geometri veya zamanla ilişkili bir motor ayarı gerekmez.
const {outputFiles:[bundle]}=await build({entryPoints:['ts/engine.ts'],bundle:true,write:false,format:'esm'})
const {createScene}=await import('data:text/javascript;base64,'+Buffer.from(bundle.contents).toString('base64'))
function packet(path,light,bounds) {
  let position=[0,1.25,2.6], target=[0,1.25,0]
  if (bounds) {
    const [lo,hi]=bounds
    target=lo.map((v,i)=>(v+hi[i])/2)
    const [x,y,z]=lo.map((v,i)=>(hi[i]-v)/2)
    // Q03 kamerası. Işık iki çekimde de aynı yükseklikte.
    const ca=Math.cos(0.28),sa=Math.sin(0.28),cb=Math.cos(0.21),sb=Math.sin(0.21)
    const depth=sa*x+ca*z, width=ca*x+sa*z, height=cb*y+sb*depth
    const d=cb*depth+sb*y+Math.max(0.06,1.08*Math.max(width/1.5,height)/Math.tan(Math.PI/8))
    position=[target[0]+d*sa*cb,target[1]+d*sb,target[2]+d*ca*cb]
  }
  return createScene(scene=>{
    scene.model(path)
    scene.camera({target,position,fov:45})
    scene.sun({direction:[-0.32,0.66,light==='front'?1:-1]})
  },'{}')(Math.fround(1/60),0,0,0,0,0)
}
const invoke=(...args)=>JSON.parse(execFileSync(binary,args,{cwd:stage,encoding:'utf8',timeout:120000}))
for (const sample of samples(phase)) {
  const model=models.find(m=>m.id===sample)
  const path=model?'assets/q03/'+sample+'/'+model.files[0].path:'assets/m06/'+sample+'.gltf'
  if(model) {
    for(const f of model.files) {
      const data=readFileSync(join('.tools/q03/samples',sample,f.path))
      assert.equal(hash(data),f.sha256)
      add('assets/q03/'+sample+'/'+f.path,data)
    }
  } else {
    add(path,plate(sample))
    const validation=await validate(files.get(path))
    assert.equal(validation.errors,0,JSON.stringify(validation.messages))
  }
  const check=invoke(path)
  for(const light of lights) {
    const id=sample+'-'+light
    const input=packet(path,light,model && check.bounds)
    const file=join(stage,id+'.bin')
    writeFileSync(file,input)
    const metal=invoke(path,file,join(frames,id+'-metal.png'))
    assert.notEqual(metal.report.status,'error',id)
    assert.deepEqual(metal.report.issues,check.issues)
    console.log('Metal',id,metal.report.status,Math.round(metal.ms),'ms')
    rows.push({id,sample,path,packet:[...input],metal})
  }
}
await web(rows,files,frames,binDir)
for(const {id,metal,web} of rows) {
  for(const key of ['status','issues','features','gpu']) assert.deepEqual(metal.report[key],web.report[key],id+' '+key)
}
assert.deepEqual(builds(),initial)
const inputs=Object.fromEntries([...files].map(([path,file])=>[path,hash(readFileSync(file))]))
const file=join(stage,'capture.json')
writeFileSync(file,JSON.stringify({phase,builds:initial,inputs,rows},null,2)+'\n')
writeFileSync(join(binDir,'latest.txt'),file+'\n')
console.log('Ölçüm',file)
