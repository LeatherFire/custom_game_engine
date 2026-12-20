import assert from 'node:assert/strict'
import {execFileSync, spawnSync} from 'node:child_process'
import {existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import test from 'node:test'
import {fileURLToPath} from 'node:url'
import {checkCargo} from './cargo.mjs'

test('Cargo tanısı hatayı konumlandırır, iyileşince temizler ve hiçbir sürüme kare atamaz', t=>{
  const cwd = mkdtempSync(join(tmpdir(),'luma-cargo-'))
  t.after(()=>rmSync(cwd,{recursive:true,force:true}))
  const manifest = join(cwd,'Cargo.toml')
  const file = join(cwd,'src/main.rs')
  mkdirSync(join(cwd,'src'))
  writeFileSync(manifest,'[package]\nname="ai02"\nversion="0.1.0"\nedition="2024"\n')
  writeFileSync(file,'fn main() {\n    let _n: u32 = "abc";\n}\n')
  assert.equal(checkCargo(manifest).issues[0].code,'CARGO_LOCK')
  assert(!existsSync(join(cwd,'Cargo.lock')))
  execFileSync('cargo',['generate-lockfile','--offline'],{cwd})

  function run(status) {
    const cli = fileURLToPath(new URL('./cargo.mjs',import.meta.url))
    const p = spawnSync(process.execPath,[cli,manifest],{encoding:'utf8'})
    assert.equal(p.status,status,p.stderr)
    assert(!p.stdout.includes(cwd))
    const data = JSON.parse(p.stdout)
    assert.equal(data.frame,null)
    assert.match(data.sourceSha256,/^[0-9a-f]{64}$/)
    return data
  }
  const broken = run(2)
  assert.equal(broken.status,'error')
  const issue = broken.issues.find(i=>i.code==='E0308')
  assert.deepEqual([issue.file,issue.line,issue.column],['src/main.rs',2,19])
  writeFileSync(file,'fn main() {\n    let _n: u32 = 8;\n    panic!("oyun başlatılmamalı");\n}\n')
  const good = run(0)
  assert.equal(good.status,'ok')
  assert.notEqual(good.sourceSha256,broken.sourceSha256)
  assert.deepEqual(good.issues,[])
  assert.deepEqual(checkCargo(manifest),good)
  assert(!existsSync(join(cwd,'target/debug/ai02')))

  writeFileSync(file,'fn main() { let unused = 1; }')
  const warning = run(0)
  assert.equal(warning.status,'warning')
  assert(warning.issues.some(i=>i.code==='unused_variables' && i.severity==='warning'))
  writeFileSync(file,'compile_error!("/private/ai02-secret/something"); fn main() {}')
  assert(!JSON.stringify(run(2)).includes('ai02-secret'))
  writeFileSync(manifest,'[package\n')
  const toml = run(2).issues[0]
  assert.deepEqual([toml.code,toml.file,toml.line],['CARGO_CHECK','Cargo.toml',1])
})

test('Eksik manifest ile üst dizindeki proje kullanılmaz',()=>{
  const absent = checkCargo('scripts/diagnostics/Cargo.toml')
  assert.equal(absent.status,'error')
  assert.equal(absent.issues[0].code,'CARGO_MANIFEST')
})
