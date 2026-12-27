// Trusted, disposable projects only. Nothing in this harness runs inside MCP.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,unlinkSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {stages,lantern} from '../diagnostics/fixture.mjs'
import {prepare} from '../diagnostics/hosts.mjs'
import {session} from '../diagnostics/session.mjs'
import {create,json} from '../projects/project.mjs'
import {installLamp} from '../projects/fixture.mjs'
import {live} from './live.mjs'
import {connect} from './client.mjs'
import {sha} from './scope.mjs'

const platforms=['metal','web']
const run=(command,args,cwd)=>execFileSync(command,args,{cwd,stdio:'inherit'})
const check=process.argv.includes('--check')

async function projects(work,out) {
  const gameRoot=join(work,'Gün Işığı')
  const {root}=create(gameRoot,'ts',undefined,{starterCharacter:false})
  const project=installLamp(root)
  const dir=join(root,'.luma','diagnostics','session-Luma01')
  const test=session({root,dir,project,entry:'src/main.ts',platforms})
  const records={metal:[],web:[]}
  const paint=join(root,'assets/paint.png')
  let api
  try {
    for(const stage of stages) {
      if(stage.name==='missing') unlinkSync(paint)
      if(stage.name==='fixed')writeFileSync(paint,lantern()['paint.png'])
      writeFileSync(join(root,'src/main.ts'),stage.source.replace('../ts/engine','luma'))
      const reports=await test.run()
      api??=await connect(['--project',root])
      assert.deepEqual((await api.status()).platforms,platforms)
      for(const platform of platforms) {
        const expected=reports[platform]
        const snap=await api.call('snapshot',{platform,image:true})
        assert.equal(snap.status,stage.status,JSON.stringify(snap.firstIssue))
        assert.equal(snap.frame.id,expected.displayed.id)
        assert.equal(snap.frame.revision,expected.displayed.revision)
        assert.equal(snap.lastGood.id,expected.lastGood.id)
        assert.equal(snap.stale,expected.stale)
        const pin=snap.pin
        const image=await api.call('image',{pin})
        const models=await api.call('items',{pin,group:'models'})
        const issues=await api.call('items',{pin,group:'issues'})
        assert.deepEqual(issues.items.map(i=>i.code),expected.attempt.issues.map(i=>i.code))
        assert.equal(image.frameId,models.frameId)
        assert.equal(image.sha256,sha(image.bytes))
        assert.equal(image.sha256,expected.displayed.sha256)
        if(!snap.stale) writeFileSync(join(out,platform+'-'+stage.name+'.png'),image.bytes)
        const i=snap.frame.attempt
        assert.equal(models.items[0].loaded,i!==2)
        assert.deepEqual(models.items[0].objectIds,[2,3])
        if(i===2) assert(models.items[0].inputs.some(i=>i.path==='assets/paint.png' && i.status==='missing'))
        const types=await api.call('type',{pin,name:'Scene'})
        assert(types.type.members.model)
        const row={status:snap.status,stale:snap.stale,attempt:snap.attempt.id,displayed:i,
          lastGood:+snap.lastGood.id.split('/')[2],issues:issues.items.map(i=>i.code),
          revision:snap.frame.revision,sha256:image.sha256,frameMs:snap.frame.frameMs,
          requestMs:snap.attempt.requestMs??null,readMs:snap.readMs}
        records[platform].push(row)
        console.log(platform,stage.name,row.status,'displayed',i,'stale',row.stale)
      }
    }
  } finally {await api?.close();await test.close()}
  const rust=create(join(work,'Bakır Ada'),'rust')
  run(process.execPath,['luma.mjs','diagnose','--platform','both'],rust.root)
  const client=await connect(['--project',rust.root])
  const cargo={}
  try {
    for(const platform of platforms) {
      const record=await client.call('snapshot',{platform})
      await client.call('snapshot',{platform,image:true},/NO_FRAME/)
      await client.call('items',{pin:record.pin,group:'objects'},/NO_FRAME/)
      cargo[platform]={frame:record.frame,status:record.status}
    }
  }finally{await client.close()}
  return {records,cargo}
}

function review(out,data) {
  const {records,cargo,editor}=data
  assert.deepEqual(editor.selected,[2,3])
  assert.deepEqual(editor.reload,['ok','RELOAD','ok'])
  assert(editor.revokedAfterStop && editor.revokedAfterSwitch && editor.deniedImage && editor.revisionPreserved)
  assert(editor.frameMs>0 && editor.updateIntervalMs>0 && editor.readMs>0)
  assert.equal(sha(readFileSync(join(out,'viewport.png'))),editor.image.sha256)
  for(const p of platforms) {
    assert.deepEqual(cargo[p],{frame:null,status:'ok'})
    const rows=records[p]
    assert.deepEqual(rows.map(r=>r.attempt),[1,2,3,4,5])
    assert.deepEqual(rows.map(r=>r.status),stages.map(s=>s.status))
    assert.deepEqual(rows.map(r=>r.stale),[false,false,true,true,false])
    assert.deepEqual(rows.map(r=>r.displayed),[1,2,2,2,5])
    assert.deepEqual(rows.map(r=>r.lastGood),[1,1,1,1,5])
    assert(rows[1].issues.includes('RESOURCE_MISSING'))
    assert(rows[2].issues.includes('TS2322'))
    assert(rows[3].issues.includes('SCRIPT'))
    for(const r of rows) {
      const frame=rows[r.displayed-1]
      const png=join(out,p+'-'+stages[r.displayed-1].name+'.png')
      assert.equal(r.sha256,sha(readFileSync(png)))
      assert.equal(r.frameMs,frame.frameMs)
      assert.equal(r.revision,frame.revision)
      assert(r.frameMs>0 && r.readMs>=0)
    }
  }
  assert.deepEqual(records.metal.map(r=>r.revision),records.web.map(r=>r.revision))
  console.log('AI03 · stdio, canlı editör, 10 TS denemesi ve iki Cargo raporu doğrulandı.')
}

if (check) {
  const out='output/mcp'
  review(out,JSON.parse(readFileSync(join(out,'review.json'))))
} else {
  mkdirSync('.tools/ai03',{recursive:true})
  const out=mkdtempSync(resolve('.tools/ai03/mcp-'))
  const work=mkdtempSync(join(tmpdir(),'luma-mcp-check-'))
  try {
    run(process.execPath,['--test','scripts/mcp/scope.test.mjs'])
    run('npm',['run','build'])
    prepare(platforms)
    const data=await projects(work,out)
    const binary=join(work,'luma-check')
    // Compilation-only input driver. Restore the ordinary artifact before opening the test editor.
    run('cargo',['rustc','--release','--locked','--features','editor','--bin','luma-engine','--','--cfg','luma_editor_check'])
    copyFileSync('target/release/luma-engine',binary)
    run('cargo',['build','--release','--locked','--features','editor','--bin','luma-engine'])
    data.editor=await live(binary,out)
    review(out,data)
    writeFileSync(join(out,'review.json'),json(data))
    console.log('Görsel kontrol',out)
  } finally {rmSync(work,{recursive:true,force:true})}
}
