import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {mkdtempSync,readFileSync,realpathSync,readdirSync,rmSync,writeFileSync,symlinkSync,mkdirSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import test from 'node:test'
import {dispatch,verify} from './hub.mjs'
import {create,engine,readProject,json,text} from './project.mjs'
import {publish,checkInputs} from './publish.mjs'
import {versions} from '../preview/doctor.mjs'

const version=versions().core
function scratch(t){
  const root=realpathSync(mkdtempSync(join(tmpdir(),'Luma J06 ')))
  t.after(()=>rmSync(root,{recursive:true,force:true}))
  return root
}
function tree(path){
  return readdirSync(path,{recursive:true,withFileTypes:true})
    .filter(e=>e.isFile()).map(e=>join(e.parentPath,e.name).slice(path.length+1)).sort()
}

test('J06 · TypeScript desteği yokken araç denetimi başarılı görünmez',()=>{
  const result=spawnSync(process.execPath,['--no-experimental-strip-types','scripts/projects/hub.mjs',
    JSON.stringify({task:'doctor',version})],{encoding:'utf8'})
  assert.equal(result.status,1)
  assert.match(result.stderr,/Use Node.js 22\.18/)
})

test('J06 · CLI ve proje merkezi aynı dosyaları, motor yolunu ve şemayı üretir',async t=>{
  const dir=scratch(t)
  for(const language of ['ts','rust']){
    const root=join(dir,'My Game '+language)
    const title='Gece Yolu'
    await dispatch({version,task:'create',template:'island',project:{title,path:root,language}})
    const opened=readProject(root)
    const cli=join(dir,'Terminal '+language)
    create(cli,language,title,{id:opened.game.id})
    assert.deepEqual(tree(root),tree(cli))
    for(const name of tree(root)) assert.deepEqual(readFileSync(join(root,name)),readFileSync(join(cli,name)),name)
    verify(opened,{...opened.game,path:root})
    const file=join(root,language==='ts'?'tsconfig.json':'Cargo.toml')
    const wrong=language==='ts'?json({compilerOptions:{paths:{luma:['./src/main.ts']}}})
      :text(file).replace(/luma-engine = .+/,'luma-engine = { path = "." }')
    writeFileSync(file,wrong)
    assert.throws(()=>verify(readProject(root),{...opened.game,path:root}),/farklı bir motora/)
    assert.equal(text(file),wrong)
  }
})

test('J06 · Açıkça seçilmiş başka motor konumu korunur. Sürüm veya kimlik uyuşmazlığında derleme yok',async t=>{
  const dir=scratch(t),root=join(dir,'Özel Oyun'),sdk=join(dir,'Benim Motorum')
  const {game}=create(root,'ts')
  const project={...game,path:root}
  symlinkSync(engine,sdk)
  const config=join(root,'tsconfig.json')
  const ts=JSON.parse(text(config))
  ts.compilerOptions.paths.luma=['../Benim Motorum/ts/engine.ts']
  writeFileSync(config,json(ts))
  verify(readProject(root),project)
  const request={version,project,task:'package',platform:'both'}
  const files=tree(root)
  await assert.rejects(dispatch({...request,version:'0.0.0'}),/version mismatch/)
  await assert.rejects(dispatch({...request,project:{...project,id:'other'}}),/identity changed/)
  await assert.rejects(dispatch({...request,frameGen:true}),/Invalid project operation/)
  assert.deepEqual(tree(root),files)
  assert.equal(text(config),json(ts))
  assert(!readdirSync(root).includes('dist'))
})

test('J06 · Başka bir düzenleyicide değişen kaynak yarım paket yayımlamaz',async t=>{
  const dir=scratch(t),root=join(dir,'New')
  const {game}=create(root,'ts')
  const dist=join(root,'dist')
  mkdirSync(dist)
  const output=(name,s,f=()=>{})=>[name,async d=>{mkdirSync(d);writeFileSync(join(d,'file'),s);f()}]
  await publish(dist,game.id,[output('web','old')])
  const file=join(root,'src/main.ts')
  const check=checkInputs(root)
  await assert.rejects(publish(dist,game.id,[output('web','new'),output('New.app','new',()=>{
    writeFileSync(file,'// saved in a second editor')
  })],check),/Project changed/)
  assert.equal(text(file),'// saved in a second editor')
  assert.equal(text(join(dist,'web/file')),'old')
  assert.deepEqual(readdirSync(dist).sort(),['.web.luma.json','web'])
})

test('J06 · Düzenlenebilir şablonlar iki dilde aynı belge ve taşınabilir varlıkları kurar',async t=>{
  const base=scratch(t)
  for(const [template,names] of [['studio',[]],['circuit',['coupe','kora']],['regent',['regent']],['pier',['vela']]]){
    let first
    for(const language of ['ts','rust']){
      const path=join(base,template+' '+language)
      const title='Pist ve Atölye '+language
      await dispatch({version,task:'create',template,project:{language,path,title}})
      const {game}=readProject(path)
      assert.equal(game.title,title)
      assert.equal(game.language,language)
      const crash=template==='regent'||template==='circuit'
      assert.deepEqual(game.scenes,crash?['main','impact']:['main'])
      if(crash){
        const other=JSON.parse(text(join(path,'scenes/impact.luma.scene.json')))
        assert(other.nodes.find(n=>n.id==='run-stop')?.body)
        assert.deepEqual(other.nodes.filter(n=>n.vehicle).map(n=>n.id),names)
        assert(game.input.throttle.some(x=>x.source==='PadRightTrigger'))
      }
      const scene=text(join(path,'scenes/main.luma.scene.json'))
      const assets=game.assets.map(a=>a.path).sort()
      first??={scene,assets}
      assert.deepEqual({scene,assets},first)
      const files=new Set(tree(path))
      for(const asset of game.assets){
        assert(files.has(asset.path) && files.has(asset.license))
        assert.doesNotMatch(asset.path,/\.(?:blend\d*|py|mp4|command)$/)
      }
      const doc=JSON.parse(scene)
      const cars=doc.nodes.filter(n=>n.vehicle)
      assert.deepEqual(cars.map(n=>n.id),names)
      for(const {vehicle:v} of cars){
        assert(v.damage.panels.length>0)
        for(const p of v.panels) assert(files.has(p.model))
        for(const k of ['idle','throttle','skid','impact'])assert(files.has(v.audio[k]))
        for(const k of ['brake','reverse'])assert(v.lamps[k].materials.length)
      }
      if(template==='regent'||template==='circuit'){
        const hints=language==='ts'?'src/hints.ts':'src/hints.rs'
        assert(files.has(hints))
        assert(text(join(path,hints)).includes('.bindings('))
      }
      if(template==='circuit'){
        assert(!Object.hasOwn(doc,'fog'))
        assert(files.has('assets/vehicles/ramp.glb') && files.has('assets/vehicles/checker.glb'))
        assert(!doc.nodes.some(n=>n.mesh?.model==='assets/vehicles/checker.glb'))
      }
      if(template==='pier'){
        assert.equal(doc.nodes.find(n=>n.camera).camera.style.preset,'line')
        assert(files.has('assets/pier/palm.glb') && files.has('licenses/vehicles.md'))
      }
      if(template==='regent'){
        assert.equal(doc.fog,false)
        assert.deepEqual(doc.nodes.map(n=>n.id),['regent','camera','sun','grid'])
        assert(files.has('assets/vehicles/checker.glb'))
        assert(!assets.some(p=>/\/(ramp|hills|asphalt|tribune|rail|mast)\.glb$/.test(p)))
        const {panels,instruments}=cars[0].vehicle
        assert.equal(panels.filter(p=>p.angleDeg).length,6)
        assert.equal(panels.filter(p=>p.upperModel).length,4)
        for(const dial of ['steeringWheel','speedometer','selector'])assert(files.has(instruments[dial].model))
        assert(files.has('assets/vehicles/regent/honeycomb.glb'))
        const code=text(join(path,language==='ts'?'src/main.ts':'src/lib.rs'))
        assert.match(code,/\.panel\(/)
      }
    }
  }
})

test('J06 · Hazır oyunlar geçerli dil, yerel kaynak ve lisanslarıyla kurulabilir',async t=>{
  const base=scratch(t)
  for(const [template,language] of [['lamp','ts'],['lamp','rust'],['shore','ts'],['rooms','ts'],['rooms','rust']]){
    const path=join(base,template+' '+language)
    const title='Yolcu '+language
    await dispatch({version,task:'create',template,project:{language,path,title}})
    const {game}=readProject(path)
    assert.equal(game.title,title)
    assert.equal(game.language,language)
    assert(game.assets.length)
    for(const row of game.assets) assert(readFileSync(join(path,row.license)).length>30)
    if(template==='rooms'){
      const rust=language==='rust'
      const code=readFileSync(join(path,rust?'src/rooms.rs':'src/rooms.ts'),'utf8')
      assert.equal(game.assets.length,29)
      assert.match(code,/listening-room/)
      assert.doesNotMatch(code,/\.\.\/ts\/engine/)
      const help=readFileSync(join(path,'README.md'),'utf8')
      assert(help.includes(rust?'src/lib.rs':'src/main.ts'))
      assert(!help.includes(rust?'src/main.ts':'src/lib.rs'))
      if(rust){
        assert.equal(code.match(/scene\.place\(/g).length,64)
        assert.equal(code.match(/scene\.lamp\(/g).length,18)
        assert.equal(code.match(/\.shadow\(true\)/g).length,6)
      }
    }
  }
  await assert.rejects(dispatch({version,task:'create',template:'shore',project:{language:'rust',path:join(base,'bad'),title:'Invalid'}}),/template/)
})

test('H14 · MetalFX seçeneği yalnız Mac çalıştırmayı etkiler',()=>{
  for(const args of [['run','--platform','web'],['diagnose'],['package'],['create','--lang','ts']]){
    const result=spawnSync(process.execPath,['scripts/luma.mjs',...args,'--frame-gen'],{encoding:'utf8'})
    assert.equal(result.status,1)
    assert.match(result.stderr,/--frame-gen/)
  }
})
