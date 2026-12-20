// M06-C · Arayüz yansıması olmayan sonlu Kubelka–Munk levhası.
// Homojen levha çözümü için TECH-WATCH.md, EPFL (109) ve (110).
// K ve S'yi iki dik yöne indirgemek bu deneye özgü bir yaklaşım.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'

const file = name => new URL('../../output/scattering/' + name + '.tsv', import.meta.url)
const rows = readFileSync(file('reference'), 'utf8').trim().split('\n')
const fields = rows.shift().split('\t')
const output = [[
  'depth_m', 'channel', 'scatter_albedo', 'reference_total_t', 'two_flux_t', 'delta_t',
  'reference_back_r', 'two_flux_r', 'delta_r', 'two_flux_absorbed',
]]

function twoFlux(depth, sigma, albedo) {
  const k = (1 - albedo) * sigma
  const s = albedo * sigma / 2
  const g = Math.sqrt(k * (k + 2 * s))
  // g → 0 için sinh(gd) / g → d. Deneyde gd en fazla 8,79.
  const integral = g === 0 ? depth : Math.sinh(g * depth) / g
  const t = 1 / (Math.cosh(g * depth) + (k + s) * integral)
  return { t, r: s * integral * t }
}

const errors = []
for (const row of rows) {
  const values = row.split('\t')
  const attr = name => Number(values[fields.indexOf(name)])
  const depth = attr('depth_m')
  const albedo = attr('scatter_albedo')
  const sigma = -Math.log(attr('attenuation_color')) / attr('attenuation_distance_m')
  const { t, r } = twoFlux(depth, sigma, albedo)
  const transmitted = attr('direct') + attr('forward_scattered')
  const reflected = attr('back_scattered')
  assert.ok(t >= 0 && r >= 0 && t + r <= 1 + 1e-12)
  if (depth === 0) assert.ok(t === 1 && r === 0)
  if (albedo === 0) assert.ok(Math.abs(t - transmitted) < 1e-8 && r === 0)
  if (albedo === 1) assert.ok(Math.abs(r + t - 1) < 1e-12)

  // İki eş yarı levhada karşılıklı geçişlerin geometrik serisi aynı sonucu vermeli.
  const half = twoFlux(depth / 2, sigma, albedo)
  assert.ok(Math.abs(t - half.t ** 2 / (1 - half.r ** 2)) < 1e-12)
  assert.ok(Math.abs(r - half.r * (1 + t)) < 1e-12)
  if (depth > 0 && albedo === 0.8) {
    // WGSL uses exponentials with non-positive arguments. Check this form
    // against the independent hyperbolic solution before tone mapping.
    const q = Math.sqrt(1-albedo)
    const e = Math.exp(-q * sigma * depth)
    const delta = 1 - e*e
    const denom = q*(1 + e*e) + (1 - albedo/2)*delta
    assert.ok(Math.abs(t - 2*q*e/denom) < 1e-12)
    assert.ok(Math.abs(r - albedo*delta/(2*denom)) < 1e-12)
    errors.push([Math.abs(t - transmitted), Math.abs(r - reflected)])
  }
  output.push([values[0], values[1], albedo,
    ...[transmitted, t, t - transmitted, reflected, r, r - reflected, 1 - t - r]
      .map(v => (Math.abs(v) < 5e-9 ? 0 : v).toFixed(8))])
}

assert.equal(errors.length, 9)
for (const [i, label] of ['Toplam iletim', 'Geri akı'].entries()) {
  const deltas = errors.map(pair => pair[i])
  const mean = deltas.reduce((sum, value) => sum + value, 0) / deltas.length
  console.log(label, '· ortalama mutlak fark', mean.toFixed(6), '· en büyük fark', Math.max(...deltas).toFixed(6))
}
const data = output.map(row => row.join('\t')).join('\n') + '\n'
if (process.argv.includes('--check')) assert.equal(readFileSync(file('two-flux'), 'utf8'), data)
else writeFileSync(file('two-flux'), data)
