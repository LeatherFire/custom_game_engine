// R02 · Aynı Atölye paketini native ve Node WASM üzerinde 30 saniye ilerlet.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { join, resolve } from 'node:path'

const [root, probe, output] = process.argv.slice(2)
assert(root && probe && output, 'node scripts/check-physics-steps.mjs .tools/r02/shot2 .tools/r02/probe/physics.js .tools/r02/steps.tsv')
const { physics_trace } = createRequire(import.meta.url)(resolve(probe))
const samples = 30 * 30
const stride = 14 // konum, kuaterniyon, doğrusal hız, uyku, çizilen dünya konumu

function initial(distance) {
  const data = readFileSync(join(root, String(distance), 'packets.bin'))
  let first, frames = 0
  for (let p = 0; p < data.length; frames++) {
    assert(p + 8 <= data.length, 'Eksik kare başlığı')
    const count = data.readUInt32LE(p)
    assert(data.readUInt32LE(p + 4) <= 1, 'Geçersiz çekim bayrağı')
    p += 8
    assert(p + 4 * count <= data.length, 'Eksik kare paketi')
    if (!frames) {
      assert(count > 16, 'Başlangıç sahnesi eksik')
      first = data.subarray(p, p + count * 4)
    } else {
      assert.equal(count, 0, 'İlk kurulumdan sonra TS komutu var · ' + frames)
    }
    p += 4 * count
  }
  assert.equal(frames, 180)
  return first
}

function run(platform, packet, hz, shift) {
  if (platform === 'wasm') {
    const input = Float32Array.from({ length: packet.length / 4 }, (_, i) => packet.readFloatLE(i * 4))
    assert(input.every(Number.isFinite))
    return physics_trace(input, hz, shift)
  }
  const bytes = execFileSync('target/release/examples/physics_steps', [String(hz), shift ? '1' : '0'],
    { input: packet, maxBuffer: 8 * 1024 * 1024 })
  assert.equal(bytes.length % 8, 0)
  return Float64Array.from({ length: bytes.length / 8 }, (_, i) => bytes.readDoubleLE(i * 8))
}

function distance3(a, i, b, j) {
  return Math.hypot(a[i] - b[j], a[i + 1] - b[j + 1], a[i + 2] - b[j + 2])
}

// Ham kayıt olduğu gibi kalsın. Kamera kayması fiziğin tek bir bitini bile değiştirmemeli.
function local(raw, d, stationary) {
  const count = raw.length / (samples * stride)
  assert.equal(count, 19, 'Dinamik cisim sayısı')
  assert(raw.every(Number.isFinite), 'Sonlu olmayan durum')
  const a = raw.slice()
  for (let i = 0; i < a.length; i += stride) {
    if (stationary) {
      for (let k = i; k < i + 11; k++) assert.equal(raw[k], stationary[k], 'Kaymada fizik değişti · ' + k)
    }
    assert(a[i + 10] === 0 || a[i + 10] === 1)
    assert(Math.abs(Math.hypot(...a.subarray(i + 3, i + 7)) - 1) < 1e-6, 'Geçersiz dönüş')
    for (const j of [i, i + 11]) {
      a[j] -= 0.6 * d
      a[j + 2] += 0.8 * d
    }
  }
  return { a, count }
}

function compare(a, b) {
  let position = 0, velocity = 0, rotation = 0, render = 0, sleep = 0
  for (let i = 0; i < a.length; i += stride) {
    position = Math.max(position, distance3(a, i, b, i))
    velocity = Math.max(velocity, distance3(a, i + 7, b, i + 7))
    // q ve -q aynı yönü gösterir.
    let plus = 0, minus = 0
    for (let j = i + 3; j < i + 7; j++) {
      plus += (a[j] + b[j]) ** 2
      minus += (a[j] - b[j]) ** 2
    }
    rotation = Math.max(rotation, Math.sqrt(Math.min(plus, minus)))
    sleep += Number(a[i + 10] !== b[i + 10])
    // Çizim bir fizik adımı geriden gelir. Aynı örneğin çizim matrislerini eşleştir.
    render = Math.max(render, distance3(a, i + 11, b, i + 11))
  }
  return { position, velocity, rotation, sleep, render }
}

function motion(a, count) {
  const width = count * stride
  let moved = 0, asleep = 0, drop = 0, drawDrop = 0, drift = 0, lastAwake = 0
  for (let i = 0; i < width; i += stride) {
    const end = a.length - width + i
    asleep += a[end + 10]
    assert(a[end + 1] > 0, 'Cisim yere düşmedi veya zemini geçti')
    if (i >= 9 * stride) assert(a[end + 1] < 0.30, 'Domino sırası tamamlanmadı')
    let travel = 0
    for (let j = i; j <= end; j += width) {
      travel = Math.max(travel, distance3(a, j, a, i))
      if (!a[j + 10]) lastAwake = Math.max(lastAwake, (j - i) / width + 1)
      drop = Math.max(drop, a[i + 1] - a[j + 1])
      drawDrop = Math.max(drawDrop, a[i + 12] - a[j + 12])
      // Hareketli küreleri de içerir. Son bir saniyedeki yatay yer değiştirme.
      if (j >= end - 30 * width) drift = Math.max(drift, Math.hypot(a[j] - a[end], a[j + 2] - a[end + 2]))
    }
    if (travel > 0.1) moved++
  }
  assert(moved >= 8 && drop > 1 && drawDrop > 1, 'Düşen cisimlerin hareketi eksik')
  assert(asleep === count && drift < 1e-6, 'Atölye son saniyede hâlâ hareketli')
  return [moved, drop, drawDrop, asleep, drift, (lastAwake + 1) / 30]
}

const rows = [['platform', 'distance_m', 'hz', 'shift', 'samples', 'bodies', 'max_position_m', 'max_velocity_m_s',
  'max_quat_l2', 'sleep_differences', 'max_render_m', 'native_delta_m', 'hz_delta_m', 'moved_gt_10cm',
  'max_drop_m', 'max_render_drop_m', 'asleep_end', 'last_second_xz_m', 'asleep_since_s']]
const errors = []
let center
for (const d of [0, 100_000]) {
  const packet = initial(d)
  const slow = {}
  for (const hz of [30, 60, 120]) {
    const stationary = {}
    for (const shift of [false, true]) {
      let native
      for (const p of ['native', 'wasm']) {
        const raw = run(p, packet, hz, shift)
        const { a, count } = local(raw, d, stationary[p])
        if (!shift) stationary[p] = raw
        if (hz === 30) slow[p + shift] = a
        if (p === 'native') native = a
        center ??= a // native, merkez, 30 Hz, sabit çizim başlangıcı
        const base = compare(a, center)
        const platform = compare(a, native)
        const rate = compare(a, slow[p + shift])
        rows.push([p, d, hz, Number(shift), samples, count, base.position, base.velocity, base.rotation,
          base.sleep, base.render, platform.position, rate.position, ...motion(a, count)])
        for (const [key, delta] of Object.entries({ base, platform, rate })) {
          if (delta.position > 1e-6 || delta.velocity > 1e-6 || delta.rotation > 1e-6 ||
              delta.sleep || delta.render > 5e-6) errors.push([p, d, hz, shift, key, JSON.stringify(delta)].join(' '))
        }
      }
    }
  }
}
writeFileSync(output, rows.map(row => row.join('\t')).join('\n') + '\n')
assert(!errors.length, errors.join('\n'))
console.log(rows.length - 1, 'kayıt ·', samples, 'örnek ·', output)
