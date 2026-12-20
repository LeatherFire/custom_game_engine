// Depo dışında iki oyun oluştur. Yalnız bu sürecin açtığı geçici projeleri temizle.
import assert from 'node:assert/strict'
import {execFileSync,spawnSync} from 'node:child_process'
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,renameSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,relative} from 'node:path'
import {engine,json,text} from './project.mjs'
import {addLamp} from './fixture.mjs'
import {sha} from '../diagnostics/compile.mjs'

process.chdir(engine)
const work = realpathSync(mkdtempSync(join(tmpdir(),'j01-')))
const proof = join(work,'proof')
mkdirSync(proof)
console.log('Deney · ' + work)
const projects = {}
const platforms = ['metal','web']
const timings = {}
const hash = path => sha(readFileSync(path))
const protectedFiles = ['ts/entry.ts','src/main.rs','game/main.ts','games/amber/Game.json','Cargo.lock']
const before = protectedFiles.map(hash)
function cli(root, args, expected=0) {
  const started = performance.now()
  const result = spawnSync(process.execPath,args,{cwd:root,encoding:'utf8',timeout:600000})
  console.log(args[1], result.status, Math.round(performance.now()-started)+' ms')
  if (result.error) throw result.error
  if (result.status !== expected) throw Error(result.stderr+'\n'+result.stdout)
  return result
}
for (const [lang,name] of [['rust','Gümüş Ada'],['ts','Işık İskelesi']]) {
  const root = join(work,name)
  const args = ['scripts/luma.mjs','create',root,'--lang',lang]
  const created = JSON.parse(cli(engine,args).stdout)
  const run = (args,status) => cli(root,['luma.mjs',...args],status)
  const check = hash(join(root,'Game.json'))
  assert.match(cli(engine,args,1).stderr,/korunuyor/)
  assert.equal(hash(join(root,'Game.json')),check)
  addLamp(root)
  const id = created.projectId
  const rs = lang === 'rust'
  function diagnose(stage, status) {
    const data = run(['diagnose','--platform','both'],status).stdout.trim().split('\n').map(s=>JSON.parse(s))
    assert.deepEqual(data.map(d=>d.platform),platforms)
    for (const record of data) {
      assert.equal(record.projectId,id)
      const diagnostic = JSON.parse(text(join(root,record.file)))
      const out = join(proof,lang+'-'+stage+'-'+record.platform)
      if (rs) writeFileSync(out+'.json',json(diagnostic))
      if (!rs) {
        const frame = diagnostic.displayed
        const png = join(root,record.file,'..',frame.png)
        assert.equal(hash(png),frame.sha256)
        mkdirSync(out)
        const api = diagnostic.attempt.api.file
        copyFileSync(join(root,record.file,'..',api),join(out,api))
        copyFileSync(join(root,record.file),join(out,'attempt-1.json'))
        copyFileSync(png,join(out,frame.png))
      }
    }
  }
  const bad = join(root,rs ? 'src/lib.rs' : 'assets/paint.png')
  const original = readFileSync(bad)
  if (rs) writeFileSync(bad,Buffer.concat([original,Buffer.from('\nconst BAD: u8 = "hata";\n')]))
  else rmSync(bad)
  diagnose('error',2)
  if (!rs) assert.match(run(['package'],1).stderr,/assets\/paint.png/)
  writeFileSync(bad,original)
  diagnose('ok',0)
  const started = performance.now()
  const {outputs} = JSON.parse(run(['package']).stdout)
  timings[lang] = {packageMs:Math.round(performance.now()-started)}
  const [app,web] = outputs
  assert.match(run(['run','--smoke']).stderr,/Luma \| Smoke \| 24/)
  const appJS = join(app,'Contents/Resources/dist/game.js')
  if (!rs) assert.equal(hash(appJS),hash(join(web,'game.js')))
  const saved = join(work,lang)
  mkdirSync(saved)
  const project = {id,name}
  for (const [key,src] of [['app',app],['web',web]]) {
    const path = join(saved,key==='web' ? 'web' : name+'.app')
    renameSync(src,path)
    project[key] = relative(work,path)
  }
  projects[lang] = project
  // Bağımsız kopyalar dışında kaynak, bağımlılık ve derleme çıktıları kalmasın.
  rmSync(root,{recursive:true,force:true})
  assert(!existsSync(root))
}
assert.deepEqual(protectedFiles.map(hash),before)
writeFileSync(join(work,'projects.json'),json({projects,timings}))
const mac = execFileSync('/bin/sh',['scripts/projects/check-mac.sh',...['ts','rust'].map(l=>join(work,projects[l].app))])
writeFileSync(join(proof,'mac.tsv'),mac)
const {review} = await import('./browser.mjs')
await review(work)
execFileSync(process.execPath,['scripts/projects/hot.mjs',proof],{stdio:'inherit'})
execFileSync(process.execPath,['scripts/projects/report.mjs',proof],{stdio:'inherit'})
console.log('Görselleri ve ölçümleri incele · '+proof)
