// Yalnız güvendiğiniz, build.mjs ile yerelde hazırladığınız arşivle çalıştırın.
// Ana dizindeki oyunlara veya kurulu uygulamalara yazma. Her adım yeni açılan kopyayı kullanır.
import assert from 'node:assert/strict'
import {execFileSync,spawnSync} from 'node:child_process'
import {accessSync,constants,copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {pathToFileURL} from 'node:url'
import {createHash} from 'node:crypto'
import {basename,delimiter,dirname,join,resolve} from 'node:path'
import {engine,json,text} from '../projects/project.mjs'
import {shaFile} from './build.mjs'
import {web} from './browser.mjs'
import {background} from '../projects/background.mjs'
import {versions} from './doctor.mjs'
import {evaluate,evidenceFor} from './report.mjs'
import {payload} from './payload.mjs'

const run=(cwd,file,args,extra={})=>execFileSync(file,args,{cwd,encoding:'utf8',stdio:['ignore','pipe','inherit'],...extra}).trim()
const read=path=>JSON.parse(text(path))
const node=(cwd,...args)=>run(cwd,process.execPath,args)
const version=versions()
function mac(root,out,info) {
  const apps={}
  for(const path of info.applications) {
    const dir=join(root,path,'Contents')
    const get=key=>run(dir,'plutil',['-extract','CFBundle'+key,'raw','Info.plist'])
    const binary=join(dir,'MacOS',get('Executable'))
    const arch=run(dir,'lipo',['-archs',binary])
    const icon=get('IconFile')
    const resource=name=>join(dir,'Resources',name)
    assert(statSync(resource(icon)).size>1000)
    assert.match(text(resource('licenses/runtime.txt')),/Mozilla Public License/)
    const meta={arch,icon,version:get('ShortVersionString'),id:get('Identifier')}
    if(path==='Mac/Luma Editor.app') {
      const home=join(out,'editor-home')
      mkdirSync(home)
      for(const lang of ['tr','en']){
        const capture=join(out,'editor-'+lang+'.png')
        run(home,binary,['--scene',lang==='tr'?'loft':'listening','--panel','--capture',capture],{timeout:120000,
          env:{PATH:'/usr/bin:/bin:/usr/sbin:/sbin',HOME:home,LUMA_EDITOR_LANG:lang,
            LUMA_EDITOR_PROJECTS:join(home,'recents.json'),LUMA_EDITOR_LAYOUT:join(home,'layout'),LUMA_EDITOR_EDITS:join(home,'edits')}})
        assert(statSync(capture).size>100000)
        const projects=join(out,'projects-'+lang+'.png')
        run(home,binary,['--projects','--capture',projects],{timeout:120000,
          env:{PATH:'/usr/bin:/bin:/usr/sbin:/sbin',HOME:dirname(root),LUMA_EDITOR_LANG:lang,LUMA_EDITOR_LAYOUT:join(home,'layout'),
            LUMA_EDITOR_PROJECTS:join(home,'recents.json'),LUMA_EDITOR_EDITS:join(home,'edits')}})
        assert(statSync(projects).size>100000)
        assert(!existsSync(join(home,'recents.json')),'Opening the center must not persist the shipped games')
      }
      assert.match(text(resource('Editor-Licenses.txt')),/egui-winit/)
      meta.captures=['tr','en']
      meta.projects=['tr','en']
      const launch=run(home,'swift',[join(engine,'scripts/preview/launch.swift'),join(root,path),home],{timeout:120000})
      assert.equal(launch,'Luma Editor | LaunchServices | Ready | Closed')
      meta.launch=launch
    }
    apps[path]=meta
  }
  const games=Object.values(info.projects).map(p=>p.mac)
  const smoke=run(root,'/bin/sh',[join(engine,'scripts/projects/check-mac.sh'),...games],{timeout:400000})
  const [columns,...rows]=smoke.split('\n').map(s=>s.split('\t'))
  assert.equal(games.length,5)
  assert.equal(rows.length,games.length)
  for(const [i,row] of rows.entries()) {
    const result=Object.fromEntries(columns.map((k,j)=>[k,row[j]]))
    const app=apps[games[i]]
    assert.equal(app.id,result.bundle)
    app.smoke=result
    const parts=join(root,games[i],'Contents')
    const exe=run(parts,'plutil',['-extract','CFBundleExecutable','raw','Info.plist'])
    const played=spawnSync(join(parts,'MacOS',exe),['--smoke','--frame-gen'],{
      cwd:out,env:{...process.env,HOME:join(out,'editor-home')},timeout:120000,encoding:'utf8'})
    assert.equal(played.status,0,played.stderr)
    const m=played.stderr.match(/Frames \| rendered=(\d+) real=(\d+) generated=(\d+) submitted=(\d+) enabled=(true|false)/)
    assert(m,played.stderr)
    app.frameGen={rendered:+m[1],real:+m[2],generated:+m[3],submitted:+m[4],enabled:m[5]==='true'}
  }
  // LaunchServices üzerinden arka planda açılış istemi. Görünür pencere
  // gerektirmeden 24 gerçek Metal sunumu tamamlanmalı.
  const app=info.projects.shore.mac
  apps[app].backgroundLaunch=background(join(root,app)).frames
  return apps
}

// Exercise the bundled SDK without loading any code from a personal project.
// Keep created games next to the extracted kit to test external projects too.
async function templates(sdk,out,version) {
  const parent=realpathSync(mkdtempSync(join(out,'Luma Games ')))
  const tool=request=>node(sdk,'scripts/projects/hub.mjs',JSON.stringify({version,...request}))
  tool({task:'doctor'})
  const records=[]
  const ids=new Set()
  for(const [template,language] of [['island','ts'],['island','rust'],['lamp','ts'],['lamp','rust'],['shore','ts'],['rooms','ts'],['rooms','rust']]) {
    const path=join(parent,template+' '+language)
    const title='Örnek '+template+' '+language
    tool({task:'create',template,project:{path,title,language}})
    const game=read(join(path,'Game.json'))
    assert.equal(game.title,title)
    assert.equal(game.schema,1)
    assert.equal(game.language,language)
    assert(game.id && !ids.has(game.id))
    ids.add(game.id)
    const entry=join(path,language==='rust'?'src/lib.rs':'src/main.ts')
    assert(statSync(entry).size>50)
    assert(statSync(join(path,'luma.mjs')).isFile())
    if(template!=='island') assert(game.assets.length>0)
    for(const row of game.assets) {
      assert(statSync(join(path,row.path)).size>0)
      assert(text(join(path,row.license)).length>30)
    }
    const record={template,language,assets:game.assets.length,entry:await shaFile(entry)}
    if(template==='rooms'){
      const layout=join(path,language==='rust'?'src/rooms.rs':'src/rooms.ts')
      assert.equal(game.assets.length,29)
      assert.match(text(layout),/listening-room/)
      record.layout=await shaFile(layout)
    }
    records.push(record)
  }
  console.log('J06 · 7 external projects created with the unpacked engine')
  return records
}

async function develop(root,out,info) {
  const sdk=join(root,'Engine')
  // Derleme ve kabul, projede kurulu aynı wasm-bindgen aracını bulabilmeli.
  if(existsSync(join(engine,'.tools/wasm-bindgen')))process.env.PATH=join(engine,'.tools')+delimiter+process.env.PATH
  const doctor=JSON.parse(node(sdk,'scripts/preview/doctor.mjs'))
  assert.deepEqual(doctor.issues,[])
  run(sdk,'npm',['ci','--ignore-scripts','--no-audit','--no-fund'])
  const created=await templates(sdk,out,doctor.core)
  const {connect}=await import(pathToFileURL(join(sdk,'scripts/mcp/client.mjs')))
  run(sdk,'cargo',['fetch','--locked','--target','aarch64-apple-darwin','--target','wasm32-unknown-unknown'])
  const diagnostics={},starts={}
  for(const [short,project] of Object.entries(info.projects)) {
    const cwd=join(root,project.path)
    const game=read(join(cwd,'Game.json'))
    assert.equal(game.id,project.projectId)
    assert.equal(game.language,project.language)
    const log=node(cwd,'luma.mjs','diagnose','--platform','both')
    const results={}
    for(const event of log.split('\n').map(row=>JSON.parse(row))) {
      assert.equal(event.projectId,game.id)
      const data=read(join(cwd,event.file))
      const lang=game.language
      const record={status:event.status,kind:lang==='rust'?'cargo-check':'frame'}
      if(lang==='rust') {
        assert.equal(data.kind,'cargo-check')
        assert.equal(data.frame,null)
        record.issues=data.issues.map(i=>i.code)
      } else {
        assert.equal(data.stale,false)
        assert.equal(data.attempt.id,data.displayed.attempt)
        const frame=join(cwd,dirname(event.file),data.displayed.png)
        assert.equal(await shaFile(frame),data.displayed.sha256)
        copyFileSync(frame,join(out,'diagnose-'+short+'-'+event.platform+'.png'))
        record.issues=data.attempt.issues.map(i=>i.code)
        record.objects=data.displayed.inventory.objects.length
        record.frame=data.displayed.sha256
      }
      results[event.platform]=record
    }
    // Use the actual unpacked stdio server and SDK. Check that a CLI
    // diagnostic is visible, including the Rust build-only case.
    const api=await connect(['--project',cwd])
    try{
      for(const platform of ['metal','web']){
        const record=results[platform],image=game.language==='ts'
        const snap=await api.call('snapshot',{platform,image})
        assert.equal(snap.status,record.status)
        if(image){
          const png=await api.call('image',{pin:snap.pin})
          assert.equal(createHash('sha256').update(png.bytes).digest('hex'),record.frame)
          assert.equal(snap.counts.objects,record.objects)
          record.mcp='frame'
        }else{
          assert.equal(snap.frame,null)
          record.mcp='cargo-check'
        }
      }
    }finally{await api.close()}
    diagnostics[short]=results
    console.log('SDK · '+project.title+' · '+Object.keys(results).join(' / '))
  }
  // Aynı kaynak kopyası, paketlenmiş uygulamalar olmadan da iki dilde çalışmalı.
  for(const [key,project] of Object.entries(info.projects)) {
    const result=spawnSync(process.execPath,['luma.mjs','run','--smoke'],{
      cwd:join(root,project.path),encoding:'utf8',timeout:480000,maxBuffer:8<<20,
    })
    const output=result.stdout+'\n'+result.stderr
    assert.equal(result.status,0,output.slice(-1600))
    assert.match(output,/^Luma \| Metal \| /m)
    assert.match(output,/^Luma \| Smoke \| 24$/m)
    assert.doesNotMatch(output,/Cannot load |RESOURCE_MISSING|MODEL_PREPARE|panicked/)
    starts[key]={language:project.language,backend:'Metal',frames:24}
    console.log('CLI · '+project.title+' · 24')
  }
  return {doctor,diagnostics,starts,templates:created}
}

async function route(root,out,game) {
  // Both helpers come from the unpacked SDK. Save data is isolated by
  // trail_check and by a new browser context, never by changing existing saves.
  const load=file=>import(pathToFileURL(join(root,'Engine/scripts/trail',file)))
  const {metalResources}=await load('verify.mjs')
  const {browser}=await load('browser.mjs')
  const {checkWalk}=await load('report.mjs')
  const proof=join(out,'route')
  metalResources(join(root,game.mac,'Contents/Resources'),proof,0)
  await browser(join(root,game.web),proof,0)
  const result={}
  for(const platform of ['metal','web']){
    const trace=read(join(proof,platform+'.json'))
    const run=checkWalk(trace,platform==='web',0)
    assert.equal(run.rounds,1)
    result[platform]=run
    console.log('U05 · '+platform+' · '+run.steps+' steps')
  }
  return result
}

async function accept(archive) {
  const candidate=basename(archive).match(/^Luma-(.+)-macos-arm64\.zip$/)?.[1]
  const kit=evidenceFor(candidate)
  assert(kit.rooms&&candidate.startsWith(version.core+'-preview.'),'Use the matching preview acceptance script')
  const name='Luma-'+candidate+'-macos-arm64'
  const digest=await shaFile(archive)
  assert.equal(text(archive+'.sha256'),digest+'  '+name+'.zip\n')
  const out=realpathSync(mkdtempSync(join(tmpdir(),'luma-j07-review-')))
  console.log('J07 · '+out)
  const work=join(out,'Açılış Örneği')
  mkdirSync(work)
  const root=join(work,name)
  run(work,'ditto',['-x','-k',archive,work])
  const sdk=join(root,'Engine')
  for(const dir of ['.git','target','node_modules','.tools','dist'])assert(!existsSync(join(sdk,dir)))
  accessSync(join(root,'Play Web.command'),constants.X_OK)
  const verification=node(root,'verify.mjs')
  console.log(verification)
  const info=read(join(root,'VERSION.json'))
  assert.equal(info.preview,kit.version)
  assert.match(info.source,/^[a-f0-9]{40}$/)
  assert.equal(run(engine,'git',['rev-parse','--verify',info.source+'^{commit}']),info.source)
  const guide=text(join(root,'README.md'))
  assert.equal(guide.split('](Engine/scripts/mcp/README.md)').length,3)
  accessSync(join(root,'Engine/scripts/mcp/README.md'),constants.R_OK)
  const gallery=text(join(root,'Web/index.html'))
  assert(gallery.includes(info.repository))
  assert(gallery.includes('/blob/'+info.source+'/scripts/trail/src/main.ts'))
  assert.doesNotMatch(gallery,/__(SOURCE|REPO|VERSION)__/)
  // Geçici kopyadaki yanlış bir tek baytı algıla.
  const target=join(root,'Web/gallery.css')
  const clean=readFileSync(target)
  const dirty=Buffer.from(clean)
  dirty[0]^=1
  writeFileSync(target,dirty)
  const check=spawnSync(process.execPath,['verify.mjs'],{cwd:root,encoding:'utf8'})
  assert.equal(check.status,1)
  assert.match(check.stderr,/Web\/gallery.css/)
  writeFileSync(target,clean)
  assert.equal(node(root,'verify.mjs'),verification)
  const base={preview:info.preview,source:info.source,zipBytes:statSync(archive).size,sha256:digest,verification,
    macOS:run(root,'sw_vers',['-productVersion']),cpu:run(root,'sysctl',['-n','machdep.cpu.brand_string']),
    alteredFileRejected:true}
  const catalogue=read(join(sdk,'src/editor/previews/models.json'))
  node(sdk,'scripts/editor-cards.mjs','--check')
  base.cards=catalogue.items.length
  if(kit.version==='0.1.0-preview.3.1'){
    const rooms=catalogue.items.filter(item=>item.view)
    assert.deepEqual(rooms.map(r=>r.path).sort(),['garden-room','listening-room'].map(id=>'assets/interiors/'+id+'.glb'))
    for(const room of rooms)assert(room.tr&&room.en&&room.view.fov>0)
  }
  base.payload=await payload(root,info)
  base.apps=mac(root,out,info)
  base.web=await web(root,out)
  writeFileSync(join(out,'players.json'),json(base))
  Object.assign(base,await develop(root,out,info))
  base.route=await route(root,out,info.projects.shore)
  assert.equal(node(root,'verify.mjs'),verification)
  writeFileSync(join(out,'review.json'),json(base))
  await evaluate(out)
  rmSync(work,{recursive:true,force:true})
  console.log('J07 · Görüntüleri inceleyin · '+out)
}
if(process.argv.length!==3)throw Error('npm run test:preview -- ARŞİV.zip')
await accept(resolve(process.argv[2]))
