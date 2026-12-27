// J06 · Yalnız burada oluşturulan güvenilir örnekleri derle ve çalıştır.
import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {chrome,play} from './browser.mjs'
import {engine,json,readProject,text} from './project.mjs'
import {serve} from './serve.mjs'

const games=[['ts','Kuzey Işığı'],['rust','Bakır Ada']]
const digest=path=>sha(readFileSync(path))
const same=(a,b)=>assert.deepEqual(a,b)
function run(cwd,program,args,env=process.env) {
  const r=spawnSync(program,args,{cwd,env,encoding:'utf8',timeout:2400000,maxBuffer:8*1024*1024})
  if(r.error)throw r.error
  assert.equal(r.status,0,r.stderr.slice(-2500)+'\n'+r.stdout.slice(-1500))
  return r
}

function summary(stderr,enabled) {
  assert.match(stderr,/Luma \| Smoke \| 24/)
  const result=stderr.match(/Frames \| rendered=(\d+) real=(\d+) generated=(\d+) submitted=(\d+) enabled=(true|false)/)
  assert(result,stderr)
  const [,rendered,real,generated,submitted,flag]=result
  same(+rendered,24)
  same(+real,24)
  same(+submitted,+real + +generated)
  if(!enabled)same(flag,'false')
  if(flag==='true')assert(+generated>0 && +generated<=22)
  else same(+generated,0)
  return {enabled:flag==='true',rendered:+rendered,real:+real,generated:+generated,submitted:+submitted}
}

function receipt(root,name) {
  return digest(join(root,'dist','.'+name+'.luma.json'))
}

async function testPackages(work,proof) {
  const rows=[]
  for(const [language,title] of games) {
    const root=join(work,title)
    const {game}=readProject(root)
    same(game.language,language)
    const app=title+'.app'
    const bundle=join(root,'dist',app)
    const mac=join(bundle,'Contents')
    const binary=textFromPlist(join(mac,'Info.plist'),'CFBundleExecutable')
    const playMac=join(mac,'MacOS',binary)
    run(root,'codesign',['--verify','--strict','--deep',bundle])
    const web=join(root,'dist/web')
    const wasm=readFileSync(join(web,language==='ts'?'luma_bg.wasm':'game_bg.wasm'))
    const exports=WebAssembly.Module.exports(new WebAssembly.Module(wasm)).map(e=>e.name)
    assert(!exports.some(x=>/diagnostic|editor|frame_gen|preview/i.test(x)),exports.join(' '))
    const names=readdirSync(join(root,'dist'),{recursive:true})
    assert(!names.some(n=>/Luma Editor|projects\/hub|\.ts$|Cargo\.toml|\.rs$|\.luma\/diagnostics/.test(n)))
    const sessions=readdirSync(join(root,'.luma/diagnostics'))
    same(sessions.length,1)
    const diagnostics={}
    for(const part of ['metal','web']) {
      const folder=join(root,'.luma/diagnostics',sessions[0],part)
      const d=JSON.parse(text(join(folder,'latest.json')))
      same(d.projectId,game.id)
      if(language==='ts'){
        same(d.attempt.status,'ok')
        const file=join(folder,d.displayed.png)
        same(digest(file),d.displayed.sha256)
        copyFileSync(file,join(proof,'ai02-'+part+'.png'))
        diagnostics[part]={kind:'frame',status:d.attempt.status,sha256:d.displayed.sha256}
      }else{
        same(d.kind,'cargo-check');same(d.status,'ok')
        diagnostics[part]={kind:d.kind,status:d.status}
      }
    }
    const server=await serve(web)
    const base=join(proof,language)
    let browser
    try {
      const url='http://127.0.0.1:'+server.address().port+'/'
      const raw=await chrome(run=>run('run-code','page=>('+play.toString()+')(page,'+JSON.stringify(url)+','+JSON.stringify(base)+',false)'))
      const match=raw.match(/J01-(\S+?)-end/)
      assert(match,raw.slice(0,300))
      browser=JSON.parse(decodeURIComponent(match[1]))
      same(browser.title.normalize('NFC'),title)
      assert(browser.requests.some(x=>x.endsWith('.wasm')))
      browser.start=digest(base+'-start.png')
      browser.move=digest(base+'-move.png')
      assert.notEqual(browser.start,browser.move)
    } finally {server.close()}
    console.log(language,'· WebGPU OK')
    const macModes=[]
    for(const fg of [false,true]){
      const args=fg?['--smoke','--frame-gen']:['--smoke']
      macModes.push(summary(run(work,playMac,args).stderr,fg))
    }
    console.log(language,'· Mac OK',macModes)
    const inventory=()=>[receipt(root,app),receipt(root,'web')]
    const before=inventory()
    const describe=()=>['Game.json','luma.mjs',language==='ts'?'src/main.ts':'src/lib.rs'].map(path=>digest(join(root,path)))
    const sources=describe()
    // Repeat with the project-local CLI. Every byte of the outputs is covered
    // by J01's receipts, including the locally signed macOS executable.
    run(root,process.execPath,['luma.mjs','package','--platform','both'])
    same(inventory(),before)
    const cli=summary(run(root,process.execPath,['luma.mjs','run','--smoke','--frame-gen']).stderr,true)
    same(describe(),sources)
    rows.push({title,language,id:game.id,browser,diagnostics,macModes,cli,receipts:before,sameCliPackages:true,sourcesPreserved:true})
    console.log(language,browser.chrome,macModes,cli)
  }
  writeFileSync(join(proof,'review.json'),json(rows))
}

function textFromPlist(file,key){
  const value=run(engine,'plutil',['-extract',key,'raw',file]).stdout.trim()
  assert.match(value,/^[\w-]+$/)
  return value
}

function check(proof) {
  const rows=JSON.parse(text(join(proof,'review.json')))
  same(rows.map(r=>[r.language,r.title]),games)
  for(const row of rows) {
    assert(row.sourcesPreserved && row.sameCliPackages)
    same(row.receipts.length,2)
    for (const hash of row.receipts)assert.match(hash,/^[a-f0-9]{64}$/)
    for (const state of [row.cli,...row.macModes]){
      same(state.real,24)
      same(state.rendered,24)
      same(state.real+state.generated,state.submitted)
      same(state.enabled,state.generated>0)
    }
    same(row.macModes[0].enabled,false)
    same(row.browser.errors,[])
    for(const part of ['metal','web']){
      const d=row.diagnostics[part]
      same(d.status,'ok')
      if(row.language==='ts')same(digest(join(proof,'ai02-'+part+'.png')),d.sha256)
      else same(d.kind,'cargo-check')
    }
    for(const at of ['start','move'])same(digest(join(proof,row.language+'-'+at+'.png')),row.browser[at])
    assert.notEqual(row.browser.start,row.browser.move)
  }
  console.log('J06 · TS ve Rust, 4 paket, 4 tanı, iki Mac modu ve WebGPU girişi doğrulandı.')
}

if(import.meta.main) {
  if(process.argv[2]==='--check')check('output/project-center')
  else {
    const tools=join(engine,'.tools/j06')
    mkdirSync(tools,{recursive:true})
    const work=mkdtempSync(join(tools,'verify-'))
    const proof=work+'-review'
    mkdirSync(proof)
    console.log('J06 ·',work)
    const result=run(engine,'cargo',['test','--locked','--release','--features','editor','--bin','luma-engine','projects::tests','--','--include-ignored','--nocapture','--test-threads=1'],
      {...process.env,LUMA_HUB_E2E:work,LUMA_HUB_CAPTURE:proof,
        LUMA_EDITOR_LAYOUT:join(work,'layout'),LUMA_EDITOR_EDITS:join(work,'changes'),
        LUMA_EDITOR_PROJECTS:join(proof,'private.json')})
    writeFileSync(join(work,'hub.log'),result.stdout+result.stderr)
    assert.match(result.stderr,/exclusive create and cancellation OK/)
    console.log('J06 · Native UI and CLI actions OK')
    await testPackages(work,proof)
    check(proof)
    console.log('İncele ·',proof)
  }
}

export {testPackages,check}
