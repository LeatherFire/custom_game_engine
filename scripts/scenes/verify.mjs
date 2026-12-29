// UI07 · Editing, persistence, both J01 players, AI02 and opt-in MCP.
// Work only under a fresh directory, never in a developer's game.
import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,symlinkSync,unlinkSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {createStudio} from './create.mjs'
import {inspect} from './mcp.mjs'
import {refresh} from './reload.mjs'
import {sha} from '../diagnostics/compile.mjs'
import {engine,readProject,json,text} from '../projects/project.mjs'
import {resources,validateScenes,sceneFile} from '../projects/resources.mjs'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/run.mjs'

export const digest=p=>sha(readFileSync(p))
export const load=p=>JSON.parse(text(p))
export const save=(p,obj)=>writeFileSync(p,json(obj))
export const run=(cwd,command,args,env={})=>{
  console.log('·',command,...args.slice(0,7))
  const result=spawnSync(command,args,{cwd,env:{...process.env,...env},encoding:'utf8',stdio:['ignore','pipe','pipe'],
    maxBuffer:16*1024*1024,timeout:1200000})
  if(result.status!==0)throw result.error??Error([result.stdout,result.stderr].join('\n').slice(-2800))
  return result
}
export function fixture(where,name){
  mkdirSync(join(engine,'.tools'),{recursive:true})
  const work=where?resolve(where):mkdtempSync(join(engine,'.tools',name+'-'))
  if(where)mkdirSync(work)
  const proof=join(work,'proof')
  mkdirSync(proof)
  console.log(name,work)
  return {work,proof,env:{LUMA_EDITOR_LAYOUT:join(work,'layout.json'),LUMA_EDITOR_EDITS:join(work,'edits'),
    LUMA_EDITOR_PROJECTS:join(work,'projects.json')}}
}

export async function distribution(root,proof,lang){
  const {game}=readProject(root)
  const doc=load(join(root,sceneFile('main')))
  const expected=digest(join(root,sceneFile('main')))
  assert.equal(lang,game.language)
  const runGame=(...args)=>run(root,process.execPath,['luma.mjs',...args]).stdout
  const diagnostic=runGame('diagnose','--platform','both')
  const rows=diagnostic.split('\n').filter(s=>s.startsWith('{')).map(s=>JSON.parse(s))
  assert.deepEqual(rows.map(r=>r.platform).sort(),['metal','web'])
  const checks={}
  for(const r of rows){
    const file=join(root,r.file),log=load(file)
    assert(['ok','warning'].includes(r.status))
    assert(!r.issues.some(i=>i.severity==='error'))
    checks[r.platform]={status:r.status,codes:[...new Set(r.issues.map(i=>i.code))]}
    if(lang==='ts'){
      assert(!log.stale && log.displayed.attempt===1 && log.displayed.steps===8)
      assert(log.attempt.files.some(f=>f.file===sceneFile('main')&&f.sha256===expected))
      const image=join(dirname(file),log.displayed.png)
      assert.equal(digest(image),log.displayed.sha256)
      copyFileSync(image,join(proof,'ai02-'+r.platform+'.png'))
      const inv=log.displayed.inventory
      assert.equal(inv.documents[0].nodes.length,doc.nodes.length)
      const models=new Map()
      for(const {vehicle:v} of doc.nodes){
        if(!v)continue
        const cluster=v.instruments
        for(const file of [v.chassis,cluster?.steeringWheel?.model,cluster?.speedometer?.model,
          cluster?.selector?.model,...(v.panels??[]).flatMap(p=>[p.model,p.upperModel]),...v.wheels.flatMap(w=>[w.model??v.wheelModel,w.upright,
          ...(w.links??[]).map(l=>l.model)])].filter(Boolean)){
          models.set(file,(models.get(file)??0)+1)
        }
      }
      if(models.size){
        let parts=0
        for(const [file,n] of models){
          const row=inv.models.find(m=>m.path===file)
          assert(row?.loaded && row.objectIds.length===n && new Set(row.objectIds).size===n,file)
          parts+=n
        }
        checks[r.platform].vehicleAssets=models.size
        checks[r.platform].vehicleParts=parts
      }
    }else{
      assert.equal(r.kind,'cargo-check')
      assert.equal(r.frame,null)
    }
  }
  if(lang==='ts')save(join(proof,'mcp.json'),await inspect(root,doc))
  runGame('package')
  const dist=join(root,'dist')
  const app=join(dist,game.title+'.app')
  const web=join(dist,'web')
  const mac=join(app,'Contents/Resources')
  const program=join(app,'Contents/MacOS')
  run(root,'codesign',['--verify','--strict',app])
  const smoke=run(engine,join(program,readdirSync(program)[0]),['--smoke'])
  assert.match(smoke.stdout+smoke.stderr,/Smoke \| 24/)
  const files=resources(root,game)
  for(const dest of [web,mac]){
    assert.equal(digest(join(dest,sceneFile('main'))),expected)
    assert.deepEqual(readdirSync(join(dest,'scenes')).sort(),game.scenes.map(id=>id+'.luma.scene.json').sort())
    for(const id of game.scenes)assert.equal(digest(join(dest,sceneFile(id))),digest(join(root,sceneFile(id))),id)
    for(const [path,original] of files) assert.equal(digest(join(dest,path)),digest(original),path)
    const notices=text(join(dest,'NOTICE.md')).match(/licenses\/[a-zA-Z_./-]+/g)??[]
    assert(notices.length>0 && notices.every(n=>existsSync(join(dest,n))))
    const names=readdirSync(dest,{recursive:true})
    assert(!names.some(n=>/(^|\/)(\.luma|\.git|src|editor|mcp|diagnostics|target)(\/|$)/.test(n)))
  }
  if(lang==='rust')assert.deepEqual(load(join(mac,'scene-list.json')),game.scenes)
  save(join(proof,lang+'-package.json'),{lang,scenes:game.scenes,
    ...(game.scenes.length>1?{sceneHashes:Object.fromEntries(game.scenes.map(id=>[id,digest(join(root,sceneFile(id)))]))}:{}),
    bytes:readFileSync(join(web,sceneFile('main'))).length,
    sceneSha256:expected,nodes:doc.nodes.length,assets:game.assets.length,filesCompared:files.size,
    checks,signature:'ad-hoc',smoke:24})
  return {web,mac}
}

async function clickChair(page,url,base,lang){
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.setViewportSize({width:960,height:600})
  await page.goto(url)
  await page.waitForFunction(()=>document.querySelector('#status').hidden &&
    performance.getEntriesByType('resource').some(r=>r.name.includes('moss-chair')),null,{timeout:30000})
  const platform=await page.evaluate(async lang=>{
    const {WebEngine}=await import(new URL(lang==='ts'?'luma.js':'game.js',location.href).href)
    const name=lang==='ts'?'tick':'tick_rust'
    const tick=WebEngine.prototype[name]
    const stats=window.moves=[]
    WebEngine.prototype[name]=function(...args){
      if(lang==='ts' ? args[0][0]===45 : (args[8]&1))stats.push(1)
      return tick.apply(this,args)
    }
    return document.querySelector('canvas').getContext('webgpu').getConfiguration().format
  },lang)
  const shot=async id=>{
    await page.evaluate(async()=>{
      for(let i=0;i<32;i++)await new Promise(requestAnimationFrame)
      await document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
    })
    await page.screenshot({path:base+'-'+id+'.png'})
  }
  await shot('start')
  await page.mouse.click(442,319)
  await page.waitForFunction(()=>moves.length===1,null,{timeout:15000})
  await shot('turn')
  await page.mouse.click(442,319)
  await page.waitForFunction(()=>moves.length===2)
  if(errors.length)throw Error(errors.join('\n'))
  return 'UI07-'+platform+'-end'
}
export async function roomWeb(web,base,lang){
  const server=await serve(web,0)
  try{
    const args=['http://127.0.0.1:'+server.address().port+'/',base,lang].map(v=>JSON.stringify(v)).join(',')
    const reply=await chrome(run=>run('run-code','page=>('+clickChair.toString()+')(page,'+args+')'))
    assert.match(reply,/UI07-\w+-end/)
    assert.notEqual(digest(base+'-start.png'),digest(base+'-turn.png'))
  }finally{server.close()}
}

function rejection(root){
  const {game}=readProject(root)
  const file=join(root,sceneFile('main'))
  const source=text(file)
  const errors=[]
  function reject(code,fn){
    assert.throws(fn,e=>e.code===code)
    errors.push(code)
  }
  reject('SCENE_NAME',()=>validateScenes(root,{...game,scenes:['../main']}))
  reject('SCENE_NAME',()=>validateScenes(root,{...game,scenes:['main','MAIN']}))
  const link=join(root,sceneFile('linked'))
  symlinkSync(file,link)
  try{reject('RESOURCE_PATH',()=>validateScenes(root,{...game,scenes:['linked']}))}
  finally{unlinkSync(link)}
  const doc=JSON.parse(source)
  const group=doc.nodes.find(n=>n.id==='seating')
  try{
    save(file,{...doc,schema:999})
    reject('SCENE_DOCUMENT',()=>validateScenes(root,game))
    group.parent='chair-east'
    save(file,doc)
    reject('SCENE_DOCUMENT',()=>validateScenes(root,game))
    delete group.parent
    doc.nodes[0].mesh.model='assets/not-in-manifest.glb'
    save(file,doc)
    reject('SCENE_ASSET',()=>validateScenes(root,game))
  }finally{writeFileSync(file,source)}
  return errors
}

export async function verify(where){
  const {work,proof,env}=fixture(where,'ui07')
  const edits={}
  for(const lang of ['ts','rust']){
    const root=createStudio(join(work,lang),lang)
    const input=join(root,sceneFile('main'))
    const marker=join(root,'.luma-scene-test')
    const code=join(root,lang==='ts'?'src/main.ts':'src/lib.rs')
    const source=digest(code)
    const before=text(input)
    writeFileSync(marker,'')
    run(engine,'cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
      'edit_save_reopen_with_metal','--','--ignored','--test-threads=1'],{...env,LUMA_SCENE_TEST_PROJECT:root})
    assert.equal(digest(code),source)
    const inventory=load(marker)
    assert(inventory.lights.length===2 && inventory.lights.every(n=>!n.shadow))
    const next=text(input)
    const lines=before.split('\n')
    const changed=next.split('\n').filter((line,i)=>lines[i]!==line).length
    assert.equal(changed,3)
    const changes=JSON.parse(before)
    changes.nodes.find(n=>n.id==='chair-east').transform.position[0]+=.22
    for(const n of changes.nodes) if(n.light)n.light.shadow=false
    assert.deepEqual(JSON.parse(next),changes)
    edits[lang]={source,original:sha(before),after:sha(next),lines:changed,reopened:true}
    if(lang==='ts'){
      edits.rejected=rejection(root)
      edits.hot=await refresh(root,proof)
    }
    writeFileSync(join(root,sceneFile('draft')),'unlisted scene')
    const {web}=await distribution(root,proof,lang)
    await roomWeb(web,join(proof,lang+'-web'),lang)
    assert.equal(digest(code),source)
    assert.equal(digest(input),sha(next))
  }
  assert.equal(edits.ts.after,edits.rust.after)
  save(join(proof,'editing.json'),edits)
  console.log('UI07 ·',proof)
}
if(import.meta.main)await verify(process.argv[2])
