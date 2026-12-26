// N01 · node scripts/check-flight.mjs .tools/n01/run1 [--split=615]
// Kayıtlı kareleri yeniden ölçmek için --analyze ekleyin. Yeni kare çizilmez.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { parseArgs } from 'node:util'
import { build } from 'esbuild'
import { recordDistances } from './distance-web.mjs'

const binary = 'target/release/examples/distance_check'
const shots = [0, 15, 30, 45, 60, 90, 118, 119, 120, 121]
const frames = shots.at(-1) + 1
const distances = [0, 100_000]
const modes = ['playing', 'paused']
const platforms = ['metal', 'web']
const save = (file, rows) => writeFileSync(file, rows.map(r => r.join('\t')).join('\n') + '\n')
const mean = values => (values.reduce((sum, v) => sum + v, 0) / values.length).toFixed(8)
const dir = (root, d, mode, platform = '') => join(root, String(d), mode, platform)

export async function bundle() {
  const result = await build({
    stdin: {
      contents: "export {createScene} from './ts/engine'; export {default as flight} from './game/flight'",
      resolveDir: process.cwd(),
    },
    bundle: true, write: false, format: 'esm', platform: 'node',
  })
  return import('data:text/javascript;base64,' + Buffer.from(result.outputFiles[0].contents).toString('base64'))
}

// Aynı GLB iki ayrı kimlikle yüklenmeli. Web'in geometri listesine yalnız GLB yollarını ver.
// Hız alanlarını sıfırladıktan sonra iki başlangıç paketi birebir eşit olmalı.
function inspect(packet, paused) {
  const frozen = packet.slice(), assets = new Set(), birds = new Map(), sounds = []
  let eye, model
  for (let i = 0; i < packet.length;) {
    const op = packet[i] & ~16, id = packet[i + 1], wide = packet[i] & 16
    const offset = i + 16 + (wide ? op === 6 ? 6 : 3 : 0)
    const end = offset + packet[i + 15]
    assert(Number.isSafeInteger(end) && end <= packet.length && end > i)
    assert.notEqual(op, 10, 'Başlangıçta klip değişikliği beklenmiyor')
    if (op === 6) eye = [0, 1, 2].map(j => packet[i + 2 + j] + (wide ? packet[i + 16 + j] : 0))
    if (op === 9) {
      assert(model && model.id === id && !wide && end > offset, 'Klip modelin hemen ardından gelmeli')
      assert(paused ? packet[i + 3] === 0 : packet[i + 3] > 0, 'Beklenmeyen klip hızı')
      assert.equal(Buffer.from(packet.subarray(offset, end)).toString(), 'Flight')
      frozen[i + 3] = 0
      birds.set(id, model.path)
    }
    if (op === 11) {
      const split = end - packet[i + 3]
      assert(!wide && Number.isInteger(split) && split > offset && split <= end)
      assert(packet.subarray(i + 4, i + 15).every(n => n === 0))
      const path = Buffer.from(packet.subarray(offset, split)).toString()
      const clip = Buffer.from(packet.subarray(split, end)).toString()
      sounds.push([path, id, clip, packet[i + 2]])
    }
    model = undefined
    if (op === 5) {
      const path = Buffer.from(packet.subarray(offset, end)).toString()
      assert(path.startsWith('assets/') && path.endsWith('.glb'), path)
      assets.add(path)
      model = { path, id }
    }
    i = end
  }
  assert(eye && birds.size === 2 && new Set(birds.values()).size === 1, 'Kamera ve iki turna bekleniyor')
  assert.deepEqual(sounds, [
    ...Array.from(birds.keys(), id => ['assets/audio/wings.wav', id, 'Flight', 0]),
    ['assets/audio/water.wav', 0, '', 1],
    ['assets/audio/wind.wav', 0, '', 1],
  ])
  return { frozen, assets, eye, birds, sounds }
}

// Her turna için tek nesne dönüşümü ve takip kamerası. Uzak kayıtlardaki
// konum artıklarını da say. Ek klip veya eklem komutları kabul edilmez.
function inspectRoute(packet, birds, distance, frame) {
  const expected = new Map([[0, 6]])
  for (const id of birds.keys()) expected.set(id, 7)
  const wide = distance ? 16 : 0
  const error = `Kare ${frame} · iki turna ve bir kamera hareketi bekleniyor`
  let i = 0
  while (i < packet.length) {
    const id = packet[i + 1], op = expected.get(id)
    assert(op && packet[i] === op + wide && packet[i + 15] === 0, error)
    expected.delete(id)
    i += 16 + (wide ? op === 6 ? 6 : 3 : 0)
  }
  assert(i === packet.length && expected.size === 0, error)
}

function addFrame(parts, packet, shot) {
  const header = Buffer.alloc(8)
  header.writeUInt32LE(packet.length)
  header.writeUInt32LE(+shot, 4)
  parts.push(header, Buffer.copyBytesFrom(packet))
}

function writePackets(out, parts, assets) {
  mkdirSync(out, { recursive: true })
  writeFileSync(join(out, 'packets.bin'), Buffer.concat(parts))
  writeFileSync(join(out, 'assets.json'), JSON.stringify([...assets]))
}

function packets({ createScene, flight }, distance, mode, out) {
  const paused = mode === 'paused'
  const tick = createScene(scene => flight(scene, distance, paused, false), '{}')
  const parts = []
  let setup
  for (let i = 0; i < frames; i++) {
    const packet = tick(Math.fround(1 / 60), Math.fround(i / 60))
    assert(packet instanceof Float32Array && packet.every(Number.isFinite))
    if (!i) setup = inspect(packet, paused)
    else inspectRoute(packet, setup.birds, distance, i)
    addFrame(parts, packet, shots.includes(i))
  }
  writePackets(out, parts, setup.assets)
  return { ...setup, route: parts.slice(2) }
}

async function recordRuns(root, prepare, packetsOnly = false) {
  const code = await bundle()
  const files = new Set([binary, 'dist/luma_bg.wasm', 'dist/luma.js', 'ts/engine.ts', 'game/flight.ts', 'game/lake.ts'])
  const dirs = []
  mkdirSync(dirname(root), { recursive: true })
  mkdirSync(root)
  let origin
  for (const d of distances) {
    const active = prepare(code, d, mode => {
      const out = dir(root, d, mode)
      dirs.push(out)
      return out
    })
    origin ??= active.eye
    assert(Math.abs(Math.hypot(...active.eye.map((x, j) => x - origin[j])) - d) < 0.0001, 'Kamera uzaklığı')
    for (const asset of active.assets) files.add(asset)
    for (const [path] of active.sounds) files.add(path)
  }
  if (packetsOnly) return
  const state = () => [...files].map(f => createHash('sha256').update(readFileSync(f)).digest('hex') + '  ' + f + '\n').join('')
  const before = state()
  writeFileSync(join(root, 'build.txt'), before)
  for (const out of dirs) execFileSync(binary, ['--record', out], { stdio: 'inherit' })
  await recordDistances(dirs)
  assert.equal(state(), before, 'Ölçüm sırasında derleme, sahne, GLB veya ses dosyası değişti')
}

function record(root) {
  return recordRuns(root, (code, d, output) => {
    const [active, paused] = modes.map(mode => {
      return packets(code, d, mode, output(mode))
    })
    assert.deepEqual(paused.frozen, active.frozen, 'Duraklatmada yalnız klip hızları değişebilir')
    // İlk başlık ve paket hariç bütün kareleri artık konum baytlarıyla karşılaştır.
    active.route.forEach((bytes, i) => {
      assert(bytes.equals(paused.route[i]), `Kare ${1 + (i >> 1)} · duraklatma uçuş rotasını değiştirdi`)
    })
    return active
  })
}

function compare(a, b, shots) {
  const text = execFileSync(binary, ['--compare', a, b], { encoding: 'utf8' })
  const [header, ...rows] = text.trimEnd().split('\n')
  assert.equal(header, 'frame\tmae\tpeak\tgt3\tgt10\tgt32\ttemporal_mae')
  assert.equal(rows.length, shots.length)
  return rows.map((line, i) => {
    const cells = line.split('\t')
    assert.equal(cells.length, 7)
    assert.equal(cells[0], String(shots[i]))
    if (!i) assert.equal(cells[6], 'NA')
    assert(cells.slice(0, i ? 7 : 6).every(v => v.trim() && Number.isFinite(+v) && +v >= 0), line)
    return cells
  })
}

// GPU tamamlanmasını bekleyen seri kare süreleri. İlk 32 kare ortalamaya girmez.
function timing(path, frames) {
  const [header, ...rows] = readFileSync(path, 'utf8').trim().split('\n')
  assert(header.startsWith('frame\tns\t') && rows.length === frames)
  const times = rows.map((line, i) => {
    const cells = line.split('\t')
    assert(+cells[0] === i && +cells[1] > 0 && Number.isSafeInteger(+cells[1]) && +cells[9] === 0, line)
    return +cells[1] / 1e6
  })
  const warm = times.slice(32).sort((a, b) => a - b)
  return [times[0], warm.length, mean(warm), warm[Math.ceil(warm.length * .95) - 1]]
}

// FFmpeg yalnızca PNG'yi açar. 1080p görüntünün her pikselini en fazla bir kez say.
function pixels(path, frame) {
  const file = join(path, String(frame).padStart(3, '0') + '.png')
  const bytes = execFileSync('ffmpeg', ['-v', 'error', '-threads', '1', '-i', file,
    '-frames:v', '1', '-threads', '1', '-pix_fmt', 'rgb24', '-f', 'rawvideo', 'pipe:1'], { maxBuffer: 8 << 20 })
  assert.equal(bytes.length, 1920 * 1080 * 3)
  return bytes
}

function difference(a, b, top, bottom, previous) {
  const stride = 1920 * 3, channels = (bottom - top) * stride
  let sum = 0, peak = 0, gt3 = 0, gt10 = 0, gt32 = 0, temporal = 0
  for (let i = top * stride; i < bottom * stride; i += 3) {
    const r = Math.abs(a[i] - b[i]), g = Math.abs(a[i + 1] - b[i + 1]), blue = Math.abs(a[i + 2] - b[i + 2])
    const delta = Math.max(r, g, blue)
    sum += r + g + blue
    peak = Math.max(peak, delta)
    if (delta > 3) gt3++
    if (delta > 10) gt10++
    if (delta > 32) gt32++
    // İki çekimdeki ortak su, rüzgâr ve ışık değişimini çıkar.
    // Özellikle 118 → 119 → 120 → 121 aralığında döngü sınırını incele.
    if (previous) for (let j = i; j < i + 3; j++) {
      temporal += Math.abs((a[j] - previous.active[j]) - (b[j] - previous.paused[j]))
    }
  }
  return [(sum / channels).toFixed(8), peak, gt3, gt10, gt32,
    previous?.frame ?? 'NA', previous ? (temporal / channels).toFixed(8) : 'NA']
}

function compareRuns(root, modes, shots, frames, matrices = 28) {
  const comparisons = [['mode', 'platform', 'distance_m', 'frame', 'mae', 'peak', 'gt3', 'gt10', 'gt32', 'temporal_mae']]
  const summary = [['mode', 'platform', 'distance_m', 'shots', 'mean_mae', 'max_mae', 'peak', 'mean_temporal', 'max_temporal']]
  const timings = [['mode', 'platform', 'distance_m', 'first_ms', 'warm_frames', 'mean_ms', 'p95_ms']]
  const memory = [['mode', 'platform', 'distance_m', 'instances', 'joint_matrices', 'influence_bytes', 'palette_bytes', 'posed_bytes']]
  const failures = []
  function pair(mode, p, d, a, b) {
    const rows = compare(a, b, shots)
    for (const row of rows) comparisons.push([mode, p, d, ...row])
    const mae = rows.map(r => +r[1]), temporal = rows.slice(1).map(r => +r[6])
    const max = Math.max(...mae), change = Math.max(...temporal)
    summary.push([mode, p, d, rows.length, mean(mae), max, Math.max(...rows.map(r => +r[2])), mean(temporal), change])
    // B03 uzaklık sınırları, 0–255 RGB. İki platform için de aynı eşiklerle denetle.
    if (max >= .05 || change >= .1) failures.push([mode, p, d, 'MAE ≥ 0,05 veya zamansal MAE ≥ 0,1'].join(' · '))
  }
  for (const mode of modes) {
    for (const p of platforms) pair(mode, p, distances[1], ...distances.map(d => dir(root, d, mode, p)))
    for (const d of distances) {
      pair(mode, 'metal-web', d, ...platforms.map(p => dir(root, d, mode, p)))
      for (const p of platforms) {
        const base = join(dir(root, d, mode), p)
        timings.push([mode, p, d, ...timing(base + '.tsv', frames)])
        const skin = JSON.parse(readFileSync(base + '-skin.json', 'utf8'))
        assert.deepEqual(skin.slice(0, 2), [2, matrices], "İki örneğin eklem matrisleri")
        assert.equal(skin.length, 5)
        assert(skin.every(n => Number.isSafeInteger(n) && n > 0))
        if (memory.length > 1) assert.deepEqual(skin, memory[1].slice(3), 'GPU tampon boyutları değişti')
        memory.push([mode, p, d, ...skin])
      }
    }
  }
  save(join(root, 'comparisons.tsv'), comparisons)
  save(join(root, 'summary.tsv'), summary)
  save(join(root, 'timings.tsv'), timings)
  save(join(root, 'memory.tsv'), memory)
  console.table(summary.slice(1))
  console.table(timings.slice(1))
  return failures
}

function analyze(root, split) {
  const failures = compareRuns(root, modes, shots, frames)
  const motion = [['platform', 'distance_m', 'frame', 'region', 'top', 'bottom_exclusive', 'mae', 'peak', 'gt3', 'gt10', 'gt32', 'from', 'temporal_mae']]
  // Takip kamerasında su düzlemi turnaların altında yaklaşık 615. satıra düşer.
  // 64 satır belirsizlik payı bırak. Bölgeler nesne maskesi değildir.
  const bands = [['wings', 0, split - 32], ['reflection', split + 32, 1080]]
  for (const d of distances) for (const p of platforms) {
    const changed = new Set()
    let previous
    for (const i of shots) {
      const [active, paused] = modes.map(mode => pixels(dir(root, d, mode, p), i))
      for (const [region, top, bottom] of bands) {
        const stats = difference(active, paused, top, bottom, previous)
        motion.push([p, d, i, region, top, bottom, ...stats])
        if (!i && +stats[0] >= .05) failures.push([p, d, region, 'ilk poz eşleşmedi'].join(' · '))
        if (i > 0 && i < 118 && stats[3] > 100) changed.add(region)
      }
      previous = { frame: i, active, paused }
    }
    for (const [region] of bands) if (!changed.has(region)) {
      failures.push([p, d, region, 'ara karelerde 10 tonu aşan fark en fazla 100 piksel'].join(' · '))
    }
  }
  save(join(root, 'motion.tsv'), motion)
  assert(!failures.length, failures.join('\n'))
}

export { addFrame, compareRuns, difference, dir, distances, inspect, inspectRoute, pixels, platforms, recordRuns, save, writePackets }

if (import.meta.main) {
  const { positionals, values } = parseArgs({ allowPositionals: true, options: {
    analyze: { type: 'boolean' }, split: { type: 'string', default: '615' },
  } })
  assert.equal(positionals.length, 1, 'node scripts/check-flight.mjs DİZİN [--split=615] [--analyze]')
  const root = resolve(positionals[0]), split = Number(values.split)
  assert(Number.isInteger(split) && split > 32 && split < 1048, 'Yatay ayrım 33–1047 arasında olmalı')
  if (!values.analyze) await record(root)
  analyze(root, split)
}
