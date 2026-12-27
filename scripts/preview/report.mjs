// J07 ve J06 · Önizlemelerin sürüm kanıtları. Yalnız elle incelenmiş bir koşuyu arşive ekle.
import assert from 'node:assert/strict'
import {checkWalk} from '../trail/report.mjs'
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {engine,json,text} from '../projects/project.mjs'
import {shaFile} from './build.mjs'

// Select archived evidence by the complete version. A patch number must
// never redirect an updated kit to a previous preview's directory.
const versions=[
  {version:'0.1.0-preview.1',flag:'--preview-1',path:'preview',hub:false,rooms:false},
  {version:'0.1.0-preview.2',flag:'--preview-2',path:'preview-2',hub:true,rooms:false},
  {version:'0.1.0-preview.3',flag:'--preview-3',path:'preview-3',hub:true,rooms:true},
  {version:'0.1.0-preview.3.1',flag:'--preview-3-1',path:'preview-3/update',hub:true,rooms:true},
]
export function evidenceFor(version) {
  const kit=versions.find(k=>k.version===version)
  assert(kit,'Unknown preview version')
  return kit
}
const originals=['gallery-tr-1440','gallery-en-1440','gallery-tr-390','gallery-en-320','no-gpu','editor-tr','editor-en',
  'shore-start','shore-move','ts-start','ts-move','rust-start','rust-move',
  'diagnose-shore-metal','diagnose-shore-web','diagnose-ts-metal','diagnose-ts-web']
const games={
  shore:'Kıyı Nöbeti',rooms:'İki Oda TS',roomsRust:'İki Oda Rust',ts:'First Light TS',rust:'First Light Rust',
}
const rustGame=key=>key==='rust'||key==='roomsRust'
export async function evaluate(dir) {
  const r=JSON.parse(text(join(dir,'review.json')))
  const sha=/^[0-9a-f]{64}$/
  assert.match(r.source,/^[0-9a-f]{40}$/)
  assert.equal(r.preview,r.doctor.preview)
  const {hub,rooms}=evidenceFor(r.preview)
  if(r.preview==='0.1.0-preview.3.1')assert.equal(r.cards,40)
  const keys=rooms?Object.keys(games):['shore','ts','rust']
  const images=hub?[...originals,'projects-tr','projects-en']:originals
  if(rooms)images.push('gallery-en-900','rooms-start','rooms-move','roomsRust-start','roomsRust-move',
    'diagnose-rooms-metal','diagnose-rooms-web')
  if(rooms)for(const platform of ['metal','web']){
    const trace=JSON.parse(text(join(dir,'route',platform+'.json')))
    const run=checkWalk(trace,platform==='web',0)
    assert.equal(run.rounds,1)
    assert.deepEqual(run,r.route[platform])
  }
  if(hub){
    assert.deepEqual(r.apps['Mac/Luma Editor.app'].projects,['tr','en'])
    assert.deepEqual(r.templates.map(t=>t.template+'-'+t.language),
      ['island-ts','island-rust','lamp-ts','lamp-rust','shore-ts',...(rooms?['rooms-ts','rooms-rust']:[])])
    for(const t of r.templates){
      assert.match(t.entry,sha)
      if(t.template==='rooms'){
        assert.equal(t.assets,29)
        assert.match(t.layout,sha)
      }
      assert(Number.isInteger(t.assets) && t.assets>=0)
      if(t.template!=='island')assert(t.assets>0)
    }
    assert.equal(new Set(r.templates.map(t=>t.entry)).size,r.templates.length)
  }
  assert.deepEqual(r.doctor.issues,[])
  assert.equal(r.doctor.requiredBindgen,r.doctor.wasmBindgen)
  assert.match(r.sha256,sha)
  assert(r.zipBytes>10000000 && r.alteredFileRejected)
  assert.match(r.verification,new RegExp('[0-9]+ files OK • '+(keys.length+1)+' Mac signatures OK$'))
  assert.equal(Object.keys(r.apps).length,keys.length+1)
  assert.deepEqual(r.apps['Mac/Luma Editor.app'].captures,['tr','en'])
  assert.equal(r.apps['Mac/Luma Editor.app'].launch,'Luma Editor | LaunchServices | Ready | Closed')
  const ids=new Set()
  for(const app of Object.values(r.apps)){
    assert.equal(app.version,r.doctor.core)
    assert.equal(app.arch,'arm64')
    ids.add(app.id)
    if(!app.smoke) continue
    if(hub){
      const f=app.frameGen
      assert.equal(f.rendered,24)
      assert.equal(f.real,24)
      assert.equal(f.submitted,f.real+f.generated)
      assert.equal(f.enabled,f.generated>0)
      assert(f.generated>=0 && f.generated<=22)
    }
    const s=app.smoke
    assert.equal(s.status,'ok')
    assert.match(s.binary_sha256,sha)
    assert.equal(s.backend,'Metal')
    assert.equal(s.signature,'ok')
    assert.equal(s.frames,'24')
    assert.equal(s.bundle,app.id)
    assert.equal(s.cpu,r.cpu)
    assert.equal(s.macOS,r.macOS)
  }
  assert.equal(ids.size,keys.length+1)
  assert.equal(r.apps['Mac/Kıyı Nöbeti.app'].backgroundLaunch,24)
  assert.deepEqual(Object.values(r.apps).map(a=>a.smoke?.language).filter(Boolean).sort(),keys.map(k=>rustGame(k)?'rust':'ts').sort())
  for(const entry of Object.values(r.web)){
    assert.deepEqual(entry.errors,[])
    assert(entry.requests>0)
  }
  const views=r.web.gallery.views
  assert.deepEqual(views.map(v=>v.width),[1440,1440,900,390,320])
  assert.deepEqual(views.map(v=>v.lang),['tr','en','en','tr','en'])
  for(const view of views) {
    assert(!view.warning && !view.overflow)
    assert.deepEqual(view.links,keys.map(k=>k+'/index.html'))
  }
  assert.equal(r.web.unavailable.disabled,keys.length)
  for(const k of keys){
    const rust=rustGame(k)
    assert.deepEqual(r.starts[k],{language:rust?'rust':'ts',backend:'Metal',frames:24})
    const files=r.payload[k]
    const name=r.web[k].title
    assert.match(files.wasm,sha)
    assert.equal(files.binary,r.apps['Mac/'+name+'.app'].smoke.binary_sha256)
    assert.deepEqual(files.probes,[])
    assert(files.licenses.metal>0 && files.licenses.web>0)
    assert(files.matched>=4)
    assert.equal(files.macFiles,files.matched+(rust?5:8))
    assert.equal(files.webFiles,files.matched+(rust?5:6))
    assert.equal(r.web[k].title,games[k])
    if(k.startsWith('rooms')){
      assert.equal(files.matched,68)
      assert.deepEqual(r.web[k].rooms,['garden-room','listening-room'])
    }
    assert.match(r.web[k].format,/^(bgra|rgba)8unorm$/)
    assert.match(r.web[k].chrome,/^Chrome\//)
    for(const platform of ['metal','web']){
      const info=r.diagnostics[k][platform]
      const trees=k==='shore'?4:k==='rooms'?1:0
      assert.equal(info.status,trees?'warning':'ok')
      assert.deepEqual(info.issues,Array(trees).fill('WIND_NAME_DEPENDENT'))
      if(rooms)assert.equal(info.mcp,rust?'cargo-check':'frame')
      if(k==='rooms')assert.equal(info.objects,40)
      if(rust) assert.equal(info.kind,'cargo-check')
      else {
        assert(info.objects>0)
        assert.match(info.frame,sha)
      }
    }
  }
  const hashes={}
  for(const name of images) {
    const file=join(dir,name+'.png')
    const png=readFileSync(file)
    assert.equal(png.toString('ascii',1,4),'PNG')
    const width=png.readUInt32BE(16),height=png.readUInt32BE(20)
    if(name.startsWith('gallery'))assert.equal(width,Number(name.split('-').at(-1)))
    if(/-(start|move)$/.test(name))assert.deepEqual([width,height],[1120,700])
    hashes[name]=await shaFile(file)
    if(name.startsWith('diagnose-')) {
      const [,game,platform]=name.split('-')
      assert.equal(hashes[name],r.diagnostics[game][platform].frame)
    }
  }
  // Başlangıç projeleri iki dilde aynı kareyi verebilir.
  for(const key of keys)assert.notEqual(hashes[key+'-start'],hashes[key+'-move'])
  assert.notEqual(hashes['editor-tr'],hashes['editor-en'])
  if(hub)assert.notEqual(hashes['projects-tr'],hashes['projects-en'])
  return hashes
}

if(import.meta.main) {
  const publish=process.argv[2]==='--reviewed'
  if(publish && !process.argv[3])throw Error('İncelenmiş kanıt dizinini belirtin.')
  const flag=process.argv[2]??'--preview-1'
  const kit=publish?evidenceFor(JSON.parse(text(join(resolve(process.argv[3]),'review.json'))).preview)
    :versions.find(k=>k.flag===flag)
  assert(kit,'Unknown preview selection')
  const {version,rooms}=kit
  const archive=join(engine,'output',kit.path)
  const dir=publish?resolve(process.argv[3]):archive
  assert.equal(JSON.parse(text(join(dir,'review.json'))).preview,version)
  const hashes=await evaluate(dir)
  const images=Object.keys(hashes)
  const file=join(archive,'screens.json')
  if(publish) {
    mkdirSync(archive,{recursive:true})
    for(const name of ['review.json',...images.map(i=>i+'.png')])copyFileSync(join(dir,name),join(archive,name))
    if(rooms){
      mkdirSync(join(archive,'route'),{recursive:true})
      for(const name of ['metal.json','web.json'])
        copyFileSync(join(dir,'route',name),join(archive,'route',name))
    }
    writeFileSync(file,json(hashes))
  } else assert.deepEqual(JSON.parse(text(file)),hashes)
  const n=rooms?5:3
  console.log('J07 · '+(n+1)+' Mac uygulaması, '+n+' WebGPU oyunu, '+n+' CLI açılışı, '+2*n+' tanı, '+images.length+' kare')
}
