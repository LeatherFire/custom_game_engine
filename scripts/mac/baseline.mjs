// V2 karşılaştırması. Her oturum yeni bir klasöre yazar. Ağ ve editör gerekmez.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import assert from 'node:assert/strict'

const out = process.argv[2]
assert.ok(out && process.platform === 'darwin', 'node scripts/mac/baseline.mjs YENİ_DİZİN')
const run = (file, ...args) => execFileSync(file, args, { encoding: 'utf8' }).trim()
const player = 'target/release/luma-engine'
const hashes = () => Object.fromEntries([player, 'dist/game.js', 'dist/host.js'].map(file =>
  [file, createHash('sha256').update(readFileSync(file)).digest('hex')]))
const power = () => ({
  time: new Date().toISOString(),
  source: run('pmset','-g','batt').replace(/\(id=\d+\)/g,'').replace(/\s+/g,' '),
  lowPower: run('pmset','-g').match(/lowpowermode\s+(\d+)/)?.[1] ?? null,
  load: run('sysctl','-n','vm.loadavg'),
})
const scenes = ['main','lantern','car','physics','valley','lake','flight','river','sea','ocean']
const meta = { commit: run('git','rev-parse','HEAD'), hashes: hashes(), macOS: run('sw_vers','-productVersion'),
  chip: run('sysctl','-n','machdep.cpu.brand_string'), start: power(), scenes }
mkdirSync(out)
const lines = ['round\torder\tscene\tframe\tns']
for (let round = 0; round < 3; round++) {
  for (let i = 0; i < scenes.length; i++) {
    const scene = scenes[(i + 3 * round) % scenes.length]
    const result = run(player, ...(scene === 'lantern' ? ['--model'] : ['--scene', scene]), '--bench-frames')
    assert.ok(result.includes('1920×1080 · ' + scene + ' ·') && result.includes('CPU + GPU (serialized)'), scene)
    const samples = result.match(/^frames_ns\t([\d,]+)$/m)?.[1].split(',').map(Number)
    assert.ok(samples?.length === 180 && samples.every(n => Number.isSafeInteger(n) && n > 0))
    samples.forEach((ns, frame) => lines.push([round+1, i+1, scene, frame, ns].join('\t')))
    console.log(round+1, scene, result.match(/^mean .+$/m)?.[0])
  }
}
meta.end = power()
assert.deepEqual(hashes(), meta.hashes, 'Ölçüm sırasında derleme değişti')
writeFileSync(join(out,'run.json'), JSON.stringify(meta,null,2)+'\n')
writeFileSync(join(out,'frames.tsv'), lines.join('\n')+'\n')
