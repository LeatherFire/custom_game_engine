// S02 · node scripts/check-audio-lifecycle.mjs DİZİN
// Önceden derlenmiş dağıtım WASM'ı ve gerçek Chrome sekmeleriyle çalışır.
import assert from 'node:assert/strict'
import { execFile, spawn } from 'node:child_process'
import { once } from 'node:events'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { setTimeout as sleep } from 'node:timers/promises'
import { promisify } from 'node:util'
import { serve } from './dev.mjs'

assert.equal(process.argv.length, 3, 'node scripts/check-audio-lifecycle.mjs DİZİN')
const out = resolve(process.argv[2])
mkdirSync(out, { recursive: true })

// Yalnız test sunucusunun verdiği sürüm değişir. dist/game.js olduğu gibi kalır.
const game = readFileSync('dist/game.js', 'utf8')
const broken = {
  syntax: 'var __game = {',
  runtime: 'var __game = { default: () => () => { throw Error("S02 bozuk aday") } }',
  // Önce sıfırlama, ardından boş dosya yolu içeren geçersiz bir ses komutu.
  packet: 'var __game = { default: () => () => { const p = new Float32Array(32); p[16] = 11; return p } }',
}
let version = 'original', waiting = true
const requests = []
const server = createServer((req, res) => {
  if (req.url === '/game.js') {
    res.writeHead(200, { 'Content-Type': 'text/javascript', 'Cache-Control': 'no-store' })
    return res.end(broken[version] ?? game + '\n// S02 ' + version)
  }
  if (req.url.startsWith('/s02/')) {
    if (req.url === '/s02/release') waiting = false
    else version = req.url.slice(5)
    return res.writeHead(204).end()
  }
  if (req.url.endsWith('.wav')) {
    const row = { path: req.url, delayed: waiting, version, status: 'pending' }
    const start = Date.now()
    requests.push(row)
    res.once('close', () => {
      row.status = res.writableFinished ? 'finished' : 'aborted'
      row.elapsed_ms = Date.now() - start
    })
    // İlk üç yanıtı X ile sahne değişene dek tut. Uygulama bunları iptal etmeli.
    if (waiting) return
  }
  return serve(req, res)
})

function observe() {
  const log = globalThis.s02 = {
    contexts: [], rows: [], resets: [], visibility: [], frames: 0, muted: 0, invalid: 0, fetched: 0,
  }
  document.addEventListener('visibilitychange', event => {
    log.visibility.push({ hidden: document.hidden, trusted: event.isTrusted, at: performance.now() })
  })
  const read = window.fetch
  window.fetch = function(url, ...args) {
    if (String(url).endsWith('.wav')) log.fetched++
    return read.call(this, url, ...args)
  }
  // Sistem sesine dokunma. Her bağlamın son çıkışından önce sıfır kazanç uygula.
  const connect = AudioNode.prototype.connect, gates = new WeakMap()
  AudioNode.prototype.connect = function(dest, ...args) {
    if (dest !== this.context.destination) return connect.call(this, dest, ...args)
    if (!gates.has(dest)) {
      const gate = this.context.createGain()
      gate.gain.value = 0
      connect.call(gate, dest)
      gates.set(dest, gate)
      log.contexts.push(this.context)
    }
    connect.call(this, gates.get(dest), ...args)
    log.muted++
    return dest
  }
  const start = AudioBufferSourceNode.prototype.start
  AudioBufferSourceNode.prototype.start = function(...args) {
    start.apply(this, args)
    let peak = 0
    for (let i = 0; i < this.buffer.numberOfChannels; i++) {
      const samples = this.buffer.getChannelData(i)
      for (const x of samples) peak = Math.max(peak, Math.abs(x))
    }
    if (!Number.isFinite(peak)) log.invalid++
    log.rows.push({ at: performance.now(), peak, context: log.contexts.indexOf(this.context) })
  }
}

async function measure(page, origin, observe) {
  const errors = [], rejected = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('console', m => {
    const msg = m.text()
    if (msg.startsWith('Waiting for game.js')) rejected.push('syntax')
    else if (msg.startsWith('Kept previous game')) rejected.push('candidate')
    else if (m.type() === 'error' || (m.type() === 'warning' && /\.wav|audio/i.test(msg))) errors.push(msg)
  })
  await page.setViewportSize({ width: 1920, height: 1080 })
  await page.addInitScript(observe)
  const publish = v => page.evaluate(v => fetch('/s02/' + v).then(r => {
    if (!r.ok) throw Error('Deney sürümü sunulamadı')
  }), v)
  const ready = scene => page.waitForSelector('body[data-ready=true][data-scene=' + scene + ']')
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))
  const recent = async () => {
    const begin = await page.evaluate(() => s02.rows.length)
    await page.waitForFunction(n => s02.rows.length >= n + 8, begin)
    return page.evaluate(n => {
      const batch = s02.rows.slice(n, n + 8)
      return { buffers: batch.length, nonzero: batch.filter(r => r.peak > 0).length }
    }, begin)
  }
  await page.goto(origin + '/?scene=flight')
  await ready('flight')
  await page.evaluate(() => {
    const canvas = document.querySelector('canvas')
    if (canvas.width !== 1920 || canvas.height !== 1080 || !canvas.getContext('webgpu').getConfiguration()) {
      throw Error('1920 × 1080 WebGPU gerekli')
    }
    const frame = globalThis.engineFrame
    globalThis.engineFrame = (...args) => {
      const packet = frame(...args)
      s02.frames++
      if (packet[0] === 0) {
        let bindings = 0
        for (let i = 0; i < packet.length;) {
          const op = packet[i]
          if (op === 11) bindings++
          i += 16 + (op & 16 ? op === 22 ? 6 : 3 : 0) + packet[i + 15]
        }
        s02.resets.push(bindings)
      }
      return packet
    }
  })
  await page.mouse.click(960, 540)
  await page.waitForFunction(() => s02.fetched === 3 && s02.rows.length > 0)
  await sleep(700)
  await page.selectOption('#scene-select','physics')
  await ready('physics')
  const delayed = await recent()
  await publish('release')
  const restart = async () => {
    const n = await page.evaluate(() => s02.resets.length)
    await page.selectOption('#scene-select','flight')
    await page.waitForFunction(n => s02.resets.length > n, n)
    await ready('flight')
  }
  await restart()
  await page.waitForFunction(() => s02.rows.at(-1)?.peak > 0)
  const loaded = await recent()
  for (let i = 0; i < 8; i++) await restart()
  const repeated = await recent()

  // Aynı etkin oyunun hem bozuk aday hem de ardından gelen onarım boyunca sürdüğünü kontrol et.
  const reloads = []
  for (const kind of ['syntax', 'runtime', 'packet']) {
    const n = await page.evaluate(() => s02.resets.length)
    const report = page.waitForEvent('console', m => m.text().startsWith(
      kind === 'syntax' ? 'Waiting for game.js' : 'Kept previous game'))
    await publish(kind)
    await report
    const kept = await recent()
    const afterError = await page.evaluate(() => s02.resets.length)
    await publish('fixed-' + kind)
    await page.waitForFunction(n => s02.resets.length > n, n)
    const fixed = await recent()
    reloads.push({ kind, unwanted_resets: afterError - n, kept, fixed })
  }

  // Ayırt edilebilir bir takılma üret. Saat ilerlemezken 3,5 sn bekle, yalnız bir kez tıkla.
  await page.evaluate(() => s02.contexts.at(-1).suspend())
  const stoppedAt = await page.evaluate(() => s02.contexts.at(-1).currentTime)
  await sleep(3500)
  const stopped = await page.evaluate(() => ({
    state: s02.contexts.at(-1).state, time: s02.contexts.at(-1).currentTime, rows: s02.rows.length,
  }))
  await page.mouse.click(960, 540)
  await page.waitForFunction(n => s02.rows.slice(n).some(r => r.context === 0 && r.peak > 0), stopped.rows)
  const recovered = await recent()
  await page.selectOption('#scene-select','physics')
  await ready('physics')
  await sleep(400)
  const quiet = await recent()
  const result = await page.evaluate(() => ({
    frames: s02.frames, bindings_per_reset: s02.resets, requested: s02.fetched,
    contexts: s02.contexts.map(c => c.state), muted: s02.muted, total: s02.rows.length,
    invalid: s02.invalid, peak: Math.max(...s02.rows.map(r => r.peak)),
  }))
  return 'S02LIVE-' + encodeURIComponent(JSON.stringify({
    ...result, delayed, loaded, repeated, rejected, reloads,
    stalled_state: stopped.state, stalled_clock_delta: stopped.time - stoppedAt, recovered, quiet, errors,
  })) + '-end'
}

// Playwright'ın odak benzetimi arka plandaki sekmeyi de görünür tutuyor.
// Bu bölümü iki gerçek Chrome sekmesinde, yalnız bu sürece ait boru ile yürüt.
async function visibility() {
  const profile = mkdtempSync(join(tmpdir(), 'luma-s02-'))
  const path = process.env.CHROME_PATH || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
  const chrome = spawn(path, [
    '--headless=new', '--remote-debugging-pipe', '--user-data-dir=' + profile, '--mute-audio',
    '--no-first-run', '--no-default-browser-check', '--disable-background-networking', 'about:blank',
  ], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] })
  const closed = once(chrome, 'exit')
  const watchdog = setTimeout(() => chrome.kill('SIGKILL'), 100000)
  async function *replies() {
    let part = ''
    for await (const chunk of chrome.stdio[4].setEncoding('utf8')) {
      const records = (part + chunk).split('\0')
      part = records.pop()
      for (const raw of records) {
        const message = JSON.parse(raw)
        if (message.id) yield message
      }
    }
  }
  const stream = replies()
  let id = 0
  async function send(method, params, sessionId) {
    chrome.stdio[3].write(JSON.stringify({ id: ++id, method, params, sessionId }) + '\0')
    const { value } = await stream.next()
    if (value?.id !== id || value.error) throw Error(method + ' · ' + (value?.error?.message ?? 'Chrome kapandı'))
    return value.result
  }
  try {
    const main = await send('Target.createTarget', { url: 'about:blank' })
    const { sessionId } = await send('Target.attachToTarget', { ...main, flatten: true })
    const tab = (method, params) => send(method, params, sessionId)
    async function read(expression) {
      const { result, exceptionDetails } = await tab('Runtime.evaluate', { expression, returnByValue: true })
      if (exceptionDetails) throw Error(result.description)
      return result.value
    }
    async function until(expression) {
      const deadline = Date.now() + 25000
      while (!(await read(expression))) {
        if (Date.now() > deadline) throw Error('Beklenen koşul sağlanmadı · ' + expression)
        await sleep(100)
      }
    }
    await tab('Page.enable')
    await tab('Page.addScriptToEvaluateOnNewDocument', { source: '(' + observe.toString() + ')()' })
    await tab('Emulation.setDeviceMetricsOverride', { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false })
    await tab('Page.navigate', { url: origin + '/?scene=flight' })
    await until('document.body?.dataset.ready === "true" && !document.hidden')
    for (const type of ['mousePressed', 'mouseReleased']) {
      await tab('Input.dispatchMouseEvent', { type, x: 960, y: 540, button: 'left', clickCount: 1 })
    }
    await until('s02.rows.filter(r => r.peak > 0).length >= 8')
    const cover = await send('Target.createTarget', { url: 'about:blank' })
    await send('Target.activateTarget', cover)
    await until('document.hidden && s02.visibility.at(-1)?.hidden')
    await sleep(30500)
    const state = await read('s02.contexts[0].state')
    await send('Target.activateTarget', main)
    await until('!document.hidden && s02.rows.filter(r => r.at > s02.visibility.at(-1).at && r.peak > 0).length >= 8')
    const result = await read(`(() => {
      const [before, after] = s02.visibility.slice(-2)
      const hidden = s02.rows.filter(r => r.at >= before.at + 350 && r.at < after.at)
      const resumed = s02.rows.filter(r => r.at > after.at).slice(-8)
      return {
        hidden_ms: after.at - before.at, trusted: before.trusted && after.trusted && before.hidden && !after.hidden,
        buffers: hidden.length, nonzero: hidden.filter(r => r.peak > 0).length,
        contexts: s02.contexts.length, requested: s02.fetched, total: s02.rows.length, muted: s02.muted,
        invalid: s02.invalid, returned: { buffers: resumed.length, nonzero: resumed.filter(r => r.peak > 0).length },
      }
    })()`)
    return { ...result, hidden_state: state }
  } finally {
    await send('Browser.close').catch(() => {})
    await stream.return()
    await closed
    clearTimeout(watchdog)
    rmSync(profile, { recursive: true, force: true, maxRetries: 3 })
  }
}

server.listen(0, '127.0.0.1')
await once(server, 'listening')
const origin = 'http://127.0.0.1:' + server.address().port
const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx', '--yes', '--package', '@playwright/cli@0.1.26', 'playwright-cli']
async function run(...args) {
  const { stdout } = await promisify(execFile)(cli[0], [...cli.slice(1), '--session=s02' + process.pid, ...args], { timeout: 180000 })
  if (stdout.includes('### Error')) throw Error(stdout.slice(0, 1800))
  return stdout
}
try {
  await run('open', 'about:blank', '--browser', 'chrome')
  const text = await run('run-code', 'page => (' + measure.toString() + ')(page,' + JSON.stringify(origin) + ',' + observe.toString() + ')')
  const match = text.match(/S02LIVE-(\S+?)-end/)
  assert(match, 'Canlı deney sonucu alınamadı')
  const m = JSON.parse(decodeURIComponent(match[1]))
  await run('close')
  version = 'visibility'
  m.background = await visibility()
  writeFileSync(join(out, 'web.json'), JSON.stringify({ ...m, requests }, null, 2) + '\n')
  console.log(m)
  assert.deepEqual(m.errors, [])
  assert(m.muted === m.total && !m.invalid && m.peak > 0 && m.peak < 1)
  assert.equal(requests.length, m.requested + m.background.requested)
  assert.equal(m.requested, 6, 'Yenilemede hazır WAV tekrar istendi')
  assert.equal(m.background.requested, 3, 'Sekme dönüşünde hazır WAV tekrar istendi')
  assert.equal(m.background.hidden_state, 'suspended', 'Gizli sekmenin ses çıkışı açık kaldı')
  assert.equal(requests.filter(r => r.delayed && r.status === 'aborted').length, 3)
  assert.equal(m.delayed.nonzero + m.quiet.nonzero, 0)
  assert.deepEqual(m.bindings_per_reset, [0, ...Array(12).fill(4), 0])
  assert.deepEqual(m.rejected, ['syntax', 'candidate', 'candidate'])
  const audible = batch => batch.buffers > 0 && batch.nonzero === batch.buffers
  assert(m.reloads.every(r => !r.unwanted_resets && audible(r.kept) && audible(r.fixed)))
  assert(audible(m.loaded) && audible(m.repeated) && audible(m.background.returned) && audible(m.recovered))
  assert(m.background.hidden_ms >= 30000 && !m.background.nonzero && m.background.contexts === 1)
  assert(m.background.trusted && m.background.muted === m.background.total && !m.background.invalid)
  assert(m.stalled_state === 'suspended' && !m.stalled_clock_delta)
  assert.deepEqual(m.contexts, ['running'])
} finally {
  server.close()
  if (version !== 'visibility') await run('close')
}
