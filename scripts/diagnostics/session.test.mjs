import test from 'node:test'
import assert from 'node:assert/strict'
import {mkdtempSync,mkdirSync,rmSync,writeFileSync,copyFileSync} from 'node:fs'
import {join} from 'node:path'
import {tmpdir} from 'node:os'
import {assetReader,transition,session} from './session.mjs'
import {compile,sha} from './compile.mjs'
import {base,entry,stages} from './fixture.mjs'

function project(t) {
  const root=mkdtempSync(join(tmpdir(),'luma-ai02-'))
  t.after(()=>rmSync(root,{recursive:true,force:true}))
  for(const d of ['game','ts','assets']) mkdirSync(join(root,d))
  for(const f of ['ts/engine.ts','ts/tsconfig.json']) copyFileSync(f,join(root,f))
  return root
}

test('İlk TS hatasına mevcut olmayan VM, görüntü veya kare atfedilmez',async t=>{
  const root=project(t)
  writeFileSync(join(root,entry),stages[2].source)
  const live=session({root,dir:join(root,'out'),entry,platforms:['metal','web']})
  const result=await live.run()
  await live.close()
  for(const r of Object.values(result)) {
    assert.equal(r.attempt.issues[0].code,'TS2322')
    assert.equal(r.attempt.issues[0].line,9)
    assert(!r.stale && !r.displayed && !r.lastGood && !r.attempt.frameId)
  }
  writeFileSync(join(root,entry),base)
  const compiled=await compile(root,entry)
  assert(compiled.bundleSha256 && compiled.issues.length===0)
  assert.notEqual(compiled.sourceSha256,result.metal.attempt.sourceSha256)
})

test('Değişen dosyaya sahte özet verme ve yalnız istenen dosyaları ilişkilendir',t=>{
  const root=project(t)
  const path='assets/paint.png'
  writeFileSync(join(root,path),'first')
  const read=assetReader(root)
  writeFileSync(join(root,path),'second')
  assert.deepEqual(read(path),{path,status:'changed',sha256:null})
  assert.equal(read('assets/absent.png').status,'missing')
  assert.equal(read('assets/').status,'missing')
  assert.throws(()=>read('../app.ts'))
  assert.equal(assetReader(root)(path).sha256,sha('second'))
})

test('Kısmi kare, son sağlam görüntünün yerini almaz. Yeni deneme eski hataları devralmaz',()=>{
  const frame=id=>({id,revision:'v'+id,png:'frame-'+id+'.png',sha256:sha(String(id))})
  const good=transition(null,{id:1,status:'ok'},frame(1))
  const partial=transition(good,{id:2,status:'partial'},frame(2))
  const error=transition(partial,{id:3,status:'error',issues:['TS']},null)
  const fixed=transition(error,{id:4,status:'ok',issues:[]},frame(4))
  assert(error.stale && error.displayed.id===2 && error.lastGood.id===1)
  assert(!fixed.stale && fixed.lastGood.id===4 && !fixed.attempt.issues.length)
})
