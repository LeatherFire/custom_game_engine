// Q03-B. Dosyalar yalnız .tools altında, sonuçlar önce geçici dizinde.
// İnsan incelemesi ve yayımlama ayrı olduğundan bir deneme kanıtın üzerine yazmaz.
import {models} from './corpus.mjs'
import {fixtures} from './fixtures.mjs'
import {validate} from './validation.mjs'
import {web} from './browser.mjs'
import {build} from 'esbuild'
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {execFileSync,spawnSync} from 'node:child_process'
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {resolve,dirname,join} from 'node:path'

const run=(tool,...args)=>execFileSync(tool,args,{stdio:'inherit'})
const hash=bytes=>createHash('sha256').update(bytes).digest('hex')
const root=resolve('.tools/q03')
const binary=resolve('target/release/examples/model_check')
const wasm=resolve('target/wasm32-unknown-unknown/release/luma_engine.wasm')
const options=process.argv.slice(2)
assert(options.length===0 || options.length===1 && options[0]==='--built')
mkdirSync(root,{recursive:true})
run(process.execPath,'scripts/models/corpus.mjs','--verify')
if (!options.length) {
  run('cargo','build','--release','--locked','--example','model_check')
  run('cargo','build','--release','--locked','--target','wasm32-unknown-unknown','--lib')
  run('.tools/wasm-bindgen','--target','web','--out-dir',join(root,'web'),'--out-name','luma',wasm)
}
const stage=mkdtempSync(join(root,'run-'))
const frames=join(stage,'frames')
mkdirSync(frames)
console.log('Kayıt',stage)
const files=new Map()
function add(path,bytes) {
  const file=resolve(stage,path)
  assert(path.startsWith('assets/q03/') && !path.includes('..') && !files.has(path))
  mkdirSync(dirname(file),{recursive:true})
  writeFileSync(file,bytes,{flag:'wx'})
  files.set(path,file)
}
const rows=[]
for(const {id,name,author,source,provider,license,licenseUrl,files:list} of models) {
  for(const file of list) {
    const bytes=readFileSync(join(root,'samples',id,file.path))
    assert.equal(hash(bytes),file.sha256)
    add('assets/q03/'+id+'/'+file.path,bytes)
  }
  const path='assets/q03/'+id+'/'+list[0].path
  rows.push({id,name,author,source,provider,license,licenseUrl,path,kind:'model'})
}
for(const {id,name,code,bytes} of fixtures()) {
  const path='assets/q03/'+id+'.gltf'
  add(path,bytes)
  rows.push({id,name,path,expected:code,kind:'fixture',author:'Luma',license:'Yerel test'})
}
for(const id of ['fern','specimen']) {
  const path='assets/q03/'+id+'.glb'
  add(path,readFileSync('assets/nature/fern.glb'))
  rows.push({id,name:'Eğrelti otu · '+id+'.glb',path,kind:'wind',author:'Rob Tuytel ve Rico Cilliers · Poly Haven',license:'CC0 1.0',licenseUrl:'https://creativecommons.org/publicdomain/zero/1.0/',source:'https://polyhaven.com/a/fern_02'})
}
const {outputFiles:[bundle]}=await build({entryPoints:['scripts/models/scene.ts'],bundle:true,write:false,format:'esm'})
const {packet}=await import('data:text/javascript;base64,'+Buffer.from(bundle.contents).toString('base64'))
const builds=()=>Object.fromEntries([binary,join(root,'web','luma_bg.wasm'),join(root,'web','luma.js')].map(p=>[p.split('/').at(-1),hash(readFileSync(p))]))
const initial=builds()
const save=()=>writeFileSync(join(stage,'run.json'),JSON.stringify({schema:1,builds:initial,rows},null,2)+'\n')
for(const row of rows) {
  const file=files.get(row.path)
  row.sha256=hash(readFileSync(file))
  row.validation=await validate(file)
  // Kamera hazırlığını süreye katma. CPU incelemesi dosya önbelleğini ısıtır.
  const check=spawnSync(binary,[row.path],{cwd:stage,encoding:'utf8'})
  assert([0,2].includes(check.status),check.stderr)
  const doc=JSON.parse(check.stdout)
  const input=packet(row.path,doc.bounds)
  row.packet=[...input]
  const bin=join(stage,row.id+'.bin')
  writeFileSync(bin,input)
  const args=[row.path,bin,join(frames,row.id+'-metal.png')]
  if(row.kind==='wind') args.push(join(frames,row.id+'-metal-31.png'))
  const result=spawnSync(binary,args,{cwd:stage,encoding:'utf8',timeout:120000})
  assert.equal(result.status,0,result.stderr)
  row.metal=JSON.parse(result.stdout)
  assert.deepEqual(row.metal.report.issues,doc.issues)
  if(row.expected) assert(row.metal.report.issues.some(i=>i.code===row.expected))
  console.log('Metal',row.id,doc.status,Math.round(row.metal.ms),'ms')
  save()
}
await web(rows,files,frames)
save()
assert.deepEqual(builds(),initial)
for(const row of rows) {
  assert.equal(row.web.report.status,row.metal.report.status,row.id)
  assert.deepEqual(row.web.report.issues,row.metal.report.issues,row.id)
  assert.deepEqual(row.web.report.features,row.metal.report.features,row.id)
  assert.deepEqual(row.web.report.gpu,row.metal.report.gpu,row.id)
  assert.equal(hash(readFileSync(files.get(row.path))),row.sha256)
}
console.log('İncelenecek sonuç',join(stage,'run.json'))
