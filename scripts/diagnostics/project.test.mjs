import assert from 'node:assert/strict'
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,relative,resolve} from 'node:path'
import test from 'node:test'
import {runInNewContext} from 'node:vm'
import {compile,scriptIssue} from './compile.mjs'
import {session} from './session.mjs'
import {stages} from './fixture.mjs'

const entry='src/main.ts'
const source=i=>stages[i].source.replace('../ts/engine','luma')

function game(t) {
  const root=realpathSync(mkdtempSync(join(tmpdir(),'Türkçe Ölçüm ')))
  t.after(()=>rmSync(root,{recursive:true,force:true}))
  mkdirSync(join(root,'src'))
  const {compilerOptions}=JSON.parse(readFileSync('ts/tsconfig.json','utf8'))
  compilerOptions.paths={luma:[relative(root,resolve('ts/engine.ts'))]}
  writeFileSync(join(root,'tsconfig.json'),JSON.stringify({compilerOptions}))
  return root
}

test('J01 · Tanı ve oyun aynı TS kaynaklarını kullanır, oyuncuya tanı kodu girmez',async t=>{
  const root=game(t)
  writeFileSync(join(root,entry),source(0))
  const check=await compile(root,entry)
  const gameJs=await compile(root,entry,{production:true})
  assert.deepEqual(check.issues,[])
  assert.deepEqual(gameJs.issues,[])
  assert.deepEqual(gameJs.files,check.files)
  assert.deepEqual(gameJs.files.map(f=>f.file),[entry,'ts/engine.ts'])
  assert.equal(gameJs.sourceSha256,check.sourceSha256)
  assert(check.catalog && check.map && !gameJs.map && !gameJs.catalog)
  assert(!gameJs.source.includes(root) && !gameJs.source.includes(process.cwd()))
  assert.doesNotMatch(gameJs.source,/diagnostic|sourceURL|sourceMappingURL/i)
  assert.match(gameJs.source,/__game\.default;\s*$/)
  const packet=compiled=>Array.from(runInNewContext(compiled.source)('{}')(1/60,0,0,0,0,0,0,-1,-1,0))
  assert(packet(gameJs).length>0)
  assert.deepEqual(packet(gameJs),packet(check))

  writeFileSync(join(root,entry),source(3))
  const broken=await compile(root,entry)
  let issue
  try { packet(broken) } catch(e) { issue=scriptIssue(String(e),broken) }
  assert.equal(issue?.file,entry)
  assert.equal(issue.line,5)
})

test('J01 · İki hedefte TS hatası proje ile ilişkilendirilir ve kare üretilmez',async t=>{
  const root=game(t)
  const project={title:'Işıklı Geçit',id:'isikli-gecit'}
  writeFileSync(join(root,entry),source(2))
  const dir=join(root,'.luma/diagnostics/test')
  const live=session({root,entry,dir,project,platforms:['metal','web']})
  await live.run()
  await live.close()
  for(const platform of ['metal','web']) {
    const record=JSON.parse(readFileSync(join(dir,platform,'latest.json')))
    assert.equal(record.project,project.title)
    assert.equal(record.projectId,project.id)
    assert.equal(record.displayed,null)
    const [issue]=record.attempt.issues
    assert.deepEqual([issue.code,issue.file,issue.line],['TS2322',entry,9])
    assert(!JSON.stringify(record).includes(root))
  }
})

test('J01 · Bağlantıyla taşınan kaynak ve farklı motor yolu yayımlanmaz',async t=>{
  const root=game(t)
  writeFileSync(join(root,'other.ts'),source(0))
  symlinkSync('../other.ts',join(root,entry))
  const invalid=await compile(root,entry,{production:true})
  assert.equal(invalid.issues[0].code,'PROJECT_SOURCE')
  assert(!invalid.source)
  writeFileSync(join(root,'tsconfig.json'),'{"compilerOptions":{"paths":{"luma":["./other.ts"]}}}')
  const stale=await compile(root,entry,{production:true})
  assert.equal(stale.issues[0].code,'LUMA_PATH')
  assert(!stale.source)
})

test('J01 · Geçerli TS olan yanlış oyun imzası paketlenmez',async t=>{
  const root=game(t)
  writeFileSync(join(root,entry),'export default function setup(name: string) { return name }')
  const compiled=await compile(root,entry,{production:true})
  assert.equal(compiled.issues[0].code,'PROJECT_ENTRY')
  assert.equal(compiled.issues[0].file,entry)
  assert(!compiled.source)
})
