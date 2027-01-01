// B03 · Metal ile aynı hazır paketleri bir kez, aynı sırada oynat.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { join } from 'node:path'
import { promisify } from 'node:util'
import { serve } from './dev.mjs'

const columns = 'frame ns resident pending near near_missing requested loaded evicted failed transferred_bytes gpu_bytes wanted peak_pending'.split(' ')

// Her rotanın kendi WebGPU cihazı, WASM belleği ve geçmişi var. Gizli bir
// yükleme karesi eklemek ilk rüzgâr, TAA ve su örneklerini kaydırır.
async function prepare({ assets, view, probes, profile }) {
  const response = await fetch('/packets.bin')
  if (!response.ok) throw Error('Kare paketleri okunamadı')
  const bytes = new DataView(await response.arrayBuffer())
  const packets = []
  for (let p = 0; p < bytes.byteLength;) {
    if (p + 8 > bytes.byteLength) throw Error('Eksik paket başlığı')
    const count = bytes.getUint32(p, true)
    const shot = bytes.getUint32(p + 4, true)
    p += 8
    if (shot > 1 || p + count * 4 > bytes.byteLength) throw Error('Geçersiz paket · ' + packets.length)
    const packet = new Float32Array(count)
    for (let i = 0; i < count; i++, p += 4) packet[i] = bytes.getFloat32(p, true)
    packets.push({ packet, shot })
  }
  if (!packets.length) throw Error('Boş rota')
  if (view && view.length !== packets.length * 4) throw Error('Geçersiz kamera kaydı')

  const { default: init, create_engine } = await import('/luma.js')
  await init()
  const canvas = document.querySelector('canvas')
  if (devicePixelRatio !== 1 || canvas.width !== 1920 || canvas.height !== 1080) throw Error('1080p gerekli')
  const engine = await create_engine(canvas)
  const { device } = canvas.getContext('webgpu').getConfiguration()
  const errors = []
  device.addEventListener('uncapturederror', e => errors.push(e.error.message))
  const read = async path => {
    const url = new URL(path, location.origin)
    if (url.origin !== location.origin || !url.pathname.startsWith('/assets/')) throw Error(path)
    const response = await fetch(url, { signal: AbortSignal.timeout(10000) })
    if (!response.ok) throw Error(path + ' · ' + response.status)
    return new Uint8Array(await response.arrayBuffer())
  }
  await Promise.all(assets.map(async path => engine.preload_asset(path, await read(path))))

  const pending = new Map()
  function request(path) {
    if (pending.has(path)) throw Error('Yinelenen bölge isteği · ' + path)
    pending.set(path, read(path).then(data => engine.provide_region(path, data))
      .catch(e => errors.push(String(e))).finally(() => pending.delete(path)))
  }
  const dt = Math.fround(1 / 60)
  const rows = [], gi = []
  let profiling = false
  globalThis.advance = async () => {
    while (rows.length < packets.length) {
      const index = rows.length
      const { packet, shot } = packets[index]
      if (profile && index === 32) profiling = engine.set_gpu_profiling(true, false)
      const start = performance.now()
      if (view) engine.tick(packet, view[index*4], view[index*4+1], view[index*4+2], view[index*4+3], dt)
      else engine.tick(packet, 0, 0, 0, 0, dt)
      let path
      while ((path = engine.next_region())) request(path)
      await device.queue.onSubmittedWorkDone()
      const ns = Math.round((performance.now() - start) * 1e6)
      rows.push([index, ns, ...engine.stream_stats()])
      // H08 görsel tekrarı. Metal distance_check ile aynı ilk sekiz alan.
      if (probes) {
        const events = engine.probe_events()
        // H11 · WebGPU'da reflection_work'un çizim ve merkez maskeleri açık.
        gi.push([index, ...events.slice(0,8), events[10], events[11]])
      }
      if ((path = engine.next_asset())) throw Error('Ön yüklemede eksik dosya · ' + path)
      if (errors.length) throw Error(errors.join('\n'))
      if (shot) {
        // Tarayıcının sunumunu bekle. Bu arada benzetim ilerlemez.
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
        return index
      }
    }
    return -1
  }
  async function gpuReport() {
    if (packets.length <= 32) return 'insufficient frames'
    if (!profiling) return 'unsupported'
    // Son sorguların kopyalanmasını bekle. Ekstra bir simülasyon karesi çizme.
    for (let attempt = 0; attempt < 12; attempt++) {
      await device.queue.onSubmittedWorkDone()
      const report = engine.benchmark_profile()
      if (report) {
        const [frames, skipped] = report.split('\t', 2).map(Number)
        // Profiler en fazla son 180 geçerli kareyi tutar.
        if (frames + skipped === packets.length - 32 || (frames === 180 && attempt >= 2)) {
          return report + '\n'
        }
      }
      await new Promise(resolve => setTimeout(resolve, 4))
    }
    throw Error('WebGPU zaman damgaları eksik')
  }
  globalThis.finish = async () => {
    await Promise.all(pending.values())
    const skin = [...engine.skin_stats()]
    const gpu = profile ? await gpuReport() : undefined
    engine.free()
    device.destroy()
    if (errors.length) throw Error(errors.join('\n'))
    return {rows, skin, gi, gpu}
  }
}

async function replay(page, { origin, assets, out, view, probes, profile }, init) {
  const errors = []
  const onError = e => errors.push(String(e))
  const onConsole = m => { if (m.type() === 'error') errors.push(m.text()) }
  page.on('pageerror', onError)
  page.on('console', onConsole)
  try {
    await page.setViewportSize({ width: 1920, height: 1080 })
    await page.goto(origin + '/distance')
    await page.evaluate(init, { assets, view, probes, profile })
    for (;;) {
      const frame = await page.evaluate(() => globalThis.advance())
      if (frame < 0) break
      await page.screenshot({ path: out + '/' + String(frame).padStart(3, '0') + '.png' })
    }
    const rows = await page.evaluate(() => globalThis.finish())
    if (errors.length) throw Error(errors.join('\n'))
    return 'B03-' + encodeURIComponent(JSON.stringify(rows)) + '-end'
  } finally {
    page.off('pageerror', onError)
    page.off('console', onConsole)
  }
}

export async function recordDistances(dirs, build) {
  let packets
  const served = new Set()
  const server = createServer((req, res) => {
    if (build && (req.url === '/luma.js' || req.url === '/luma_bg.wasm')) {
      served.add(req.url)
      const type = req.url.endsWith('.wasm') ? 'application/wasm' : 'text/javascript'
      res.writeHead(200, { 'Content-Type': type, 'Cache-Control': 'no-store' })
      res.end(readFileSync(join(build, req.url.slice(1))))
    } else if (req.url === '/packets.bin' && packets) {
      res.writeHead(200, { 'Content-Type': 'application/octet-stream', 'Cache-Control': 'no-store' })
      res.end(packets)
    } else if (req.url === '/distance') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' })
      res.end('<!doctype html><link rel="icon" href="data:,"><style>body{margin:0}canvas{display:block}</style><canvas width="1920" height="1080"></canvas>')
    } else return serve(req, res)
  })
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  const origin = 'http://127.0.0.1:' + server.address().port
  const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx', '--yes', '--package', '@playwright/cli@0.1.26', 'playwright-cli']
  const run = async (...args) => {
    const { stdout } = await promisify(execFile)(cli[0], [...cli.slice(1), '--session=distance' + process.pid, ...args],
      { timeout: 180000, maxBuffer: 4 * 1024 * 1024 })
    if (stdout.includes('### Error')) throw Error(stdout.slice(0, 1400))
    return stdout
  }
  try {
    await run('open', 'about:blank', '--browser', 'chrome')
    for (const dir of dirs) {
      packets = readFileSync(join(dir, 'packets.bin'))
      const assets = JSON.parse(readFileSync(join(dir, 'assets.json'), 'utf8'))
      assert(Array.isArray(assets) && assets.every(path => typeof path === 'string'))
      const out = join(dir, 'web')
      mkdirSync(out)
      const controls = join(dir, 'view.bin')
      let view
      if (existsSync(controls)) {
        const data = readFileSync(controls)
        assert.equal(data.length % 16, 0)
        view = Array.from({ length: data.length / 4 }, (_, i) => data.readFloatLE(i*4))
      }
      if (view) assert(view.every(Number.isFinite))
      served.clear()
      const profile = process.env.LUMA_SKIN_PROFILE === '1'
      const options = JSON.stringify({ origin, assets: [...new Set(assets)], out, view, probes: !!build, profile })
      const result = await run('run-code', 'page => (' + replay.toString() + ')(page,' + options + ',' + prepare.toString() + ')')
      const encoded = result.match(/B03-(\S+?)-end/)
      if (!encoded) throw Error('Eksik WebGPU ölçümü · ' + result.slice(0, 300))
      const {rows, skin, gi, gpu} = JSON.parse(decodeURIComponent(encoded[1]))
      if (profile) writeFileSync(join(dir, 'web-gpu.txt'), gpu)
      if (build) {
        assert.equal(served.size, 2, 'Seçilen JS ve WASM birlikte sunulmalı')
        const fields = 'frame moved changed static live record reuse samples bytes'.split(' ')
        assert(gi.length===rows.length && gi.every(row=>row.length===fields.length+2))
        const table = (file, header, data) => writeFileSync(join(dir, file),
          [header,...data].map(row=>row.join('\t')).join('\n')+'\n')
        table('web-gi.tsv', fields, gi.map(row=>row.slice(0,fields.length)))
        if (process.env.LUMA_REFLECTION_STATS) {
          table('web-reflections.tsv', ['frame','drawn','moved','kept_empty'], gi.map(row=>{
            const [drawn,moved] = row.slice(-2)
            return [row[0],drawn,moved,moved & ~drawn]
          }))
        }
      }
      if (skin[0]) writeFileSync(join(dir, 'web-skin.json'), JSON.stringify(skin))
      assert(rows.length && rows.every((row, i) => row.length === columns.length && row[0] === i &&
        row[1] > 0 && row.every(Number.isSafeInteger) && row[9] === 0), 'WebGPU sayaç hatası · ' + dir)
      writeFileSync(join(dir, 'web.tsv'), [columns, ...rows].map(row => row.join('\t')).join('\n') + '\n')
      console.log('WebGPU ·', rows.length, 'kare ·', dir)
    }
  } finally {
    server.close()
    await run('close')
  }
}
