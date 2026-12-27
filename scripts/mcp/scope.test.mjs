import {test} from 'node:test'
import assert from 'node:assert/strict'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {spawn,spawnSync} from 'node:child_process'
import {createInterface} from 'node:readline'
import {once} from 'node:events'
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,symlinkSync,renameSync,linkSync,copyFileSync,truncateSync} from 'node:fs'
import {projectScope,sha} from './scope.mjs'
import {connect} from './client.mjs'

function fixture(t) {
  const root=mkdtempSync(join(tmpdir(),'luma-mcp-'))
  t.after(()=>rmSync(root,{recursive:true,force:true}))
  const game={schema:1,language:'ts',title:'Örnek',id:'safe-game',assets:[]}
  writeFileSync(join(root,'Game.json'),JSON.stringify(game))
  writeFileSync(join(root,'luma.mjs'),"throw Error('Never import project code')")
  const base=join(root,'.luma','diagnostics')
  const session='session-Test01'
  const folder=join(base,session,'metal')
  mkdirSync(folder,{recursive:true})
  const file=join(folder,'latest.json')
  const d=JSON.parse(readFileSync('output/diagnostics/metal/attempt-1.json'))
  d.project=game.title
  d.projectId=game.id
  d.scene='src/main.ts'
  const a=d.attempt, f=d.displayed
  a.files[0].file=d.scene
  a.sourceSha256=f.sourceSha256=sha(JSON.stringify([d.scene,a.files]))
  d.lastGood.revision=f.revision=sha(JSON.stringify([d.scene,f.sourceSha256,f.bundleSha256,f.inventory.models.map(m=>m.inputs)]))
  const image=join(folder,f.png)
  // The quick-start clone skips the archived PNGs. Use the local Luma mark.
  copyFileSync('docs/images/luma.png',image)
  f.sha256=d.lastGood.sha256=sha(readFileSync(image))
  const save=()=>{
    const data=JSON.stringify(d)
    writeFileSync(file,data)
    writeFileSync(join(folder,'attempt-1.json'),data)
  }
  save()
  return {root,base,file,folder,d,save,session,image}
}

test('SDK client reads a pinned snapshot and rejects extra arguments, writes and paths',async t=>{
  const f=fixture(t)
  const api=await connect(['--project',f.root])
  t.after(()=>api.close())
  const {call,client}=api
  const d=await call('snapshot',{image:true})
  assert.equal(d.frame.id,f.d.displayed.id)
  assert.equal(sha((await call('image',{pin:d.pin})).bytes),f.d.displayed.sha256)
  const objects=await call('items',{pin:d.pin,group:'objects',limit:1})
  assert.equal(objects.items.length,1)
  assert.equal(objects.next,1)
  assert.equal((await call('type',{pin:d.pin,name:'Scene'})).type.kind,'interface')
  await call('type',{pin:d.pin,name:'constructor'},/UNKNOWN_TYPE/)
  for(const args of [{path:'/tmp'},{platform:'local'}, {image:true,command:'run'}]) {
    await assert.rejects(async()=>{
      const r=await client.callTool({name:'luma_snapshot',arguments:args})
      if(r.isError)throw Error('rejected')
    })
  }
  await assert.rejects(client.readResource({uri:'file:///etc/hosts'}))
  await assert.rejects(async()=>{
    const r=await client.callTool({name:'run',arguments:{}})
    if(r.isError)throw Error('rejected')
  })
  for(let n=0;n<4;n++) await call('snapshot')
  await call('items',{pin:d.pin,group:'objects'},/PIN_EXPIRED/)
})
test('legacy stdio initialize works without invoking a project runner',async t=>{
  const f=fixture(t)
  const server=spawn(process.execPath,['scripts/mcp/server.mjs','--project',f.root])
  const done=once(server,'exit')
  t.after(()=>server.kill())
  const lines=createInterface({input:server.stdout})[Symbol.asyncIterator]()
  const send=obj=>server.stdin.write(JSON.stringify({jsonrpc:'2.0',...obj})+'\n')
  send({id:1,method:'initialize',params:{protocolVersion:'2025-06-18',clientInfo:{name:'test',version:'1'},capabilities:{}}})
  assert.equal(JSON.parse((await lines.next()).value).result.protocolVersion,'2025-06-18')
  send({method:'notifications/initialized'})
  send({id:2,method:'tools/list',params:{}})
  assert.equal(JSON.parse((await lines.next()).value).result.tools.length,4)
  server.stdin.end()
  assert.equal((await done)[0],0)
})
test('session identity, platform, report digest and game identity cannot be swapped',async t=>{
  const f=fixture(t)
  const scope=projectScope(f.root)
  const before=await scope.capture('metal',true)
  const original=structuredClone(f.d)
  for(const mutate of [
    d=>d.platform='web',d=>d.projectId='other',d=>d.scene='other',
    d=>d.displayed.id='else',d=>d.displayed.steps++,d=>d.attempt.id=0,
    d=>d.displayed.revision='a'.repeat(64),d=>d.displayed.png='../other.png',
    d=>d.displayed.sourceSha256='b'.repeat(64),d=>d.attempt.frameId='other',
    d=>d.lastGood.id='other',d=>d.lastGood.report='../other',
    d=>d.attempt.api.sourceSha256='0'.repeat(64),
    d=>{d.session='f'.repeat(36);d.attempt.frameId=d.displayed.id=d.lastGood.id=d.session+'/metal/1/8'},
  ]) {
    Object.assign(f.d,structuredClone(original))
    mutate(f.d)
    f.save()
    await assert.rejects(scope.capture('metal',true))
  }
  Object.assign(f.d,original)
  f.save()
  writeFileSync(f.file,JSON.stringify({...original,stale:true}))
  await assert.rejects(scope.valid(before),/ATTEMPT_MISMATCH/)
  f.save()
  writeFileSync(join(f.root,'Game.json'),'{}')
  await assert.rejects(scope.valid(before),/SCOPE_CHANGED/)
})
test('no symbolic links, hard links, oversized reads, traversal or mismatched PNG',async t=>{
  const f=fixture(t)
  assert.throws(()=>projectScope(f.root,'../outside'))
  const scope=projectScope(f.root)
  const copy=join(f.root,'outside.png')
  renameSync(f.image,copy)
  symlinkSync(copy,f.image)
  await assert.rejects(scope.capture('metal',true),/FILE_UNAVAILABLE/)
  rmSync(f.image)
  linkSync(copy,f.image)
  await assert.rejects(scope.capture('metal',true),/FILE_UNAVAILABLE/)
  rmSync(f.image)
  writeFileSync(f.image,'bad')
  await assert.rejects(scope.capture('metal',true),/IMAGE_MISMATCH/)
  truncateSync(f.image,4*1024*1024+1)
  await assert.rejects(scope.capture('metal',true),/FILE_UNAVAILABLE/)
  const snapshot=await scope.capture('metal',false)
  assert(!snapshot.image)
  renameSync(f.folder,f.folder+'.old')
  symlinkSync(f.folder+'.old',f.folder)
  await assert.rejects(scope.valid(snapshot))
  assert.throws(()=>projectScope(f.root))
  assert.notEqual(spawnSync(process.execPath,['scripts/mcp/server.mjs','--editor','--project',resolve(f.root)]).status,0)
})
test('a client remains attached to one folder when a newer session appears',async t=>{
  const f=fixture(t)
  const scoped=projectScope(f.root)
  const api=await connect(['--project',f.root,'--session',f.session])
  t.after(()=>api.close())
  const first=await api.call('snapshot')
  const second=fixture(t)
  const other=await connect(['--project',second.root])
  t.after(()=>other.close())
  await other.call('items',{pin:first.pin,group:'objects'},/PIN_EXPIRED/)
  mkdirSync(join(f.base,'session-Test02'))
  assert.equal((await scoped.status()).session,f.session)
  assert.equal((await api.status()).session,f.session)
})
