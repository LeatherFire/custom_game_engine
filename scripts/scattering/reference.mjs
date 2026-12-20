// M06-C · Sonsuz genişlikte, sonlu kalınlıktaki homojen levhaya dik giren
// tek ışın. Sınırlar ışığı yansıtmıyor. Birim enerji ortamın hemen içinde.
// Buradaki saçılma oranları deney parametresi, glTF dosyasından alınmıyor.
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'

const path = new URL('../../output/scattering/reference.tsv', import.meta.url)
const distance = 0.15
const colors = [0.72, 0.18, 0.02] // plates.mjs içindeki kalınlık rampası
const tolerance = 1e-12

// Uzunluklar optik birimde. Hücre merkezinden çıkan ışık, bir sonraki
// etkileşimde ya başka bir hücreye düşer ya da levhadan çıkar. Her iki
// olasılığın yanında yanal yer değiştirmenin ikinci momentini de sakla.
function kernels(step, count) {
  const hit = new Float64Array(count)
  const hitR2 = new Float64Array(count)
  const escape = new Float64Array(count)
  const escapeR2 = new Float64Array(count)
  // İzotropik çıkışta yön kosinüsü [-1,1] aralığında düzgün dağılır.
  // Her yarıkürede mu = u² ile yataya yakın doğrultuları sık örnekle.
  const angles = 2 * count
  for (let j = 0; j < angles; j++) {
    const u = (j + 0.5) / angles
    const mu = u * u
    const weight = u / angles
    const radial = 1 - mu * mu
    let survival = 1
    let moment = 2
    for (let k = 0; k < count; k++) {
      const t = (k + 0.5) * step / mu
      const p = Math.exp(-t)
      // İki sınırdaki ∫[t,∞) x² exp(-x) dx farkı hücredeki ikinci momenti verir.
      const m = p * (t * t + 2 * t + 2)
      hit[k] += weight * (survival - p)
      hitR2[k] += weight * radial * (moment - m)
      escape[k] += weight * p
      escapeR2[k] += weight * radial * t * t * p
      survival = p
      moment = m
    }
  }
  // Işının çıktığı hücreyi iki yarıküre de besler.
  hit[0] *= 2
  hitR2[0] *= 2
  return { hit, hitR2, escape, escapeR2 }
}

function slab(depth, sigma, albedo, count) {
  const step = depth * sigma / count
  const direct = Math.exp(-depth * sigma)
  const { hit, hitR2, escape, escapeR2 } = kernels(step, count)
  const zeros = () => new Float64Array(count)
  let mass = zeros(), moment = zeros(), next = zeros(), nextMoment = zeros()
  // Doğrudan ışının ilk etkileşimi. Kalan pay karşı yüze doğrudan ulaşır.
  for (let i = 0; i < count; i++) mass[i] = Math.exp(-i * step) * -Math.expm1(-step)
  let forward = 0, back = 0, absorbed = 0, forwardR2 = 0
  let remaining = 1 - direct
  for (let order = 1; remaining > tolerance; order++) {
    assert.ok(order < 2000, 'Saçılma toplamı yakınsamadı')
    next.fill(0)
    nextMoment.fill(0)
    for (let i = 0; i < count; i++) {
      absorbed += (1 - albedo) * mass[i]
      const w = albedo * mass[i]
      if (w === 0) continue
      const m = albedo * moment[i]
      const k = count - 1 - i
      back += w * escape[i]
      forward += w * escape[k]
      // Her saçılma sonrası azimut bağımsız. Yanal çapraz terim ortalamada sıfır.
      forwardR2 += m * escape[k] + w * escapeR2[k]
      for (let j = 0; j < count; j++) {
        const offset = Math.abs(j - i)
        next[j] += w * hit[offset]
        nextMoment[j] += m * hit[offset] + w * hitR2[offset]
      }
    }
    remaining = next.reduce((a, b) => a + b, 0)
    ;[mass, next] = [next, mass]
    ;[moment, nextMoment] = [nextMoment, moment]
  }
  const rms = forward > 0 ? Math.sqrt(forwardR2 / forward) / sigma : 0
  const error = Math.abs(1 - direct - forward - back - absorbed)
  assert.ok([direct, forward, back, absorbed, rms].every(v => Number.isFinite(v) && v >= 0))
  assert.ok(error < 1e-10, 'İki yüz ve soğurulan enerji girişi açıklamalı')
  if (albedo === 0) assert.ok(!forward && !back && Math.abs(1 - direct - absorbed) < tolerance)
  if (albedo === 1) assert.equal(absorbed, 0)
  if (depth === 0) assert.equal(direct, 1)
  if (depth > 0 && albedo > 0) assert.ok(forward > 0 && back > 0 && rms > 0)
  return { direct, forward, back, absorbed, rms, error }
}

const rows = [[
  'depth_m', 'channel', 'attenuation_color', 'attenuation_distance_m', 'scatter_albedo',
  'direct', 'forward_scattered', 'back_scattered', 'absorbed', 'forward_scattered_rms_m',
  'balance_error', 'max_flux_delta', 'rms_delta_m',
]]
const samples = [0, ...[1 / 6, 1 / 2, 5 / 6].map(u => 0.4 * (0.05 + 0.95 * u))]
let maxError = 0, maxFlux = 0, maxRms = 0
for (const depth of samples) {
  for (const [c, color] of colors.entries()) {
    const sigma = -Math.log(color) / distance
    for (const albedo of [0, 0.8, 1]) {
      const coarse = slab(depth, sigma, albedo, 96)
      const fine = slab(depth, sigma, albedo, 192)
      assert.ok(Math.abs(fine.direct - color ** (depth / distance)) < tolerance)
      const flux = Math.max(...['forward', 'back', 'absorbed'].map(k => Math.abs(coarse[k] - fine[k])))
      const rms = Math.abs(coarse.rms - fine.rms)
      maxError = Math.max(maxError, fine.error)
      maxFlux = Math.max(maxFlux, flux)
      maxRms = Math.max(maxRms, rms)
      rows.push([depth.toFixed(9), 'RGB'[c], color, distance, albedo,
        ...[fine.direct, fine.forward, fine.back, fine.absorbed, fine.rms].map(v => v.toFixed(10)),
        fine.error.toFixed(12), flux.toFixed(10), rms.toFixed(10)])
    }
  }
}
const data = rows.map(row => row.join('\t')).join('\n') + '\n'
console.log('M06-C ·', rows.length - 1, 'durum', {maxError, maxFlux, maxRms})
assert.ok(maxFlux < 0.001 && maxRms < 0.0005, 'Çözünürlük farkı sınırı aştı')
if (process.argv.includes('--check')) assert.equal(readFileSync(path, 'utf8'), data)
else {
  mkdirSync(new URL('.', path), { recursive: true })
  writeFileSync(path, data)
}
