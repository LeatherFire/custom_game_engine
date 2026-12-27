import assert from 'node:assert/strict'
import {spawn} from 'node:child_process'
import {createInterface} from 'node:readline'
import {once} from 'node:events'
import {readFileSync,writeFileSync,mkdirSync,cpSync,symlinkSync,mkdtempSync,rmSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {tmpdir} from 'node:os'
import {setTimeout as wait} from 'node:timers/promises'
import {connect} from './client.mjs'
import {sha} from './scope.mjs'

export async function live(binary,output) {
  const root=mkdtempSync(join(tmpdir(),'luma-live-'))
  mkdirSync(output,{recursive:true})
  for(const file of ['game.js','host.js']) cpSync(join('dist',file),join(root,'dist',file))
  symlinkSync(resolve('assets'),join(root,'assets'))
  const path=join(root,'dist/game.js')
  const source=readFileSync(path)
  const proc=spawn(resolve(binary),['--scene','main'],{
    cwd:root,env:{...process.env,HOME:root,LUMA_EDITOR_LAYOUT:join(root,'layout'),LUMA_EDITOR_EDITS:join(root,'changes'),
      LUMA_EDITOR_PROJECTS:join(root,'projects.json'),LUMA_ENGINE_ROOT:process.cwd()},
    stdio:['pipe','pipe','inherit'],
  })
  const lines=createInterface({input:proc.stdout})[Symbol.asyncIterator]()
  const done=once(proc,'exit')
  const timeout=setTimeout(()=>proc.kill('SIGKILL'),60000)
  const control=async command=>{
    proc.stdin.write(command+'\n')
    for(;;) {
      const line=await lines.next()
      assert(!line.done,'Editor check process exited early')
      if(line.value.startsWith('LUMA_TEST ')) return line.value.slice(10)
    }
  }
  let a,b
  try {
    const token=await control('share')
    a=await connect(['--editor'],token)
    const start=await a.status()
    assert.equal(start.images,false)
    await a.call('snapshot',{image:true},/DENIED/)
    const first=await a.call('snapshot')
    assert.equal(first.frame.selection.id,2)
    assert.equal(first.frame.image,null)
    await a.call('image',{pin:first.pin},/IMAGE_NOT_REQUESTED/)
    await control('stop')
    await a.call('items',{pin:first.pin,group:'objects'},/SCOPE_CHANGED|SESSION_CLOSED/)
    const key=await control('images')
    assert.notEqual(token,key)
    b=await connect(['--editor'],key)
    assert.notEqual(start.session,(await b.status()).session)
    await b.call('snapshot',{platform:'web'},/PLATFORM_UNAVAILABLE/)
    const before=await b.call('snapshot',{image:true})
    assert.equal(before.status,'ok')
    assert.equal(before.frame.selection.id,2)
    assert(before.frame.frameMs>0 && before.frame.updateIntervalMs>0)
    const image=await b.call('image',{pin:before.pin})
    assert.equal(sha(image.bytes),before.frame.sha256)
    assert.equal(image.frameId,before.frame.id)
    writeFileSync(join(output,'viewport.png'),image.bytes)
    const {type}=await b.call('type',{pin:before.pin,name:'Scene'})
    assert(type.members.model)
    await control('pick')
    const second=await b.call('snapshot')
    assert.equal(second.frame.selection.id,3)
    const old=await b.call('items',{pin:before.pin,group:'objects',id:2})
    assert.equal(old.items[0].kind,'box')
    assert.equal(old.latestAtCheck,false)
    assert.equal(old.revision,before.frame.revision)
    assert.equal((await b.call('items',{pin:second.pin,group:'objects',id:3})).items[0].kind,'sphere')
    writeFileSync(path,'() => { throw new Error("Rejected by AI03 test") }')
    async function until(predicate) {
      for(let i=0;i<24;i++){
        await wait(90)
        const row=await b.call('snapshot')
        if(predicate(row))return row
      }
      throw Error('Live reload not observed')
    }
    const error=await until(row=>row.stale)
    assert.equal(error.firstIssue.code,'RELOAD')
    assert.equal(error.frame.sourceSha256,before.frame.sourceSha256)
    assert.notEqual(error.attempt.sourceSha256,before.frame.sourceSha256)
    assert.equal(error.attempt.frameId,null)
    writeFileSync(path,source)
    const ok=await until(row=>row.status==='ok' && !row.stale)
    assert.equal(ok.counts.issues,0)
    const last=await b.call('snapshot',{image:true})
    await control('scene')
    await wait(350)
    await b.call('image',{pin:last.pin},/SCOPE_CHANGED|SESSION_CLOSED/)
    return {scene:before.source.scene,viewport:before.frame.viewport,
      image:before.frame.image,frameMs:before.frame.frameMs,updateIntervalMs:before.frame.updateIntervalMs,
      readMs:before.readMs,withoutImageMs:second.readMs,measurement:before.frame.measurement,
      selected:[before.frame.selection.id,second.frame.selection.id],
      previousKind:old.items[0].kind,revisionPreserved:error.frame.sourceSha256===ok.frame.sourceSha256,
      reload:[before.status,error.firstIssue.code,ok.status],deniedImage:true,revokedAfterStop:true,revokedAfterSwitch:true}
  } finally {
    proc.stdin.end()
    await Promise.all([a?.close(),b?.close()])
    const [status]=await done
    clearTimeout(timeout)
    rmSync(root,{recursive:true,force:true})
    assert.equal(status,0,'Editor check process failed')
  }
}

if(import.meta.main)console.log(await live('.tools/ai03/luma-verify','.tools/ai03/live'))
