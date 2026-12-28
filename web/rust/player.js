import { controls, resize } from '../project/input.js'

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
  resize(canvas)
  const engine = await start(canvas, 0)
  for (const id of typeof __LUMA_SCENES__ === 'undefined' ? [] : __LUMA_SCENES__) {
    if (!/^[A-Za-z0-9][A-Za-z0-9_-]{0,79}$/.test(id)) throw Error('Geçersiz sahne adı')
    const response=await fetch('./scenes/'+id+'.luma.scene.json',{mode:'same-origin',redirect:'error',signal:AbortSignal.timeout(15000)})
    if (!response.ok) throw Error('Sahne açılamadı · '+id)
    engine.register_scene(id,await response.text())
  }
  const input = controls(canvas, engine)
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
      const {dt, dx, dy, zoom, axis, keys, x, y, flags} = input.sample(now)
      engine.tick_rust(dt, dx, dy, zoom, axis, keys, x, y, flags)
      input.finish(dt)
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
