// R02 · node scripts/check-physics-render.mjs .tools/r02/shot1
// B03 ile aynı paket biçimi ve 1080p oynatıcılar. Konumları sahne belirler.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { build } from 'esbuild'
import { recordDistances } from './distance-web.mjs'

const binary = 'target/release/examples/distance_check'
const shots = [12, 24, 31, 42, 54, 84, 120, 179]
const frames = 180
const far = 100_000
const platforms = ['metal', 'web']
const save = (path, rows) => writeFileSync(path, rows.map(r => r.join('\t')).join('\n') + '\n')
const mean = values => (values.reduce((sum, v) => sum + v, 0) / values.length).toFixed(8)

async function bundle() {
  const result = await build({
    stdin: {
      contents: "export {createScene} from './ts/engine'; export {default as physics} from './game/physics'",
      resolveDir: process.cwd(),
    },
    bundle: true, write: false, format: 'esm', platform: 'node',
  })
  return import('data:text/javascript;base64,' + Buffer.from(result.outputFiles[0].contents).toString('base64'))
}

function packets({ createScene, physics }, distance, dir) {
  const tick = createScene(scene => physics(scene, distance), '{}')
  const parts = []
  for (let i = 0; i < frames; i++) {
    const packet = tick(Math.fround(1 / 60), Math.fround(i / 60))
    assert(packet instanceof Float32Array && packet.every(Number.isFinite))
    if (!i) assert(packet.length > 16, 'Başlangıç sahnesi eksik')
    const header = Buffer.alloc(8)
    header.writeUInt32LE(packet.length)
    header.writeUInt32LE(+shots.includes(i), 4)
    // Sonraki tick aynı tamponu kullanır. Boş paketler de zamanı ilerletir.
    parts.push(header, Buffer.copyBytesFrom(packet))
  }
  mkdirSync(dir)
  writeFileSync(join(dir, 'packets.bin'), Buffer.concat(parts))
  writeFileSync(join(dir, 'assets.json'), '[]')
}

function compare(a, b, expected = shots) {
  const text = execFileSync(binary, ['--compare', a, b], { encoding: 'utf8' })
  const [header, ...rows] = text.trimEnd().split('\n')
  assert.equal(header, 'frame\tmae\tpeak\tgt3\tgt10\tgt32\ttemporal_mae')
  assert.equal(rows.length, expected.length)
  return rows.map((line, i) => {
    const cells = line.split('\t')
    assert.equal(cells.length, 7)
    assert.equal(cells[0], String(expected[i]))
    if (i === 0) assert.equal(cells[6], 'NA')
    assert(cells.slice(0, i ? 7 : 6).every(v => v.trim() && Number.isFinite(+v) && +v >= 0), line)
    return cells
  })
}

// temporal_mae iki rotanın farkıdır. İki donmuş görüntü de bu sınamayı geçer.
// Aynı rotada ardışık çekimleri doğrudan karşılaştırarak hareketi ayrıca ölç.
function motion(dir) {
  const tmp = mkdtempSync(join(dir, 'motion-'))
  const a = join(tmp, 'old'), b = join(tmp, 'new')
  const name = i => String(i).padStart(3, '0') + '.png'
  try {
    mkdirSync(a)
    mkdirSync(b)
    for (let i = 1; i < shots.length; i++) {
      const file = name(shots[i])
      symlinkSync(join(dir, name(shots[i - 1])), join(a, file))
      symlinkSync(join(dir, file), join(b, file))
    }
    return compare(a, b, shots.slice(1))
  } finally {
    rmSync(tmp, { recursive: true, force: true })
  }
}

async function run(root) {
  const files = [binary, 'dist/luma_bg.wasm', 'dist/luma.js', 'ts/engine.ts', 'game/physics.ts']
  const state = () => files.map(f => createHash('sha256').update(readFileSync(f)).digest('hex') + '  ' + f).join('\n') + '\n'
  const before = state()
  const code = await bundle()
  const dirs = [0, far].map(d => join(root, String(d)))
  mkdirSync(dirname(root), { recursive: true })
  mkdirSync(root)
  writeFileSync(join(root, 'build.txt'), before)
  for (const [i, d] of [0, far].entries()) {
    packets(code, d, dirs[i])
    execFileSync(binary, ['--record', dirs[i]], { stdio: 'inherit' })
  }
  await recordDistances(dirs)
  assert.equal(state(), before, 'Ölçüm sırasında derleme veya sahne değişti')
  const comparisons = [['platform', 'distance_m', 'frame', 'mae', 'peak', 'gt3', 'gt10', 'gt32', 'temporal_mae']]
  const summary = [['platform', 'distance_m', 'shots', 'mean_mae', 'max_mae', 'peak', 'mean_temporal', 'max_temporal']]
  const movement = [['platform', 'distance_m', 'from', 'to', 'mae', 'peak', 'gt3', 'gt10', 'gt32']]
  const failures = []
  function pair(platform, d, a, b) {
    const rows = compare(a, b)
    for (const row of rows) comparisons.push([platform, d, ...row])
    const mae = rows.map(r => +r[1]), temporal = rows.slice(1).map(r => +r[6])
    const max = Math.max(...mae), change = Math.max(...temporal)
    summary.push([platform, d, rows.length, mean(mae), max, Math.max(...rows.map(r => +r[2])), mean(temporal), change])
    if (platform !== 'metal-web' && (max >= 0.05 || change >= 0.1)) failures.push('Uzak konum farkı · ' + platform)
  }
  for (const p of platforms) pair(p, far, join(dirs[0], p), join(dirs[1], p))
  for (const [i, d] of [0, far].entries()) {
    pair('metal-web', d, join(dirs[i], 'metal'), join(dirs[i], 'web'))
    for (const p of platforms) {
      const rows = motion(join(dirs[i], p))
      rows.forEach((r, j) => movement.push([p, d, shots[j], ...r.slice(0, 6)]))
      if (!rows.some(r => +r[0] <= 54 && +r[5] > 2000)) failures.push('Düşüş hareketi yetersiz · ' + p + ' · ' + d)
    }
  }
  save(join(root, 'comparisons.tsv'), comparisons)
  save(join(root, 'summary.tsv'), summary)
  save(join(root, 'motion.tsv'), movement)
  console.table(summary.slice(1))
  assert(!failures.length, failures.join('\n'))
}

if (import.meta.main) {
  assert.equal(process.argv.length, 3, 'node scripts/check-physics-render.mjs .tools/r02/shot1')
  await run(resolve(process.argv[2]))
}
