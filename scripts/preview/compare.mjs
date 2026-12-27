// Compare the SHA256SUMS of two locally built J07 archives without launching,
// extracting, or modifying either kit. Payload verification is a separate step.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {basename,resolve} from 'node:path'
import {engine,json,text} from '../projects/project.mjs'
import {shaFile} from './build.mjs'

const groups=['Games','Mac','Web','Editor']
const digest=data=>createHash('sha256').update(data).digest('hex')

export function inventory(manifest) {
  const result=Object.fromEntries(groups.map(group=>[group,new Map()]))
  const lines=manifest.split('\n')
  if(lines.at(-1)==='')lines.pop()
  assert(lines.length)
  for(const line of lines){
    const hash=line.slice(0,64),path=line.slice(66).normalize('NFC')
    assert.match(hash,/^[a-f0-9]{64}$/)
    assert.equal(line.slice(64,66),'  ')
    assert(path&&!/[\0\r\\]/.test(path)&&!path.split('/').some(p=>!p||p==='.'||p==='..'))
    const folder=path.startsWith('Mac/Luma Editor.app/')?'Editor':path.split('/')[0]
    if(!groups.includes(folder))continue
    const files=result[folder]
    assert(!files.has(path),'Duplicate file in archive manifest')
    files.set(path,hash)
  }
  return result
}

export function differences(previous,current) {
  const hash=files=>digest(JSON.stringify([...files.keys()].sort().map(k=>[k,files.get(k)])))
  const removed=[...previous.keys()].filter(p=>!current.has(p)).sort()
  const added=[...current.keys()].filter(p=>!previous.has(p)).sort()
  const changed=[...current.keys()].filter(p=>previous.has(p)&&previous.get(p)!==current.get(p)).sort()
  const unchanged=current.size-added.length-changed.length
  return {unchanged,changed,added,removed,before:hash(previous),after:hash(current)}
}

async function readArchive(zip) {
  const file=resolve(zip)
  const root=basename(file,'.zip')
  assert.match(root,/^Luma-\d+\.\d+\.\d+-preview\.\d+(?:\.\d+)*-macos-arm64$/)
  const sha256=await shaFile(file)
  assert.equal(text(file+'.sha256'),sha256+'  '+root+'.zip\n')
  const read=(name,maxBuffer=8*1024*1024)=>execFileSync('/usr/bin/unzip',['-p',file,root+'/'+name],{maxBuffer})
  const manifest=read('SHA256SUMS'),info=read('VERSION.json')
  const {preview,source}=JSON.parse(info)
  assert.equal(root,'Luma-'+preview+'-macos-arm64')
  assert.match(source,/^[0-9a-f]{40}$/)
  const lines=manifest.toString()
  assert(lines.split('\n').includes(digest(info)+'  VERSION.json'))
  const files=inventory(lines)
  for(const name of groups)assert(files[name].size>0,name)
  function wasm(path) {
    assert.match(path,/^Web\/[a-zA-Z0-9_-]+\/[a-zA-Z0-9_-]+\.wasm$/)
    const bytes=read(path,64*1024*1024)
    const sha256=digest(bytes)
    assert.equal(sha256,files.Web.get(path))
    const m=new WebAssembly.Module(bytes)
    const imports=WebAssembly.Module.imports(m),exports=WebAssembly.Module.exports(m)
    return {sha256,bytes:bytes.length,imports:imports.length,exports:exports.length,
      namesAndKinds:digest(JSON.stringify([imports,exports]))}
  }
  return {files,version:{preview,source,sha256},wasm}
}

// Check the recorded comparison against the two independent archive reviews.
// The fresh build can legitimately have different code generation and signatures.
function checkUpdate(){
  const read=file=>JSON.parse(text(resolve(engine,'output/preview-3',file)))
  const a=read('review.json'),b=read('update/review.json')
  const {previous,current,files,modules}=read('update/compare.json')
  for(const [kit,r] of [[previous,a],[current,b]])
    assert.deepEqual(kit,{preview:r.preview,source:r.source,sha256:r.sha256})
  const keys=Object.keys(a.payload)
  assert.deepEqual(Object.keys(b.payload),keys)
  for(const group of groups){
    const entry=files[group]
    assert(entry.unchanged>0)
    assert.deepEqual(entry.added,[])
    assert.deepEqual(entry.removed,[])
    assert.equal(entry.before===entry.after,entry.changed.length===0)
  }
  assert.deepEqual(files.Games.changed,[])
  assert.deepEqual(a.templates,b.templates)
  const rebuilt=keys.filter(k=>a.payload[k].binary!==b.payload[k].binary)
  const binaries=files.Mac.changed.filter(p=>p.includes('/Contents/MacOS/'))
  assert.equal(binaries.length,rebuilt.length)
  assert.equal(files.Mac.unchanged+files.Mac.changed.length,
    keys.reduce((n,k)=>n+b.payload[k].macFiles,0))
  const changed=keys.filter(k=>a.payload[k].wasm!==b.payload[k].wasm)
  assert.deepEqual(Object.keys(modules).sort(),changed.sort())
  assert.deepEqual(files.Web.changed.filter(p=>p.endsWith('.wasm')).map(p=>p.split('/')[1]).sort(),changed)
  for(const k of changed){
    const {before,after}=modules[k]
    assert.equal(before.sha256,a.payload[k].wasm)
    assert.equal(after.sha256,b.payload[k].wasm)
    assert.equal(before.namesAndKinds,after.namesAndKinds)
    assert.equal(before.imports,after.imports)
    assert.equal(before.exports,after.exports)
  }
  const rgb=read('update/rgb.json')
  for(const name of ['rooms','ts','shore']){
    for(const key of ['metal','web','targets']){
      const {width,height,mae,max,any,gt3,gt10,gt32}=rgb[name][key]
      assert.deepEqual([width,height],[768,512])
      assert(mae>=0&&mae<=max&&max<=255)
      const counts=[width*height,any,gt3,gt10,gt32,0]
      assert(counts.every((v,i)=>Number.isSafeInteger(v)&&(!i||v<=counts[i-1])))
    }
  }
  console.log('J07 · '+files.Games.unchanged+' game files unchanged · '+changed.length+' rebuilt WebAssembly modules')
}

if(import.meta.main){
  const args=process.argv.slice(2)
  if(args.length===1&&args[0]==='--check')checkUpdate()
  else await compare(args)
}

async function compare(args){
  assert.equal(args.length,2,'Usage: node scripts/preview/compare.mjs previous.zip current.zip')
  const a=await readArchive(args[0])
  const b=await readArchive(args[1])
  const files=Object.fromEntries(groups.map(g=>[g,differences(a.files[g],b.files[g])]))
  const modules=Object.fromEntries(files.Web.changed.filter(p=>p.endsWith('.wasm')).map(p=>
    [p.split('/')[1],{before:a.wasm(p),after:b.wasm(p)}]))
  process.stdout.write(json({previous:a.version,current:b.version,files,modules}))
}
