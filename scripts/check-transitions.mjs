// N02 · node scripts/check-transitions.mjs .tools/n02/run1
// --packets yalnız TS komutlarını yazar. --analyze mevcut çekimi yeniden ölçer.
import assert from 'node:assert/strict'
import { join, resolve } from 'node:path'
import { parseArgs } from 'node:util'
import {
  addFrame, compareRuns, difference, dir, distances, inspect, inspectRoute,
  pixels, platforms, recordRuns, save, writePackets,
} from './check-flight.mjs'

const frames = 140, fade = .35
const modes = ['smooth', 'cut']
const changes = new Map([[36, -1], [45, 1], [78, -1], [115, 1]])
// Her tuş üç kare basılı. İlk 21 karelik geçiş dokuzuncu karede kesiliyor.
// Diğerlerinde son harman karesinin iki yanını da kaydet.
const shots = [0, 35, 36, 37, 40, 44, 45, 46, 55, 65, 66, 67, 77, 78, 79, 88,
  98, 99, 100, 114, 115, 116, 125, 135, 136, 137, 139]

function prepare({ createScene, flight }, distance, output, commands) {
  const start = () => createScene(scene => flight(scene, distance, false, false), '{}')
  const tick = start(), withoutKeys = start()
  const smooth = [], cut = []
  let setup
  for (let i = 0; i < frames; i++) {
    const dt = Math.fround(1 / 60), time = Math.fround(i / 60)
    const axis = changes.get(i) ?? changes.get(i - 1) ?? changes.get(i - 2) ?? 0
    const packet = tick(dt, time, 0, 0, 0, axis)
    const route = withoutKeys(dt, time)
    assert(packet instanceof Float32Array && packet.every(Number.isFinite))
    if (!i) setup = inspect(packet, false)
    else inspectRoute(route, setup.birds, distance, i)

    // Hız, zaman, model, kamera ve uzak konum artıkları korunmalı. Tuşun
    // etkisi ilk turnaya tek bir komut olmalı. Sert çekimde sadece süre değişir.
    const hard = packet.slice()
    if (changes.has(i)) {
      const [lead] = setup.birds.keys()
      const clip = axis < 0 ? 'Glide' : 'Flight'
      const bytes = Buffer.from(clip)
      const play = Float32Array.of(10, lead, fade, ...Array(12).fill(0), bytes.length, ...bytes)
      const offset = packet.findIndex((v, j) => v !== route[j])
      assert(offset >= 0, `Kare ${i} · klip değişimi yok`)
      assert.deepEqual(packet.subarray(offset, offset + play.length), play, `Kare ${i} · geçiş komutu`)
      assert.deepEqual(packet.subarray(offset + play.length), route.subarray(offset), `Kare ${i} · rota değişti`)
      hard[offset + 2] = 0
      commands.push([distance, i, axis, lead, clip, fade, 0, play.byteLength])
    } else {
      assert.deepEqual(packet, route, `Kare ${i} · yinelenen veya beklenmeyen komut`)
    }
    addFrame(smooth, packet, shots.includes(i))
    addFrame(cut, hard, shots.includes(i))
  }
  writePackets(output('smooth'), smooth, setup.assets)
  writePackets(output('cut'), cut, setup.assets)
  return setup
}

function analyze(root, split) {
  // N01 ile aynı görüntü, zaman, bellek ve 0,05 / 0,1 MAE kontrolleri.
  const failures = compareRuns(root, modes, shots, frames)
  const motion = [['platform', 'distance_m', 'frame', 'region', 'top', 'bottom_exclusive',
    'mae', 'peak', 'gt3', 'gt10', 'gt32', 'from', 'temporal_mae']]
  const jumps = [['platform', 'distance_m', 'region', 'from', 'frame',
    'smooth_mae', 'cut_mae', 'smooth_gt32', 'cut_gt32']]
  const bands = [['wings', 0, split - 32], ['reflection', split + 32, 1080]]
  for (const d of distances) for (const p of platforms) {
    const changed = new Set()
    let smoothSum = 0, cutSum = 0, previous
    for (const i of shots) {
      const [active, paused] = modes.map(mode => pixels(dir(root, d, mode, p), i))
      for (const [region, top, bottom] of bands) {
        const stats = difference(active, paused, top, bottom, previous)
        motion.push([p, d, i, region, top, bottom, ...stats])
        if (i < 36 && +stats[0] >= .05) failures.push(`${p} · ${d} · ${region} · ${i} · başlangıç farklı`)
        if (!changes.has(i)) continue
        assert.equal(previous.frame, i - 1)
        if (stats[3] > 100) changed.add(region)
        // Burada her çekimi kendi önceki karesine göre ölç. Kamera ve çevre
        // de hareket ediyor. Bu bölgeler tek turnaya ait birer maske değil.
        const a = difference(active, previous.active, top, bottom)
        const b = difference(paused, previous.paused, top, bottom)
        jumps.push([p, d, region, i - 1, i, a[0], b[0], a[4], b[4]])
        if (region === 'wings') {
          smoothSum += +a[0]
          cutSum += +b[0]
        }
      }
      previous = { frame: i, active, paused }
    }
    for (const [region] of bands) if (!changed.has(region)) {
      failures.push(`${p} · ${d} · ${region} · geçişlerde 10 tonu aşan fark en fazla 100 piksel`)
    }
    if (smoothSum >= cutSum) failures.push(`${p} · ${d} · dört komut karesinde toplam kanat bölgesi değişimi azalmadı`)
  }
  save(join(root, 'motion.tsv'), motion)
  save(join(root, 'jumps.tsv'), jumps)
  console.table(jumps.slice(1).filter(r => r[2] === 'wings'))
  assert(!failures.length, failures.join('\n'))
}

if (import.meta.main) {
  const { positionals, values } = parseArgs({ allowPositionals: true, options: {
    analyze: { type: 'boolean' }, packets: { type: 'boolean' }, split: { type: 'string', default: '615' },
  } })
  assert(positionals.length === 1 && !(values.analyze && values.packets),
    'node scripts/check-transitions.mjs DİZİN [--split=615] [--packets | --analyze]')
  const root = resolve(positionals[0]), split = Number(values.split)
  assert(Number.isInteger(split) && split > 32 && split < 1048, 'Yatay ayrım 33–1047 arasında olmalı')
  if (!values.analyze) {
    const commands = [['distance_m', 'frame', 'axis', 'id', 'clip', 'smooth_seconds', 'cut_seconds', 'command_bytes']]
    await recordRuns(root, (code, distance, output) => prepare(code, distance, output, commands), values.packets)
    save(join(root, 'commands.tsv'), commands)
    console.table(commands.slice(1))
  }
  if (!values.packets) analyze(root, split)
}
