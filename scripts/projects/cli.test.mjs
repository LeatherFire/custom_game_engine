import assert from 'node:assert/strict'
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs'
import {request} from 'node:http'
import {tmpdir} from 'node:os'
import {dirname,join,resolve} from 'node:path'
import test from 'node:test'
import {compile} from '../diagnostics/compile.mjs'
import {packageIssues} from '../diagnostics/session.mjs'
import {builtFile} from './build.mjs'
import {create,engine,json,readProject,text} from './project.mjs'
import {publish} from './publish.mjs'
import {serve} from './run.mjs'

function scratch(t) {
  const dir = realpathSync(mkdtempSync(join(tmpdir(),'Luma Ölçüm ')))
  t.after(() => rmSync(dir,{recursive:true,force:true}))
  return dir
}
function write(path,data) {
  mkdirSync(dirname(path),{recursive:true})
  writeFileSync(path,data)
  return path
}

test('J01 · Ayrı bir TS projesi Türkçe adla açılır, tekrar oluşturma kullanıcı kodunu korur', t => {
  const dir = join(scratch(t),'Küçük Ada')
  mkdirSync(dir)
  const project = create(dir,'ts','Işıklı Kıyı')
  assert.deepEqual(readProject(dir),project)
  assert.equal(project.game.title,'Işıklı Kıyı')
  assert.equal(project.game.language,'ts')
  const walker='assets/animation/walker.glb', license='licenses/walker.md'
  assert.deepEqual(project.game.assets,[{path:walker,license}])
  assert.match(text(join(dir,license)),/MPL 2.0/)
  assert.deepEqual(readFileSync(join(dir,walker)),readFileSync(join(engine,walker)))
  const config = JSON.parse(text(join(dir,'tsconfig.json')))
  assert.equal(resolve(dir,config.compilerOptions.paths.luma[0]),join(engine,'ts/engine.ts'))
  const entry = join(dir,'src/main.ts')
  assert.match(text(entry),/from 'luma'/)
  write(entry,'// Bana ait')
  assert.throws(() => create(dir,'ts'),/boş değil/)
  assert.equal(text(entry),'// Bana ait')
  assert.deepEqual(readProject(dir),project)
})

test('J01 · Motor klasöründen başlatılan tanı, proje içindeki göreli luma yolunu kullanır', async t => {
  mkdirSync(join(engine,'.tools'),{recursive:true})
  const root=mkdtempSync(join(engine,'.tools/j01-'))
  t.after(()=>rmSync(root,{recursive:true,force:true}))
  create(root,'ts','Kıyı')
  const result=await compile(root,'src/main.ts')
  assert.deepEqual(result.issues,[])
  assert.equal(result.source.includes(engine),false)
  assert.ok(result.files.some(f=>f.file==='ts/engine.ts'))
})

test('J01 · Bağlantı hedefinde proje oluşturmaz, hatalı bildirimi veya bağlı çıktıyı açmaz', t => {
  const dir = scratch(t)
  const root = join(dir,'Çam Adası')
  const link = join(dir,'Kısayol')
  mkdirSync(root)
  symlinkSync(root,link)
  assert.throws(() => create(link,'ts'))
  assert.deepEqual(readdirSync(root),[])
  const {game} = create(root,'ts')
  assert.throws(() => readProject(link))
  for (const bad of [{schema:2},{id:'../dışarı'},{language:'js'},{title:'../Oyun'},{assets:null}]) {
    write(join(root,'Game.json'),json({...game,...bad}))
    assert.throws(() => readProject(root))
  }
  write(join(root,'Game.json'),json(game))
  symlinkSync(dir,join(root,'.luma'))
  assert.throws(() => readProject(root),/\.luma/)
})

test('J01 · Cargo bildirimi eski oyuncuyu seçmez, yabancı hedefi ve deney özelliklerini reddeder', t => {
  const cwd = scratch(t)
  const target = join(cwd,'target')
  const info = {cwd,target,bin:'oyun',lib:'ada'}
  const old = write(join(target,'release/oyun'),'eski')
  const current = write(join(target,'aarch64-apple-darwin/release/oyun'),'güncel')
  const wasm = write(join(target,'wasm32-unknown-unknown/release/ada.wasm'),'web')
  const runtime = {reason:'compiler-artifact',manifest_path:join(engine,'Cargo.toml'),features:[],
    target:{src_path:join(engine,'src/lib.rs'),name:'luma_engine',kind:['cdylib','rlib']}}
  const app = {reason:'compiler-artifact',manifest_path:join(cwd,'Cargo.toml'),
    target:{name:'oyun',kind:['bin']},executable:current}
  const web = {...app,target:{name:'ada',kind:['cdylib','rlib']},filenames:['ada.rlib',wasm]}
  const cargo = (...rows) => rows.map(r => JSON.stringify(r)).join('\n')
  assert.equal(builtFile(info,'metal',cargo(runtime,app)),current)
  assert.equal(builtFile(info,'web',cargo(runtime,web)),wasm)
  assert.throws(() => builtFile(info,'metal',cargo(app)))
  assert.throws(() => builtFile(info,'metal',cargo(runtime,{...app,executable:join(cwd,'oyun')})))
  assert.throws(() => builtFile(info,'metal',cargo(runtime,{...app,manifest_path:'başka/Cargo.toml',executable:old})))
  for (const feature of ['diagnostics','editor','live-check']) {
    const unsafe = {...runtime,features:[feature]}
    assert.throws(() => builtFile(info,'web',cargo(runtime,unsafe,web)),/deney/)
  }
})

test('J01 · AI02 yerel model, yan dosya ve sesin paketteki karşılığını sınar', t => {
  const {root,game} = create(join(scratch(t),'Şelale'),'ts')
  const model = 'assets/taş.gltf', bin = 'assets/taş.bin', sound = 'assets/su.wav'
  const license = 'licenses/telif.md'
  write(join(root,model),json({asset:{version:'2.0'},buffers:[{uri:'taş.bin'}]}))
  write(join(root,bin),'tampon')
  write(join(root,sound),'ses')
  write(join(root,license),'Özgün deneme')
  const inventory = {models:[{inputs:[{path:model},{path:bin}]}],sounds:[{path:sound},{path:sound}]}
  const issues = packageIssues(root,game,inventory)
  assert.deepEqual(issues.map(i => i.path).sort(),[model,bin,sound].sort())
  assert.ok(issues.every(i => i.code === 'ASSET_UNLISTED' && i.severity === 'error'))
  write(join(root,'Game.json'),json({...game,assets:[{path:model,license},{path:sound,license}]}))
  assert.deepEqual(packageIssues(root,game,inventory),[])
  assert.equal(packageIssues(root,{...game,id:'başka'},inventory)[0].code,'PROJECT_CHANGED')
})

test('J01 · İkinci hedef başarısızsa her iki paket korunur, sonradan değişen içerik ezilmez', async t => {
  const dist = scratch(t)
  const app = 'Göl.app'
  const build = value => dir => write(join(dir,'oyun'),value)
  const first = [[app,build('Mac')],['web',build('Web')]]
  await publish(dist,'ilk',first)
  const files = () => [app+'/oyun','web/oyun','.'+app+'.luma.json','.web.luma.json'].map(p => text(join(dist,p)))
  const original = files()
  await assert.rejects(publish(dist,'başka',first),/Mevcut çıktı/)
  await assert.rejects(publish(dist,'ilk',[[app,build('yeni')],['web',() => { throw Error('web hatası') }]]),/web hatası/)
  assert.deepEqual(files(),original)
  // Web paketi hazırlanırken kullanıcı eski web çıktısına yazıyor. İlk taşıma da geri alınmalı.
  const concurrent = dir => {
    build('yeni')(dir)
    write(join(dist,'web/oyun'),'kullanıcı')
  }
  await assert.rejects(publish(dist,'ilk',[[app,build('yeni')],['web',concurrent]]),/Mevcut çıktı/)
  await assert.rejects(publish(dist,'ilk',first),/Mevcut çıktı/)
  assert.deepEqual(files(),original.with(1,'kullanıcı'))
  assert.equal(readdirSync(dist).length,4)
})

test('J01 · Yerel sunucu yalnız hazırlanan dizinden okur', async t => {
  const root = scratch(t)
  const web = join(root,'web')
  write(join(web,'index.html'),'oyun')
  write(join(web,'assets/Çam Gölü.bin'),'veri')
  write(join(root,'src/main.ts'),'özel')
  symlinkSync(join(root,'src'),join(web,'link'))
  const server = await serve(web)
  t.after(() => new Promise(resolve => server.close(resolve)))
  const {port} = server.address()
  // URL ayrıştırıcısı üst dizinleri istek öncesinde sadeleştirmesin.
  const fetch = (path,options={}) => new Promise((resolve,reject) => {
    request({host:'127.0.0.1',port,path,...options},res => {
      let body = ''
      res.on('data',chunk => { body += chunk })
      res.on('end',() => resolve([res.statusCode,body]))
    }).on('error',reject).end()
  })
  assert.deepEqual(await fetch('/'),[200,'oyun'])
  assert.deepEqual(await fetch(encodeURI('/assets/Çam Gölü.bin')),[200,'veri'])
  assert.deepEqual(await fetch('/',{method:'HEAD'}),[200,''])
  assert.deepEqual(await fetch('/',{method:'POST'}),[405,''])
  assert.deepEqual(await fetch('/',{headers:{host:'example.invalid'}}),[404,''])
  for (const path of ['/../src/main.ts','/%2e%2e%2fsrc/main.ts','/link/main.ts','/%zz']) {
    assert.deepEqual(await fetch(path),[404,''])
  }
})
