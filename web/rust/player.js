// Oyun ve motor aynı WASM modülünde. Bu katman yalnız tarayıcıya ait işleri yapar.
const canvas = document.querySelector('canvas')
const status = document.querySelector('#status')
let stopped = false
function fail(error) {
  stopped = true
  console.error(error)
  status.textContent = 'Oyun durdu.\n' + (error?.message ?? error)
  status.hidden = false
}

function resize() {
  const w = Math.max(1, Math.round(canvas.clientWidth * devicePixelRatio))
  const h = Math.max(1, Math.round(canvas.clientHeight * devicePixelRatio))
  if (canvas.width !== w) canvas.width = w
  if (canvas.height !== h) canvas.height = h
}

async function read(path) {
  const url = new URL(path, document.baseURI)
  if (url.origin !== location.origin || !url.pathname.startsWith(new URL('./assets/', document.baseURI).pathname))
    throw Error('Oyun dosyası assets/ dışında · ' + path)
  const response = await fetch(url, {signal: AbortSignal.timeout(15000), redirect:'error'})
  if (!response.ok) throw Error('Dosya yüklenemedi · ' + path)
  return new Uint8Array(await response.arrayBuffer())
}

async function main() {
  if (!navigator.gpu) throw Error('WebGPU ve güvenli bir bağlantı veya localhost gerekli.')
  const {default: init, start} = await import('./game.js')
  await init()
  resize()
  const engine = await start(canvas, 0)
  let last, sleep, held = 0, pressed = 0, dx = 0, dy = 0, zoom = 0
  let down, dragging = false, point = [-1,-1], click
  const bits = {KeyW:1, KeyA:2, KeyS:4, KeyD:8, ArrowLeft:16, ArrowRight:32}
  function reset() {
    last = down = click = undefined
    point = [-1,-1]
    dragging = false
    held = pressed = dx = dy = zoom = 0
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
    if (e.metaKey || e.ctrlKey || e.altKey || e.repeat) return
    engine.enable_audio()
    if (!bits[e.code] || (e.shiftKey && e.code !== 'KeyS')) return
    e.preventDefault()
    held |= bits[e.code]
    pressed |= bits[e.code]
  })
  addEventListener('keyup', e => { held &= ~bits[e.code] })
  function move(e) {
    point = [e.clientX / canvas.clientWidth, e.clientY / canvas.clientHeight]
    if (down?.pointerId !== e.pointerId) return
    const x = e.clientX - down.clientX, y = e.clientY - down.clientY
    if (!dragging && x*x + y*y <= 16) return
    dx += x * devicePixelRatio
    dy += y * devicePixelRatio
    dragging = true
    down = e
  }
  canvas.onpointerdown = e => {
    if (!e.isPrimary || e.button) return
    engine.enable_audio()
    canvas.setPointerCapture(e.pointerId)
    down = e
    move(e)
  }
  canvas.onpointermove = e => { if (e.isPrimary) move(e) }
  canvas.onpointerup = e => {
    if (down?.pointerId !== e.pointerId) return
    move(e)
    if (!dragging && point.every(n => n >= 0 && n < 1)) click = point
    down = undefined
    dragging = false
  }
  canvas.onpointercancel = reset
  canvas.onpointerleave = () => { point = [-1,-1] }
  canvas.onwheel = e => {
    e.preventDefault()
    zoom += e.deltaY * [1,16,canvas.clientHeight][e.deltaMode]
  }
  const regions = new Set()
  async function region(path) {
    if (regions.has(path)) return
    regions.add(path)
    try { engine.provide_region(path, await read(path)) }
    finally { regions.delete(path) }
  }
  async function sound(path, generation) {
    let bytes
    try { bytes = await read(path) }
    catch (error) { console.warn(error); bytes = new Uint8Array() }
    if (engine.sound_generation() === generation) engine.provide_sound(generation, path, bytes)
  }
  function frame(now) {
    if (stopped) return
    if (!document.hidden) {
      resize()
      const dt = last === undefined ? 1/60 : Math.min(0.1, (now - last) / 1000)
      last = now
      const keys = held | pressed, axis = ((keys >> 5) - ((keys >> 4) & 1)) * dt
      const [x,y] = click ?? point
      engine.tick_rust(dt, dx, dy, zoom, axis, keys & 15, x, y, Number(!!click) + 2*Number(dragging))
      click = undefined
      dx = dy = zoom = pressed = 0
      status.hidden = true
      for (let p; (p = engine.next_asset()); ) {
        const path = p
        read(path).then(data => engine.provide_asset(path, data), () => engine.asset_failed(path)).catch(fail)
      }
      for (let p; (p = engine.next_region()); ) region(p).catch(fail)
      for (let p; (p = engine.next_sound()); ) sound(p, engine.sound_generation()).catch(console.warn)
    }
    requestAnimationFrame(run)
  }
  function run(now) {
    try { frame(now) } catch (error) { fail(error) }
  }
  requestAnimationFrame(run)
}
main().catch(fail)
