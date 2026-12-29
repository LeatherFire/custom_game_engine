// S01 · node scripts/check-sound-live.mjs DİZİN · Gerçek uygulama, önceden derlenmiş WASM.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { mkdirSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'
import { serve } from './dev.mjs'

async function measure(page, url) {
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('console', m => {
    if (m.type() === 'error' || (m.type() === 'warning' && /audio|\.wav/i.test(m.text()))) errors.push(m.text())
  })
  await page.setViewportSize({ width: 1920, height: 1080 })
  await page.addInitScript(() => {
    const log = globalThis.soundTest = { rows: [], muted: 0, clips: [], frames: 0, invalid: 0 }
    addEventListener('pointerdown', () => { log.click = performance.now() }, { capture: true, once: true })
    // Yalnız bu sayfanın çıkışına sıfır kazanç bağla. CPAL gerçek örnek üretmeye devam eder.
    const connect = AudioNode.prototype.connect, gates = new WeakMap()
    AudioNode.prototype.connect = function(dest, ...args) {
      if (dest !== this.context.destination) return connect.call(this, dest, ...args)
      if (!gates.has(dest)) {
        const gate = this.context.createGain()
        gate.gain.value = 0
        connect.call(gate, dest)
        gates.set(dest, gate)
      }
      connect.call(this, gates.get(dest), ...args)
      log.muted++
      return dest
    }
    const start = AudioBufferSourceNode.prototype.start
    AudioBufferSourceNode.prototype.start = function(when = 0, ...args) {
      const ctx = log.ctx = this.context, b = this.buffer
      const now = ctx.currentTime, wall = performance.now()
      start.call(this, when, ...args)
      // CPAL aynı AudioBuffer'ı sonraki çağrıda yeniden doldurur.
      let first = b.length, peak = 0, nonzero = 0
      for (let c = 0; c < b.numberOfChannels; c++) {
        const samples = b.getChannelData(c)
        for (let i = 0; i < samples.length; i++) {
          const a = Math.abs(samples[i])
          if (!Number.isFinite(a)) log.invalid++
          if (a > 0) { nonzero++; first = Math.min(first, i); peak = Math.max(peak, a) }
        }
      }
      log.rows.push({ now, wall, when, first, peak, nonzero, duration: b.duration, length: b.length })
    }
  })
  const ready = scene => page.waitForSelector('body[data-ready="true"][data-scene="' + scene + '"]')
  await page.goto(url + '/?scene=flight')
  await ready('flight')
  await page.evaluate(() => {
    const canvas = document.querySelector('canvas'), tick = globalThis.engineFrame
    if (canvas.width !== 1920 || canvas.height !== 1080 || !canvas.getContext('webgpu').getConfiguration()) {
      throw Error('1920 × 1080 WebGPU gerekli')
    }
    globalThis.engineFrame = (...args) => {
      const packet = tick(...args)
      soundTest.frames++
      if (args[5]) for (let i = 0; i < packet.length;) {
        const op = packet[i], off = i + 16 + (op & 16 ? op === 22 ? 6 : 3 : 0)
        const end = off + packet[i + 15]
        if (op === 10 && Math.abs(packet[i + 2] - .35) < .001) {
          soundTest.clips.push([Math.sign(args[5]), String.fromCharCode(...packet.subarray(off, end))])
        }
        i = end
      }
      return packet
    }
  })
  await page.waitForFunction(() => soundTest.frames >= 32)
  const before = await page.evaluate(() => soundTest.rows.length)
  await page.mouse.click(960, 540)
  await page.waitForFunction(() => soundTest.rows.some(r => r.nonzero) && soundTest.ctx.currentTime > 1)
  const t = await page.evaluate(() => soundTest.ctx.currentTime)
  await page.waitForFunction(t => soundTest.ctx.currentTime >= t + 5, t)
  // İlk sağ ok otomatik uçuşu devralır. Sonraki iki tuş mutlaka klip değiştirmeli.
  for (const key of ['ArrowRight', 'ArrowLeft', 'ArrowRight']) {
    await page.keyboard.down(key)
    await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))
    await page.keyboard.up(key)
  }
  await page.selectOption('#scene-select','physics')
  await ready('physics')
  const quiet = await page.evaluate(() => soundTest.ctx.currentTime + .5)
  await page.waitForFunction(t => soundTest.ctx.currentTime >= t + .5, quiet)
  const restart = await page.evaluate(() => soundTest.rows.length)
  await page.selectOption('#scene-select','flight')
  await ready('flight')
  await page.waitForFunction(n => soundTest.rows.slice(n).some(r => r.nonzero), restart)
  const result = await page.evaluate(({ t, quiet, restart }) => {
    const { ctx, rows, muted, clips, invalid, click } = soundTest
    const first = rows.find(r => r.nonzero), rate = ctx.sampleRate
    const at = first.when + first.first / rate, leads = [], gaps = []
    let nonzero = 0, silent = 0, peak = 0
    for (const [i, r] of rows.entries()) {
      if (r.now < t || r.now >= t + 5) continue
      leads.push(1000 * (r.when - r.now))
      nonzero += r.nonzero
      if (!r.nonzero) silent++
      peak = Math.max(peak, r.peak)
      // Geç gelen tampon en erken currentTime'da başlar. Fiziksel çıkış gecikmesi ölçülmez.
      const p = rows[i-1]
      const gap = Math.max(r.now, r.when) - Math.max(p.now, p.when) - p.duration
      if (gap * rate > .5) gaps.push(gap * 1000)
    }
    const x = rows.slice(0, restart).filter(r => r.now >= quiet)
    return {
      rate, first_sample: Math.round((at - rows[0].when) * rate), first_context_s: at,
      first_after_click_ms: first.wall - click + 1000 * (at - first.now),
      window_s: 5, start_s: t, buffers: leads.length, frames_per_buffer: first.length, nonzero, silent, peak,
      lead_min_ms: Math.min(...leads), lead_mean_ms: leads.reduce((a,b) => a+b, 0) / leads.length,
      late: leads.filter(v => v < 0).length, gaps: gaps.length, max_gap_ms: Math.max(0, ...gaps),
      invalid, muted, total: rows.length, clips, physics_buffers: x.length,
      physics_nonzero: x.reduce((n,r) => n + r.nonzero, 0),
      returned: rows.slice(restart).some(r => r.nonzero), state: ctx.state,
    }
  }, { t, quiet, restart })
  return 'S01LIVE-' + encodeURIComponent(JSON.stringify({ before, ...result, errors })) + '-end'
}

assert.equal(process.argv.length, 3, 'node scripts/check-sound-live.mjs DİZİN')
const out = resolve(process.argv[2]), server = createServer(serve)
mkdirSync(out, { recursive: true })
server.listen(0, '127.0.0.1')
await once(server, 'listening')
const origin = 'http://127.0.0.1:' + server.address().port
const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
async function run(...args) {
  const { stdout } = await promisify(execFile)(cli[0], [...cli.slice(1), '--session=live' + process.pid, ...args], { timeout: 120000 })
  if (stdout.includes('### Error')) throw Error(stdout.slice(0, 1200))
  return stdout
}
try {
  await run('open', 'about:blank', '--browser', 'chrome')
  const text = await run('run-code', 'page => (' + measure.toString() + ')(page,' + JSON.stringify(origin) + ')')
  const match = text.match(/S01LIVE-(\S+?)-end/)
  assert(match, 'Canlı ses ölçümü eksik')
  const m = JSON.parse(decodeURIComponent(match[1]))
  writeFileSync(join(out, 'live.json'), JSON.stringify(m, null, 2) + '\n')
  console.log(m)
  assert.deepEqual(m.errors, [])
  assert(m.before === 0 && m.state === 'running' && m.total === m.muted && !m.invalid, 'İlk hareket veya sessiz çıkış')
  assert.deepEqual(m.clips.slice(-2), [[-1,'Glide'],[1,'Flight']])
  assert(m.physics_buffers > 0 && !m.physics_nonzero && m.returned, 'X ve E geçişleri')
  assert(m.buffers && m.nonzero && !m.silent && !m.gaps && !m.late, 'Canlı seste boşluk veya gecikme')
} finally {
  server.close()
  await run('close')
}
