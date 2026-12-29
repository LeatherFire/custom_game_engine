import { controls, resize } from './input.js'
import { checkpoint } from './checkpoint.js'

const canvas = document.querySelector('canvas')
const status = document.querySelector('#status')
const loadingText = status.textContent
const dev = document.documentElement.hasAttribute('data-dev')
const slot = checkpoint(document.documentElement.dataset?.gameId)
let stopped = false

function fail(error) {
  stopped = true
  console.error(error)
  status.textContent = 'Oyun durdu.\n' + (error?.message ?? error)
  status.hidden = false
  document.body.dataset.ready = 'false'
}

// JavaScriptCore ile aynı paketi kullan. Yalnız geliştirme sunucusu
// güncellemeleri izler ve önceki oyunun durumunu yeni adaya aktarır.
async function game() {
  if (dev) {
    globalThis.lumaCheckpoint = slot?.read
    await import('./host.js')
    return globalThis.engineFrame
  }
  const response = await fetch(new URL('game.js', import.meta.url), { redirect: 'error' })
  if (!response.ok) throw Error('game.js yüklenemedi.')
  const script = new Blob([await response.text(), '\nexport default __game.default'], {type:'text/javascript'})
  const url = URL.createObjectURL(script)
  try {
    const { default: create } = await import(url)
    return create('{}', 0, slot?.read())
  } finally {
    URL.revokeObjectURL(url)
  }
}

async function read(path, signal = AbortSignal.timeout(15000)) {
  if (!path.startsWith('assets/') || path.split('/').includes('..') || /[\\%?#:]/.test(path)) {
    throw Error('Geçersiz oyun dosyası · ' + path)
  }
  const response = await fetch(new URL(path, import.meta.url), {signal, redirect:'error'})
  if (!response.ok) throw Error('Dosya yüklenemedi · ' + path)
  return new Uint8Array(await response.arrayBuffer())
}

function files(engine) {
  let loading = 0, generation
  const regions = new Set(), sounds = new Set()
  async function model(path) {
    loading++
    let bytes
    try { bytes = await read(path) }
    catch (error) { console.error(error); engine.asset_failed(path) }
    if (bytes) engine.provide_asset(path, bytes)
    loading--
  }
  async function region(path) {
    if (regions.has(path)) return
    regions.add(path)
    let bytes
    try { bytes = await read(path) }
    catch (error) { console.warn(error); bytes = new Uint8Array() }
    regions.delete(path)
    engine.provide_region(path, bytes)
  }
  async function sound(path, id) {
    const controller = new AbortController()
    sounds.add(controller)
    let bytes
    try { bytes = await read(path, AbortSignal.any([controller.signal, AbortSignal.timeout(15000)])) }
    catch (error) {
      if (controller.signal.aborted) return
      console.warn(error)
      bytes = new Uint8Array()
    } finally { sounds.delete(controller) }
    if (engine.sound_generation() === id) engine.provide_sound(id, path, bytes)
  }
  return () => {
    let path
    while ((path = engine.next_asset())) model(path).catch(fail)
    while ((path = engine.next_region())) region(path).catch(fail)
    if (sounds.size && generation !== engine.sound_generation()) {
      for (const request of sounds) request.abort()
      sounds.clear()
    }
    while (sounds.size < 4 && (path = engine.next_sound())) {
      generation = engine.sound_generation()
      sound(path, generation).catch(console.warn)
    }
    return loading === 0
  }
}

async function main() {
  if (!navigator.gpu) throw Error('WebGPU ve güvenli bir bağlantı veya localhost gerekli.')
  const [{default: init, create_engine}, update] = await Promise.all([import('./luma.js'), game()])
  await init()
  resize(canvas)
  const engine = await create_engine(canvas)
  const loaded = files(engine)
  const input = controls(canvas, engine)
  let scriptError, result
  function frame(now) {
    const {dt, time, dx, dy, zoom, axis, keys, x, y, flags} = input.sample(now)
    const hit = (flags & 1) && scriptError === undefined ? engine.pick(x, y) : undefined
    let packet
    try {
      const pose = engine.character_frame()
      const events = engine.ui_events()
      const ack = result
      result = undefined
      const actions = engine.action_frame?.()
      const bindings = engine.binding_update?.()
      packet = pose || ack || actions || bindings
        ? update(dt, time, dx, dy, zoom, axis, keys, x, y, flags, hit, events, pose, ack, actions, bindings)
        : update(dt, time, dx, dy, zoom, axis, keys, x, y, flags, hit, events)
      if (scriptError !== undefined) status.textContent = loadingText
      scriptError = undefined
    } catch (error) {
      if (!dev) throw error
      // Sonraki güncellemenin bozuk bir oyun betiğini değiştirmesine izin ver.
      if (scriptError !== String(error)) {
        console.error(error)
        status.textContent = 'Oyun hatası.\n' + error
      }
      scriptError = String(error)
      packet = new Float32Array()
    }
    engine.tick(packet, dx, dy, zoom, axis, dt)
    if (packet.length && slot) {
      const record = engine.take_checkpoint()
      if (record !== undefined) result = slot.commit(record)
    }
    input.finish(dt)
    const ready = loaded() && scriptError === undefined
    if (ready !== status.hidden) {
      status.hidden = ready
      document.body.dataset.ready = String(ready)
    }
  }
  function run(now) {
    if (stopped) return
    try {
      if (!document.hidden) frame(now)
      requestAnimationFrame(run)
    } catch (error) { fail(error) }
  }
  requestAnimationFrame(run)
}
main().catch(fail)
