const canvas = document.querySelector('canvas')
const status = document.querySelector('#status')
const loadingText = status.textContent
const dev = document.documentElement.hasAttribute('data-dev')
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
    await import('./host.js')
    return globalThis.engineFrame
  }
  const response = await fetch(new URL('game.js', import.meta.url), { redirect: 'error' })
  if (!response.ok) throw Error('game.js yüklenemedi.')
  const script = new Blob([await response.text(), '\nexport default __game.default'], {type:'text/javascript'})
  const url = URL.createObjectURL(script)
  try {
    const { default: create } = await import(url)
    return create('{}', 0)
  } finally {
    URL.revokeObjectURL(url)
  }
}

function resize() {
  const w = Math.max(1, Math.round(canvas.clientWidth * devicePixelRatio))
  const h = Math.max(1, Math.round(canvas.clientHeight * devicePixelRatio))
  if (canvas.width === w && canvas.height === h) return false
  if (canvas.width !== w) canvas.width = w
  if (canvas.height !== h) canvas.height = h
  return true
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
  resize()
  const engine = await create_engine(canvas)
  const loaded = files(engine)
  const bits = {KeyW:1, KeyA:2, KeyS:4, KeyD:8, ArrowLeft:16, ArrowRight:32}
  let last, sleep, time = 0, held = 0, pressed = 0, dx = 0, dy = 0, wheel = 0
  let down, dragging = false, point = [-1,-1], click
  function resetPointer() {
    if (down && canvas.hasPointerCapture(down.pointerId)) canvas.releasePointerCapture(down.pointerId)
    down = click = undefined
    point = [-1,-1]
    dragging = false
    dx = dy = wheel = 0
  }
  function reset() {
    last = undefined
    held = pressed = 0
    resetPointer()
  }
  function pause(hidden) {
    reset()
    clearTimeout(sleep)
    engine.pause_audio(hidden)
    if (hidden) sleep = setTimeout(() => engine.suspend_audio(), 200)
  }
  addEventListener('blur', reset)
  document.addEventListener('visibilitychange', () => pause(document.hidden))
  addEventListener('pagehide', () => pause(true))
  addEventListener('pageshow', () => pause(document.hidden))
  if (document.hidden) pause(true)
  addEventListener('keydown', e => {
    if (document.hidden || e.metaKey || e.ctrlKey || e.altKey || e.repeat) return
    engine.enable_audio()
    const bit = bits[e.code]
    if (!bit || (bit < 16 && e.shiftKey && e.code !== 'KeyS')) return
    e.preventDefault()
    held |= bit
    pressed |= bit
  })
  addEventListener('keyup', e => { held &= ~bits[e.code] })
  function move(e) {
    const x = e.clientX / canvas.clientWidth, y = e.clientY / canvas.clientHeight
    point = x >= 0 && y >= 0 && x < 1 && y < 1 ? [x,y] : [-1,-1]
    if (down?.pointerId !== e.pointerId) return
    const mx = e.clientX - down.clientX, my = e.clientY - down.clientY
    if (!dragging && mx*mx + my*my <= 16) return
    dx += mx * devicePixelRatio
    dy += my * devicePixelRatio
    dragging = true
    down = e
  }
  canvas.onpointerdown = e => {
    if (!e.isPrimary || e.button !== 0 || down) return
    engine.enable_audio()
    if (e.isTrusted) canvas.setPointerCapture(e.pointerId)
    down = e
    move(e)
  }
  canvas.onpointermove = e => {
    if (!e.isPrimary || (down && down.pointerId !== e.pointerId)) return
    if (down && !(e.buttons & 1)) resetPointer()
    move(e)
  }
  canvas.onpointerup = e => {
    if (down?.pointerId !== e.pointerId || e.button !== 0) return
    move(e)
    if (!dragging && point[0] >= 0) click = point
    down = undefined
    dragging = false
  }
  canvas.onpointercancel = canvas.onlostpointercapture = e => {
    if (down?.pointerId === e.pointerId) resetPointer()
  }
  canvas.onpointerleave = e => { if (e.isPrimary && !down) point = [-1,-1] }
  canvas.onwheel = e => {
    e.preventDefault()
    wheel += e.deltaY * [1,16,canvas.clientHeight][e.deltaMode]
  }
  let scriptError
  function frame(now) {
    if (resize()) resetPointer()
    const dt = last === undefined ? 1/60 : Math.min(0.1, Math.max(0, (now - last) / 1000))
    last = now
    const keys = held | pressed, axis = ((keys >> 5) - ((keys >> 4) & 1)) * dt
    const [x,y] = click ?? point
    const flags = Number(!!click) + 2 * Number(dragging)
    const hit = click && scriptError === undefined ? engine.pick(x, y) : undefined
    let packet
    try {
      packet = update(dt, time, dx, dy, wheel, axis, keys & 15, x, y, flags, hit)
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
    time += dt
    engine.tick(packet, dx, dy, wheel, axis, dt)
    click = undefined
    dx = dy = wheel = pressed = 0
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
