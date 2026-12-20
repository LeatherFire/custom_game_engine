// CI okuma denetimi GPU, ağ veya değişken yerel oturum dosyası gerektirmez.
import assert from 'node:assert/strict'
import {readFileSync,copyFileSync,mkdirSync,existsSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {entry,stages,lantern} from './fixture.mjs'
import {sha} from './compile.mjs'
import {transition} from './session.mjs'

const check=process.argv[2]==='--check'
assert(check?process.argv.length===3:process.argv.length===4 && ['--reviewed','--verify'].includes(process.argv[2]),
  'report.mjs --check veya --reviewed DİZİN')
const output='output/diagnostics'
const dir=check?output:resolve(process.argv[3])
const api=JSON.parse(readFileSync(join(output,'capabilities.json')))
const model=lantern()
const tables={}
const copies=[]
for(const platform of ['metal','web']) {
  const base=join(dir,platform)
  const file=name=>{
    assert(/^[\w.-]+$/.test(name))
    const path=join(base,name)
    copies.push([path,join(output,platform,name)])
    return readFileSync(path)
  }
  assert.deepEqual(JSON.parse(file('api-'+api.sha256+'.json')),api)
  let previous
  const rows=tables[platform]=[]
  for(const [i,stage] of stages.entries()) {
    const id=i+1
    const r=JSON.parse(file('attempt-'+id+'.json'))
    const {attempt:a,displayed:f,lastGood:g,timings:t}=r
    assert(r.schema===1 && r.kind==='scene-diagnostic' && r.platform===platform && r.scene===entry)
    assert(r.session && (!previous || r.session===previous.session))
    assert.equal(a.status,stage.status)
    assert.equal(a.id,id)
    assert.deepEqual(a.files,[{file:entry,sha256:sha(stage.source)},{file:api.file,sha256:api.sha256}])
    assert.equal(a.sourceSha256,sha(JSON.stringify([entry,a.files])))
    assert.equal(a.bundleSha256===null,id===3)
    if(id!==3) {
      assert.match(a.bundleSha256,/^[a-f0-9]{64}$/)
      assert.equal(a.api.sourceSha256,api.sha256)
      assert.equal(a.api.file,'api-'+api.sha256+'.json')
    }
    const error=stage.status==='error'
    assert.equal(r.stale,error)
    assert.equal(a.frameId,error?null:f.id)
    const next=transition(previous,a,error?null:f)
    assert.deepEqual(f,next.displayed)
    assert.deepEqual(g,next.lastGood)
    assert.equal(g.report,id===5?'attempt-5.json':'attempt-1.json')
    assert(t.compileMs>=0)
    if(error) {
      assert.equal(a.issues.length,1)
      const issue=a.issues[0]
      assert.equal(issue.code,id===3?'TS2322':'SCRIPT')
      assert.equal(issue.file,entry)
      assert.equal(issue.line,id===3?9:5)
      assert(issue.column>0 && !existsSync(join(base,'frame-'+id+'.png')))
      assert(!('pngMs' in t))
    } else {
      assert(t.requestMs>0 && t.pngMs>=0 && t.inventoryMs>=0 && t.renderMs>0 && t.hashMs>=0)
      assert.equal(f.id,[r.session,platform,id,8].join('/'))
      assert(f.attempt===id && f.steps===8 && f.sourceSha256===a.sourceSha256 && f.bundleSha256===a.bundleSha256)
      assert.deepEqual(f.api,a.api)
      assert.equal(f.png,'frame-'+id+'.png')
      const bytes=file(f.png)
      assert.equal(f.sha256,sha(bytes))
      assert(bytes.readUInt32BE(16)===768 && bytes.readUInt32BE(20)===512)
      const {objects,models}=f.inventory
      assert.deepEqual(objects.map(o=>o.kind),['ground','model','model','sphere'])
      // Reddedilen adayın sayacı önceki VM'ye sızmamalı.
      assert(Math.abs(objects[3].position[0]-[.07,.30,0,0,.53][i])<1e-5)
      assert.equal(models.length,1)
      const m=models[0]
      assert.equal(m.path,'assets/lamp.gltf')
      assert.equal(m.report.path,m.path)
      assert.deepEqual(m.objectIds,[2,3])
      assert.equal(m.loaded,id!==2)
      assert.deepEqual(m.inputs,Object.entries(model).map(([name,bytes])=>{
        const missing=name==='paint.png' && id===2
        return {path:'assets/'+name,status:missing?'missing':'ok',sha256:missing?null:sha(bytes)}
      }))
      assert.equal(f.revision,sha(JSON.stringify([entry,a.sourceSha256,a.bundleSha256,[m.inputs]])))
      if(id===2) {
        assert.equal(previous.attempt.sourceSha256,a.sourceSha256)
        assert.notEqual(previous.displayed.revision,f.revision)
        const issue=a.issues[0]
        assert.equal(issue.code,'RESOURCE_MISSING')
        assert.equal(issue.nodeName,'LanternPole_Body')
        assert.equal(issue.materialName,'LanternPost_Mat')
        assert.equal(issue.pointer,'/images/0/uri')
        assert.deepEqual(a.issues,[{...m.report.issues[0],path:m.path,objectIds:m.objectIds}])
      } else {
        assert.deepEqual(a.issues,[])
        assert.equal(m.report.status,'ok')
      }
    }
    previous=r
    rows.push(r)
  }
}
for(let i=0;i<stages.length;i++) {
  const a=tables.metal[i], b=tables.web[i]
  assert.equal(a.session,b.session)
  assert.equal(a.displayed.revision,b.displayed.revision)
  assert.equal(a.attempt.bundleSha256,b.attempt.bundleSha256)
  assert.deepEqual(a.displayed.inventory.models,b.displayed.inventory.models)
  assert.deepEqual(a.displayed.inventory.objects,b.displayed.inventory.objects)
  const height=a.displayed.inventory.objects.at(-1).position[1]
  assert(height<0.58 && height>0.38,'Küre serbest düşüşte olmalı')
  assert.equal(a.displayed.loadingRounds,0)
  assert.equal(b.displayed.loadingRounds,2)
}
if(process.argv[2]==='--reviewed') for(const [path,out] of copies) {
  mkdirSync(join(out,'..'),{recursive:true})
  copyFileSync(path,out)
}
console.log('AI02-B · 2 hedef, 5 deneme, 6 gerçek kare, hata konumları, dosya özetleri ve son sağlam sürüm doğrulandı.')
