// Gerçek bir dış proje, üretim paketleri, iki gerçek zamanlı tur. GPU işlerini sırayla çalıştır.
import assert from 'node:assert/strict'
import {execFileSync,spawnSync} from 'node:child_process'
import {mkdtempSync,mkdirSync,readFileSync,readdirSync,realpathSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {engine,text,json} from '../projects/project.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {trail} from './create.mjs'
import {browser} from './browser.mjs'
import {report} from './report.mjs'

const hash=path=>sha(readFileSync(path))
function amount(dir) {
  return readdirSync(dir,{recursive:true,withFileTypes:true}).reduce((n,f)=>{
    assert(f.isDirectory()||f.isFile())
    return n+(f.isFile()?readFileSync(join(f.parentPath,f.name)).length:0)
  },0)
}
export function packageChecks(root,out) {
  const {id,title,assets}=JSON.parse(text(join(root,'Game.json')))
  const dist=join(root,'dist'), app=join(dist,title+'.app'), web=join(dist,'web')
  const res=join(app,'Contents/Resources'), binary=join(app,'Contents/MacOS/luma-player')
  assert.equal(text(join(res,'game-id.txt')),id)
  assert(text(join(web,'index.html')).includes('data-game-id="'+id+'"'))
  const script=hash(join(web,'game.js'))
  assert.equal(hash(join(res,'dist/game.js')),script)
  const files={}
  for(const file of new Set(assets.flatMap(a=>[a.path,a.license]).concat(['NOTICE.md']))) {
    files[file]=hash(join(root,file))
    for(const dir of [res,web]) assert.equal(hash(join(dir,file)),files[file])
  }
  for(const dir of [res,web]) assert.match(text(join(dir,'licenses/runtime.txt')),/Mozilla Public/)
  const wasm=join(web,'luma_bg.wasm')
  const probes=WebAssembly.Module.exports(new WebAssembly.Module(readFileSync(wasm)))
    .filter(e=>/diagnostic|game_snapshot|audio_trace|physics_trace/.test(e.name))
  assert.deepEqual(probes,[])
  execFileSync('codesign',['--verify','--deep','--strict',app])
  const cwd=mkdtempSync(join(tmpdir(),'luma-smoke-'))
  const home=join(cwd,'home')
  mkdirSync(home)
  const smoke=spawnSync(binary,['--smoke'],{cwd,timeout:90000,encoding:'utf8',env:{PATH:process.env.PATH,HOME:home,TMPDIR:cwd+'/'}})
  assert.equal(smoke.status,0,smoke.stderr)
  assert.match(smoke.stderr,/Luma \| Metal \| /)
  assert.match(smoke.stderr,/Luma \| Smoke \| 24/)
  assert.doesNotMatch(smoke.stderr,/Cannot load |RESOURCE_MISSING|MODEL_PREPARE|panicked/)
  const info={id,script,files,appBytes:amount(app),webBytes:amount(web),wasm:hash(wasm),binary:hash(binary),
    probes,smoke:24,signature:'ad hoc',platform:execFileSync('sw_vers',['-productVersion'],{encoding:'utf8'}).trim(),
    cpu:execFileSync('sysctl',['-n','machdep.cpu.brand_string'],{encoding:'utf8'}).trim()}
  writeFileSync(join(out,'packages.json'),json(info))
}

export function diagnostics(root,out) {
  const log=execFileSync(process.execPath,['luma.mjs','diagnose','--platform','both','--steps','40'],
    {cwd:root,encoding:'utf8',stdio:['ignore','pipe','inherit']})
  const results={}
  for(const row of log.trim().split('\n')) {
    const event=JSON.parse(row)
    const {platform,attempt,displayed,stale,projectId}=JSON.parse(text(join(root,event.file)))
    assert(!stale && event.status!=='error' && attempt.id===displayed.attempt)
    assert.equal(displayed.inventory.ui.focus,'play')
    const errors=attempt.issues.filter(i=>i.severity==='error')
    assert.deepEqual(errors,[])
    results[platform]={projectId,source:attempt.sourceSha256,frame:displayed.sha256,
      steps:displayed.steps,objects:displayed.inventory.objects.length,focus:displayed.inventory.ui.focus,
      issues:attempt.issues.map(({severity,code,path})=>({severity,code,path}))}
  }
  assert.equal(results.metal.source,results.web.source)
  writeFileSync(join(out,'diagnostics.json'),json(results))
}

export function metal(root,out,seconds) {
  const {title}=JSON.parse(text(join(root,'Game.json')))
  metalResources(join(root,'dist',title+'.app','Contents/Resources'),out,seconds)
}

// J07 exercises the resources of an already packaged game from its own kit.
export function metalResources(cwd,out,seconds) {
  const args=['--release','--locked','--example','trail_check','--features','diagnostics,audio-check']
  execFileSync('cargo',['build',...args],{cwd:engine,stdio:'inherit'})
  const target=JSON.parse(execFileSync('cargo',['metadata','--format-version=1','--no-deps','--locked'],{cwd:engine})).target_directory
  const exe=join(target,'release/examples/trail_check')
  execFileSync(exe,[resolve(out),String(seconds)],{cwd,stdio:'inherit',timeout:(2*seconds+360)*1000})
}

if(import.meta.main) {
  if(process.argv.length>3 || (process.argv[2] && process.argv[2]!=='--quick')) throw Error('npm run test:trail [-- --quick]')
  const seconds=process.argv[2]?0:600
  const work=realpathSync(mkdtempSync(join(tmpdir(),'luma-u05-')))
  const out=join(work,'proof')
  mkdirSync(out)
  console.log('U05 · '+work)
  const root=trail(join(work,'Kıyı Nöbeti'))
  diagnostics(root,out)
  execFileSync(process.execPath,['luma.mjs','package'],{cwd:root,stdio:'inherit'})
  packageChecks(root,out)
  metal(root,out,seconds)
  await browser(join(root,'dist/web'),out,seconds)
  report(out,seconds)
}
