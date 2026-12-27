import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs'
import {homedir,tmpdir} from 'node:os'
import {dirname,join} from 'node:path'
import test from 'node:test'
import {serve} from './projects/serve.mjs'
import {buildPaths,checkBuildPaths,distribution} from './projects/distribution.mjs'
import {manifest,destination} from './preview/build.mjs'
import {evidenceFor} from './preview/report.mjs'
import {inventory,differences} from './preview/compare.mjs'
import {create,readProject} from './projects/project.mjs'
import {versions,rustCompatible} from './preview/doctor.mjs'

test('J07 · dosya karşılaştırması editörü ayırır, ada ve içeriğe bakar',()=>{
  const a='a'.repeat(64)+'  ',b='b'.repeat(64)+'  '
  const docs=a+'Engine/README.md'
  const room='Games/İki Oda/Model.glb'
  const mac='Mac/İki Oda.app/Contents/MacOS/game'
  const editor='Mac/Luma Editor.app/Contents/MacOS/Luma Editor'
  const prev=inventory([a+room,a+mac,a+editor,a+'Web/a',a+'Web/b',docs].join('\n')+'\n')
  const next=inventory([b+'Web/b',b+editor,a+'Web/c',a+mac,a+room.normalize('NFD')].join('\n'))
  for(const group of ['Games','Mac']){
    const result=differences(prev[group],next[group])
    assert.equal(result.unchanged,1)
    assert.equal(result.before,result.after)
  }
  const app=differences(prev.Editor,next.Editor)
  assert.deepEqual(app.changed,[editor])
  assert.notEqual(app.before,app.after)
  const web=differences(prev.Web,next.Web)
  assert.deepEqual(web.removed,['Web/a'])
  assert.deepEqual(web.changed,['Web/b'])
  assert.deepEqual(web.added,['Web/c'])
  assert.equal(web.unchanged,0)
  assert.throws(()=>inventory(a+room+'\n'+a+room.normalize('NFD')))
  for(const bad of ['wrong','',a+'Web/../Mac/game',a+'Mac//app'])assert.throws(()=>inventory(bad))
})

function scratch(t) {
  const base=mkdtempSync(join(tmpdir(),'luma-j07-'))
  t.after(()=>rmSync(base,{recursive:true,force:true}))
  const path=(name='')=>join(base,name)
  const write=(name,data='ok')=>{
    mkdirSync(dirname(path(name)),{recursive:true})
    writeFileSync(path(name),data)
  }
  return {path,write}
}

test('J07 · iki Mac kaydında kimlik ve oyun aynı olmalı, cihaz ve sıra değişebilir',t=>{
  const {path,write}=scratch(t)
  const [header,a,b]=readFileSync(new URL('../output/projects/u05/mac.tsv',import.meta.url),'utf8').trimEnd().split('\n')
  const rows=[header,b,a].map(line=>line.replace('Apple M3 Pro','Apple M4'))
  const compare=data=>{
    write('second.tsv',data.join('\n')+'\n')
    return spawnSync('/bin/sh',['scripts/projects/compare-mac.sh','output/projects/u05/mac.tsv',path('second.tsv')],{encoding:'utf8'})
  }
  const result=compare(rows)
  assert.equal(result.status,0,result.stderr)
  for(const changed of [
    [header,a],[header,a,a],[header,b,a,b],[header,b,a.replace(/\t[a-f0-9]{64}\t/, '\t'+'0'.repeat(64)+'\t')],
    [header,b,a.replace('Metal','-')],[header,b,a.replace('\t24\t','\t23\t')],[header,b,a.replace('arm64','x86_64')],
  ])assert.equal(compare(changed).status,1)
})

test('J06 · Cargo ve Finder varsayılan aynı derleme yollarını kullanır',()=>{
  const inspect=defaults=>{
    const env={...process.env}
    for(const [name,dir] of [['CARGO_HOME','.cargo'],['RUSTUP_HOME','.rustup']]){
      if(defaults)env[name]=join(homedir(),dir)
      else delete env[name]
    }
    const code="import {buildPaths} from './scripts/projects/distribution.mjs';console.log(JSON.stringify(buildPaths(process.cwd())))"
    const r=spawnSync(process.execPath,['--input-type=module','-e',code],{env,encoding:'utf8'})
    assert.equal(r.status,0,r.stderr)
    return JSON.parse(r.stdout)
  }
  assert.deepEqual(inspect(false),inspect(true))
})

test('J07 · oyun dağıtımında kişisel yolları gizle, Cargo ayarlarını değiştirme',t=>{
  const {path,write}=scratch(t)
  const name='İlk Oyun'
  write(name+'/file')
  const original={RUSTFLAGS:'-C opt-level=3'}
  const paths=buildPaths(path(name),path(name))
  assert.equal(paths.filter(p=>p===path(name)).length,1)
  const flags=distribution(paths,original).CARGO_ENCODED_RUSTFLAGS.split('\x1f')
  assert.deepEqual(flags.slice(0,2),['-C','opt-level=3'])
  assert(flags.includes('--remap-path-prefix='+path(name)+'=/luma/'+paths.indexOf(path(name))))
  assert.deepEqual(original,{RUSTFLAGS:'-C opt-level=3'})
  const encoded={...original,CARGO_ENCODED_RUSTFLAGS:'-C\x1flink-arg=some path'}
  assert.deepEqual(distribution(paths,encoded).CARGO_ENCODED_RUSTFLAGS.split('\x1f').slice(0,2),
    ['-C','link-arg=some path'])
  write('program',Buffer.from('\0'+path(name)+'/foo.rs\0'))
  assert.throws(()=>checkBuildPaths(path('program'),paths),/yerel yol/)
  write('program',Buffer.from('\0/luma/1/foo.rs\0'))
  checkBuildPaths(path('program'),paths)
})

test('J07 · tarayıcı galerisi CSS ve WASM türlerini, betikleri ve yolu doğrula',async t=>{
  const {path,write}=scratch(t)
  write('Web/gallery.css','body{}')
  write('Web/gallery.js')
  write('Web/game.wasm')
  write('Engine/readme')
  const server=await serve(path('Web'))
  t.after(()=>server.close())
  const url='http://127.0.0.1:'+server.address().port+'/'
  for (const [name,type] of [['gallery.css','text/css'],['gallery.js','text/javascript'],['game.wasm','application/wasm']]){
    const r=await fetch(url+name)
    assert.equal(r.status,200)
    assert.equal(r.headers.get('Content-Type').split(';')[0],type)
    assert.equal(r.headers.get('X-Content-Type-Options'),'nosniff')
    await r.text()
  }
  assert.equal((await fetch(url+'%2e%2e%2FEngine%2Freadme')).status,404)
})

test('J07 · wasm-bindgen sürümü şablon ve kilitle bire bir uyumlu', t=>{
  const {path,write}=scratch(t)
  const {core,wasm,preview}=versions()
  assert.equal(preview,core+'-preview.3.1')
  const guide=readFileSync(new URL('./preview/files/README.md',import.meta.url),'utf8')
  assert(guide.includes('cargo install wasm-bindgen-cli --version '+wasm+' --locked'))
  write('Cargo.toml','version = "'+core+'"')
  write('Cargo.lock','name = "wasm-bindgen"\nversion = "'+wasm+'"')
  write('scripts/projects/templates/Cargo.toml.in','wasm-bindgen = "=0.0.1"')
  assert.throws(()=>versions(path()),/farklı wasm-bindgen/)
})

test('J07 · güncellemeler eski arşivlere yazılmaz',()=>{
  const {core,preview}=versions()
  const kits=['1','2','3','3.1'].map(s=>evidenceFor(core+'-preview.'+s))
  assert.equal(kits.at(-1).version,preview)
  assert.deepEqual(kits.map(k=>k.path),['preview','preview-2','preview-3','preview-3/update'])
  assert.equal(new Set(kits.map(k=>k.flag)).size,kits.length)
  assert.deepEqual(kits.map(k=>k.rooms),[false,false,true,true])
  assert.throws(()=>evidenceFor(core+'-preview.3.1.1'),/Unknown preview/)
})

test('J07 · eski Rust araç zincirini derlemeden bildir',()=>{
  for(const version of ['1.89.0','',undefined])assert(!rustCompatible(version))
  for(const version of ['1.90.0','1.93.1','1.100.2-nightly'])assert(rustCompatible(version))
})

test('J07 · yalnız sürüm örneğinde sabit kimlik kullanılır, normal projelerin kayıtları ayrıdır',t=>{
  const {path}=scratch(t)
  const project=create(path('oyun'),'ts','Işık',{id:'luma-first-light-ts'})
  assert.equal(readProject(project.root).game.id,'luma-first-light-ts')
  const first=create(path('yeni'),'ts','Işık')
  const second=create(path('diger'),'ts','Işık')
  assert.notEqual(first.game.id,second.game.id)
  assert.notEqual(first.game.id,project.game.id)
  assert.throws(()=>create(path('yanlis'),'ts','Işık',{id:'../a'}),/kimliği/)
})

test('J07 · var olan arşivi, yan dosyayı ve bağlantıyı değiştirme',t=>{
  const {path,write}=scratch(t)
  write('Luma.zip')
  write('kit.zip.sha256')
  symlinkSync('yok',path('Mac'))
  for(const name of ['Luma','kit','Mac'])assert.throws(()=>destination(path(),name),/korunuyor/)
  assert.equal(readFileSync(path('Luma.zip'),'utf8'),'ok')
})

test('J07 · kişisel yol, gizli ayar ve sembolik bağlantılar dağıtıma giremez',t=>{
  const {path,write}=scratch(t)
  write('dep/binary',Buffer.from('abc\0/private/dev/.cargo/a\0def'))
  assert.throws(()=>manifest(path('dep'),['/private/dev']),/Yerel yol/)
  write('config/a/.env.local')
  assert.throws(()=>manifest(path('config')),/Dağıtıma/)
  write('source/src/a')
  symlinkSync('src',path('source/link'))
  assert.throws(()=>manifest(path('source')),/arşiv yolu/)
})

test('J07 · Türkçe adları kontrol et, eksik ve bozuk dosyaları bildir, kullanıcı dosyasına yazma',t=>{
  const {path,write}=scratch(t)
  const root=path('kit')
  write('kit/VERSION.json',JSON.stringify({preview:'dev',applications:[]}))
  copyFileSync(new URL('./preview/files/verify.mjs',import.meta.url),path('kit/verify.mjs'))
  for(const file of ['start.mjs','Web/index.html','Engine/LICENSE','Engine/Cargo.lock','Games/Kıyı Nöbeti/a'])write('kit/'+file)
  const sums=manifest(root)
  const run=(rows=sums)=>{
    write('kit/SHA256SUMS',rows)
    return spawnSync(process.execPath,['verify.mjs'],{cwd:root,encoding:'utf8'})
  }
  const ok=run()
  assert.equal(ok.status,0,ok.stderr)
  const hash=sums.slice(0,64)
  for (const bad of ['../outside','/tmp','a/./b','..\\a','Games//file']){
    assert.equal(run(sums+hash+'  '+bad+'\n').status,1)
  }
  assert.equal(run(sums+sums).status,1)
  write('kit/Web/index.html','özel')
  rmSync(path('kit/start.mjs'))
  const result=run()
  assert.equal(result.status,1)
  assert.match(result.stderr,/start.mjs/)
  assert.match(result.stderr,/Web\/index.html/)
  assert.equal(readFileSync(path('kit/Web/index.html'),'utf8'),'özel')
  write('kit/start.mjs')
  write('kit/Web/index.html')
  rmSync(path('kit/Engine/LICENSE'))
  write('outside')
  symlinkSync('../../outside',path('kit/Engine/LICENSE'))
  assert.equal(run().status,1)
})
