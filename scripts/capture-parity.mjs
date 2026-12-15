// U01 · Tek bir durağan kare. Hareket ve ses için ilgili sahne deneylerini kullanın.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { captureFrames } from './check-platform.mjs'

assert.equal(process.argv.length, 3, 'node scripts/capture-parity.mjs ÇIKTI_DİZİNİ')
const scenes = ['car', 'flight', 'lake', 'physics', 'valley', 'main']
const out = resolve(process.argv[2])
mkdirSync(out, { recursive: true })
mkdirSync('.tools/u01', { recursive: true })
const temp = mkdtempSync(resolve('.tools/u01/run-'))
const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex')
const files = ['dist/game.js', 'dist/host.js', 'web/app.js', 'target/release/luma-engine', 'dist/luma_bg.wasm']
const build = () => files.map(path => hash(path) + '  ' + path).join('\n') + '\n'
const manifest = build()
for (const scene of scenes) {
  const path = join(temp, scene, 'metal')
  mkdirSync(path, { recursive: true })
  execFileSync('target/release/luma-engine', ['--scene', scene, '--capture', join(path, '031.png')], { stdio: 'inherit' })
}
await captureFrames(join(temp,'web'), scenes, [{ input: [0,0,0,0], camera: [] }])
assert.equal(build(), manifest, 'Ölçüm sırasında derleme değişti')
const rows = ['scene\tframe\tmae\tpeak\tgt3\tgt10\tgt32\tmetal_sha256\tweb_sha256']
for (const scene of scenes) {
  const metal = join(temp, scene, 'metal'), web = join(temp, scene, 'web')
  mkdirSync(web)
  copyFileSync(join(temp, 'web', scene + '-00.png'), join(web, '031.png'))
  const [,data] = execFileSync('target/release/examples/distance_check', ['--compare',metal,web],{encoding:'utf8'}).trim().split('\n')
  const fields = data.split('\t').slice(0,6)
  assert.equal(fields[0], '31')
  for (const dir of [metal, web]) {
    const png = join(dir,'031.png')
    fields.push(hash(png))
    copyFileSync(png, join(out, scene + (dir === metal ? '-metal.png' : '-web.png')))
  }
  console.log(scene, fields.slice(0,6).join(' '))
  rows.push([scene, ...fields].join('\t'))
}
writeFileSync(join(out,'frames.tsv'),rows.join('\n')+'\n')
writeFileSync(join(out, 'build.txt'), manifest)
