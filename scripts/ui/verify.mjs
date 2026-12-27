// Tek makinede sırayla çalışır. Önceki proje ve kanıtları değiştirme.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {dirname,join} from 'node:path'
import {demo} from './create.mjs'
import {verify} from './browser.mjs'
import {webCost} from './cost.mjs'
import {engine,json,text} from '../projects/project.mjs'
import {sha} from '../diagnostics/compile.mjs'

function check(command,args,cwd=engine) {
  return execFileSync(command,args,{cwd,encoding:'utf8',stdio:['ignore','pipe','inherit']})
}

function recordDiagnostics(ts,proof) {
  const diagnosis=check(process.execPath,['luma.mjs','diagnose','--platform','both'],ts)
  for(const event of diagnosis.trim().split('\n').map(row=>JSON.parse(row))) {
    assert.equal(event.status,'ok')
    const path=join(ts,event.file)
    const data=JSON.parse(text(path))
    const out=join(proof,'diagnostics',event.platform)
    mkdirSync(out,{recursive:true})
    copyFileSync(path,join(out,'attempt-1.json'))
    for(const f of [data.attempt.api.file,data.displayed.png]) copyFileSync(join(dirname(path),f),join(out,f))
  }
}

// A TypeScript API change also requires a new catalogue and two fresh
// reports for the archived UI fixture. Keep historical package timings.
function refresh(work) {
  const {ts:{id}}=JSON.parse(text('output/ui/packages.json'))
  const ts=demo(join(work,'TS'),'ts','Fener Rotası',id)
  const proof=join(work,'proof')
  recordDiagnostics(ts,proof)
  for(const platform of ['metal','web']) {
    const dir=join(proof,'diagnostics',platform)
    const r=JSON.parse(text(join(dir,'attempt-1.json')))
    assert.equal(r.projectId,id)
    assert.equal(r.attempt.api.sourceSha256,JSON.parse(text('output/diagnostics/capabilities.json')).sha256)
    assert.equal(r.displayed.inventory.ui.focus,'play')
    assert.equal(r.displayed.sha256,sha(readFileSync(join(dir,r.displayed.png))))
  }
  console.log('UI02 · İki tanı kaydını ve görüntüleri incele · '+join(proof,'diagnostics'))
}

export async function exercise(work) {
  const proof = join(work,'proof')
  const apps = []
  const files = {}
  for(const lang of ['ts','rust']) {
    const root=join(work,lang==='ts'?'TS':'Rust')
    const game=JSON.parse(text(join(root,'Game.json')))
    const entry=lang==='ts'?'src/main.ts':'src/lib.rs'
    assert.equal(text(join(root,entry)),text(join(engine,'scripts/ui/demo.'+(lang==='ts'?'ts':'rs'))))
    assert.equal(game.title,'Fener Rotası')
    const {outputs:[app,web]}=JSON.parse(check(process.execPath,['luma.mjs','package'],root))
    apps.push(app)
    const wasm=join(web,lang==='ts'?'luma_bg.wasm':'game_bg.wasm')
    const names=WebAssembly.Module.exports(new WebAssembly.Module(readFileSync(wasm)))
    assert(!names.some(e=>/diagnostic|game_snapshot|audio_trace|physics_trace/.test(e.name)))
    const binary=join(app,'Contents/MacOS',lang==='ts'?'luma-player':game.id)
    const measure=file=>{const data=readFileSync(file); return {bytes:data.length,sha256:sha(data)}}
    files[lang]={id:game.id,binary:measure(binary),wasm:measure(wasm)}
    for(const dir of [web,join(app,'Contents/Resources')]) {
      const notices=text(join(dir,'licenses/runtime.txt'))
      assert.match(notices,/taffy v0\.12\.2/)
      assert.match(notices,/Ubuntu Font Licence/i)
      assert.doesNotMatch(notices,/egui-winit/)
    }
    if(lang==='ts') {
      const script=join(web,'game.js')
      assert.equal(measure(script).sha256,measure(join(app,'Contents/Resources/dist/game.js')).sha256)
      copyFileSync(script,join(root,'dist/game.js'))
    }
  }
  writeFileSync(join(proof,'packages.json'),json(files))
  writeFileSync(join(proof,'mac.tsv'),check('/bin/sh',['scripts/projects/check-mac.sh',...apps]))
  const ts=join(work,'TS')
  recordDiagnostics(ts,proof)
  check('cargo',['build','--release','--locked','--example','ui_check','--features','diagnostics'])
  console.log(check(join(engine,'target/release/examples/ui_check'),[proof],ts))
  for(const lang of ['ts','rust']) {
    const path=join(proof,lang+'-metal')
    const data=JSON.parse(text(path+'.json'))
    data.images={}
    for(const name of Object.keys(data.screens)) data.images[name]=sha(readFileSync(path+'-'+name+'.png'))
    writeFileSync(path+'.json',json(data))
  }
  await verify(work)
  await webCost(work)
  check('cargo',['build','--release','--locked','--lib','--target','wasm32-unknown-unknown'])
}

if (import.meta.main) {
  process.chdir(engine)
  const work=realpathSync(mkdtempSync(join(tmpdir(),'luma-ui02-')))
  console.log('UI02 · '+work)
  if (process.argv[2]==='--diagnostics-only') {
    refresh(work)
    process.exit(0)
  }
  const proof=join(work,'proof')
  mkdirSync(proof)
  demo(join(work,'TS'),'ts')
  demo(join(work,'Rust'),'rust')
  await exercise(work)
  execFileSync('cargo',['test','--release','--locked','--lib','ui::measure::overlay_cost','--','--ignored','--test-threads=1'],{
    env:{...process.env,LUMA_UI_COST:join(proof,'cost.tsv')},stdio:'inherit'})
  const audio=execFileSync('cargo',['test','--release','--locked','--lib','--features','audio-check','play::paused::menu_visibility','--','--ignored','--test-threads=1'],{encoding:'utf8'})
  assert.match(audio,/1 passed/)
  console.log(check(process.execPath,['scripts/ui/report.mjs',proof]))
  console.log('Görüntüleri incele · '+proof)
}
