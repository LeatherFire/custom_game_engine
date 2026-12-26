// J07 ve J06 · Önizlemelerin sürüm kanıtları. Yalnız elle incelenmiş bir koşuyu arşive ekle.
import assert from 'node:assert/strict'
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {engine,json,text} from '../projects/project.mjs'
import {shaFile} from './build.mjs'

const originals=['gallery-tr-1440','gallery-en-1440','gallery-tr-390','gallery-en-320','no-gpu','editor-tr','editor-en',
  'shore-start','shore-move','ts-start','ts-move','rust-start','rust-move',
  'diagnose-shore-metal','diagnose-shore-web','diagnose-ts-metal','diagnose-ts-web']
const keys=['shore','ts','rust']
export async function evaluate(dir) {
  const r=JSON.parse(text(join(dir,'review.json')))
  const sha=/^[0-9a-f]{64}$/
  assert.match(r.source,/^[0-9a-f]{40}$/)
  assert.equal(r.preview,r.doctor.preview)
  assert(['0.1.0-preview.1','0.1.0-preview.2'].includes(r.preview))
  const hub=r.preview.endsWith('preview.2')
  const images=hub?[...originals,'projects-tr','projects-en']:originals
  if(hub){
    assert.deepEqual(r.apps['Mac/Luma Editor.app'].projects,['tr','en'])
    assert.deepEqual(r.templates.map(t=>t.template+'-'+t.language),
      ['island-ts','island-rust','lamp-ts','lamp-rust','shore-ts'])
    for(const t of r.templates){
      assert.match(t.entry,sha)
      assert(Number.isInteger(t.assets) && t.assets>=0)
      if(t.template!=='island')assert(t.assets>0)
    }
    assert.equal(new Set(r.templates.map(t=>t.entry)).size,5)
  }
  assert.deepEqual(r.doctor.issues,[])
  assert.equal(r.doctor.requiredBindgen,r.doctor.wasmBindgen)
  assert.match(r.sha256,sha)
  assert(r.zipBytes>10000000 && r.alteredFileRejected)
  assert.match(r.verification,/\d+ files OK • 4 Mac signatures OK$/)
  assert.equal(Object.keys(r.apps).length,4)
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
  assert.equal(ids.size,4)
  assert.equal(r.apps['Mac/Kıyı Nöbeti.app'].backgroundLaunch,24)
  assert.deepEqual(Object.values(r.apps).map(a=>a.smoke?.language).filter(Boolean).sort(),['rust','ts','ts'])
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
  assert.equal(r.web.unavailable.disabled,3)
  for(const [i,k] of keys.entries()){
    assert.deepEqual(r.starts[k],{language:k==='rust'?'rust':'ts',backend:'Metal',frames:24})
    const files=r.payload[k]
    const name=r.web[k].title
    assert.match(files.wasm,sha)
    assert.equal(files.binary,r.apps['Mac/'+name+'.app'].smoke.binary_sha256)
    assert.deepEqual(files.probes,[])
    assert(files.licenses.metal>0 && files.licenses.web>0)
    assert(files.matched>=4)
    assert.equal(files.macFiles,files.matched+(k==='rust'?5:8))
    assert.equal(files.webFiles,files.matched+(k==='rust'?5:6))
    assert.equal(r.web[k].title,['Kıyı Nöbeti','First Light TS','First Light Rust'][i])
    assert.match(r.web[k].format,/^(bgra|rgba)8unorm$/)
    assert.match(r.web[k].chrome,/^Chrome\//)
    for(const platform of ['metal','web']){
      const info=r.diagnostics[k][platform]
      assert.equal(info.status,k==='shore'?'warning':'ok')
      assert.deepEqual(info.issues,k==='shore'?Array(4).fill('WIND_NAME_DEPENDENT'):[])
      if(k==='rust') assert.equal(info.kind,'cargo-check')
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
  const version=publish?JSON.parse(text(join(resolve(process.argv[3]),'review.json'))).preview:
    process.argv.includes('--preview-2')?'0.1.0-preview.2':'0.1.0-preview.1'
  const archive=join(engine,version==='0.1.0-preview.2'?'output/preview-2':'output/preview')
  const dir=publish?resolve(process.argv[3]):archive
  assert.equal(JSON.parse(text(join(dir,'review.json'))).preview,version)
  const hashes=await evaluate(dir)
  const images=Object.keys(hashes)
  const file=join(archive,'screens.json')
  if(publish) {
    mkdirSync(archive,{recursive:true})
    for(const name of ['review.json',...images.map(i=>i+'.png')])copyFileSync(join(dir,name),join(archive,name))
    writeFileSync(file,json(hashes))
  } else assert.deepEqual(JSON.parse(text(file)),hashes)
  console.log('J07 · 4 Mac uygulaması, 3 WebGPU oyunu, 3 CLI açılışı, 6 tanı, '+images.length+' kare')
}
