const canvas = document.querySelector('canvas')
const status = document.getElementById('status')
const scenes = ['main', 'car', 'architecture', 'nature', 'studio', 'studio-blue', 'chrome', 'sky', 'sunset', 'hall', 'atelier', 'atelier-detail', 'ridge']
const labels = ['Küp ve küre', 'Otomobil', 'Avlu', 'Orman', 'Işık odası', 'Işık odası · Mavi', 'Krom', 'Gökyüzü', 'Gün batımı', 'Işık galerisi', 'Cam atölyesi', 'Yakın plan', 'Çam sırtı']
const sceneKeys = [...Array.from('1234567890', digit => 'Digit' + digit), 'KeyT', 'KeyY', 'KeyP']
const params = new URLSearchParams(location.search)
const capture = params.get('capture') === '1'

function fail(error) {
  console.error(error)
  status.textContent = `Sahne gösterilemedi.\n${error?.message ?? error}`
  status.hidden = false
}

export async function readAsset(path) {
  const url = new URL(path, location.origin)
  if (url.origin !== location.origin || !url.pathname.startsWith('/assets/')) {
    throw new Error(`Dosya assets/ dizininde olmalı. ${path}`)
  }
  const response = await fetch(url)
  if (!response.ok) throw new Error(`Dosya yüklenemedi. ${path} (${response.status})`)
  return new Uint8Array(await response.arrayBuffer())
}
globalThis.readAsset = readAsset

function resize() {
  const width = Math.max(1, Math.round(canvas.clientWidth * devicePixelRatio))
  const height = Math.max(1, Math.round(canvas.clientHeight * devicePixelRatio))
  if (canvas.width !== width) canvas.width = width
  if (canvas.height !== height) canvas.height = height
}

async function start() {
  const skyTime = Math.fround(Number(params.get('skyTime') ?? 0))
  if (!Number.isFinite(skyTime) || skyTime < 0) throw new Error('skyTime sıfır veya pozitif bir saniye değeri olmalı.')
  if (!navigator.gpu) throw new Error('Bu sayfa için WebGPU destekli bir tarayıcı ve güvenli bağlantı veya localhost gerekiyor.')
  const [{ default: init, create_engine }] = await Promise.all([import('/luma.js'), import('/host.js')])
  await init()
  resize()
  const engine = await create_engine(canvas)
  const keys = new Set()
  let probes = params.get('gi') !== 'ssgi'
  let reflections = params.get('reflections') !== 'ssr'
  let dynamicSky = params.get('sky') !== 'static'
  let wind = params.get('wind') !== 'off'
  let lod = params.get('lod') !== 'off'
  let impostors = params.get('impostors') !== 'off'
  let occlusion = params.get('occlusion') !== 'off'
  let volumetricFog = params.get('fog') !== 'simple'
  let dof = params.get('dof') === '1'
  let glass = params.get('glass') !== 'off'
  let nextStats = 0
  function lighting() {
    engine.set_probe_gi(probes)
    engine.set_local_reflections(reflections)
    engine.set_dynamic_sky(dynamicSky)
    engine.set_wind(wind)
    engine.set_vegetation_lod(lod)
    engine.set_tree_impostors(impostors)
    engine.set_occlusion(occlusion)
    engine.set_volumetric_fog(volumetricFog)
    engine.set_depth_of_field(dof)
    engine.set_transmission(glass)
    const url = new URL(location.href)
    if (glass) url.searchParams.delete('glass')
    else url.searchParams.set('glass', 'off')
    document.body.dataset.glass = glass ? 'on' : 'off'
    if (volumetricFog) url.searchParams.delete('fog')
    else url.searchParams.set('fog', 'simple')
    document.body.dataset.fog = volumetricFog ? 'volume' : 'simple'
    if (dof) url.searchParams.set('dof', '1')
    else url.searchParams.delete('dof')
    document.body.dataset.dof = dof ? 'on' : 'off'
    if (dynamicSky) url.searchParams.delete('sky')
    else url.searchParams.set('sky', 'static')
    document.body.dataset.sky = dynamicSky ? 'dynamic' : 'static'
    if (wind) url.searchParams.delete('wind')
    else url.searchParams.set('wind', 'off')
    document.body.dataset.wind = wind ? 'on' : 'off'
    if (lod) url.searchParams.delete('lod')
    else url.searchParams.set('lod', 'off')
    document.body.dataset.lod = lod ? 'on' : 'off'
    if (impostors) url.searchParams.delete('impostors')
    else url.searchParams.set('impostors', 'off')
    document.body.dataset.impostors = lod && impostors ? 'on' : 'off'
    if (occlusion) url.searchParams.delete('occlusion')
    else url.searchParams.set('occlusion', 'off')
    document.body.dataset.occlusion = occlusion ? 'on' : 'off'
    if (reflections) url.searchParams.delete('reflections')
    else url.searchParams.set('reflections', 'ssr')
    document.body.dataset.reflections = reflections ? 'local' : 'ssr'
    if (probes) url.searchParams.delete('gi')
    else url.searchParams.set('gi', 'ssgi')
    history.replaceState(null, '', url)
    document.body.dataset.gi = probes ? 'hybrid' : 'ssgi'
    nextStats = 0
    updateTitle()
  }
  function updateTitle(hidden) {
    const label = hidden === undefined ? 'Eleme açık' : hidden + ' nesne elendi'
    document.title = ['Luma', lantern ? 'Fener' : labels[slot], occlusion ? label : 'Eleme kapalı',
      glass ? 'Saydam cam' : 'Opak cam',
      wind ? 'Rüzgâr açık' : 'Rüzgâr kapalı', !lod ? 'LOD kapalı' : impostors ? 'LOD + Impostor' : 'LOD açık',
      volumetricFog ? 'Hacimsel sis' : 'Basit sis',
      dof ? 'Sığ odak' : 'Tam netlik', dynamicSky ? 'Bulutlar' : 'Panorama',
      probes ? 'Hibrit GI' : 'SSGI', reflections ? 'Yerel + SSR' : 'SSR'].join(' · ')
  }
  let dx = 0, dy = 0, wheel = 0, time = 0, loading = 0
  let settledFrames = 0
  let slot = 0, lantern = false
  function select(name) {
    const index = scenes.indexOf(name)
    lantern = name === 'lantern'
    if (index >= 0) {
      slot = index
      globalThis.selectScene(index)
      time = 0
    }
    engine.set_model(lantern)
    dx = dy = wheel = 0
    const url = new URL(location.href)
    const active = lantern ? 'lantern' : scenes[slot]
    if (active === 'main') url.searchParams.delete('scene')
    else url.searchParams.set('scene', active)
    history.replaceState(null, '', url)
    lighting()
    document.body.dataset.ready = 'false'
    document.body.dataset.scene = active
    status.hidden = false
  }
  select(params.get('scene') ?? 'main')
  engine.set_sky_time(skyTime)
  canvas.addEventListener('pointerdown', event => canvas.setPointerCapture(event.pointerId))
  canvas.addEventListener('pointermove', event => {
    if (canvas.hasPointerCapture(event.pointerId)) {
      dx += event.movementX
      dy += event.movementY
    }
  })
  canvas.addEventListener('wheel', event => {
    event.preventDefault()
    wheel += event.deltaY * [1, 16, canvas.clientHeight][event.deltaMode]
  }, { passive: false })
  addEventListener('keydown', event => {
    if (capture || event.metaKey || event.ctrlKey || event.altKey) return
    if (!event.repeat && event.code === 'KeyW') {
      wind = !wind
      lighting()
    }
    if (!event.repeat && event.code === 'KeyL') {
      lod = !lod
      lighting()
    }
    if (!event.repeat && event.code === 'KeyI') {
      impostors = !impostors
      lighting()
    }
    if (!event.repeat && event.code === 'KeyO') {
      occlusion = !occlusion
      lighting()
    }
    if (!event.repeat && event.code === 'KeyF') {
      volumetricFog = !volumetricFog
      lighting()
    }
    if (!event.repeat && event.code === 'KeyB') {
      dof = !dof
      lighting()
    }
    if (!event.repeat && event.code === 'KeyV') {
      glass = !glass
      lighting()
    }
    if (!event.repeat && event.code === 'KeyC') {
      dynamicSky = !dynamicSky
      lighting()
    }
    if (!event.repeat && event.code === 'KeyR') {
      reflections = !reflections
      lighting()
    }
    if (!event.repeat && event.code === 'KeyG') {
      probes = !probes
      lighting()
    }
    if (!event.repeat && event.code === 'KeyM') select(lantern ? null : 'lantern')
    const index = sceneKeys.indexOf(event.code)
    if (!event.repeat && index >= 0) select(scenes[index])
    keys.add(event.code)
  })
  addEventListener('keyup', event => keys.delete(event.code))
  addEventListener('blur', () => keys.clear())

  async function load(path) {
    loading++
    let bytes
    try {
      bytes = await readAsset(path)
    } catch (error) {
      console.error(error)
      bytes = new Uint8Array()
    }
    engine.provide_asset(path, bytes)
    loading--
    // Native capture waits for all assets before its fixed 32-frame warmup.
    // Ignore elapsed loader frames when sampling clouds and wind in WebGPU.
    if (capture && !loading) engine.set_sky_time(skyTime)
  }

  let last = performance.now(), scriptError
  function render(now) {
    try {
      resize()
      const dt = capture ? 1 / 60 : Math.min(0.1, Math.max(0, (now - last) / 1000))
      last = now
      time += dt
      const key = (Number(keys.has('ArrowRight')) - Number(keys.has('ArrowLeft'))) * dt
      let packet
      try {
        if (capture) dx = dy = wheel = 0
        packet = globalThis.engineFrame(dt, capture ? settledFrames * dt : time, dx, dy, wheel, key)
        scriptError = undefined
      } catch (error) {
        // Keep polling for fixes even if a later game tick throws.
        if (scriptError !== String(error)) console.error(error)
        scriptError = String(error)
        packet = new Float32Array()
      }
      engine.tick(packet, dx, dy, wheel, key, dt)
      dx = dy = wheel = 0
      let path
      while ((path = engine.next_asset())) load(path).catch(fail)
      if (loading > 0) {
        settledFrames = 0
        status.hidden = false
        document.body.dataset.ready = 'false'
      } else if (!status.hidden) {
        status.hidden = true
        document.body.dataset.ready = 'true'
      }
      if (!loading && occlusion && (now >= nextStats || capture && settledFrames === 31)) {
        updateTitle(engine.occluded_objects())
        nextStats = now + 500
      }
      // Match native --capture for the demos, including TAA jitter
      // and exposure adaptation. Live playback never stops at this point.
      if (capture && !loading && ++settledFrames === 32) {
        document.body.dataset.captured = 'true'
        return
      }
      requestAnimationFrame(render)
    } catch (error) {
      fail(error)
    }
  }
  requestAnimationFrame(render)
}

start().catch(fail)
