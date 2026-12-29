const canvas = document.querySelector('canvas')
const status = document.getElementById('status')
const scenes = ['main', 'car', 'architecture', 'nature', 'studio', 'studio-blue', 'chrome', 'sky', 'sunset', 'hall', 'atelier', 'atelier-detail', 'ridge', 'lake', 'river', 'sea', 'ocean', 'valley', 'physics', 'flight', 'input', 'walk', 'loft', 'loft-detail', 'listening', 'listening-detail', 'night', 'night-desk', 'night-window', 'night-plan', 'night-tour']
const labels = ['Küp ve küre', 'Otomobil', 'Avlu', 'Orman', 'Işık odası', 'Işık odası · Mavi', 'Krom', 'Gökyüzü', 'Gün batımı', 'Işık galerisi', 'Cam atölyesi', 'Yakın plan', 'Çam sırtı', 'Orman Gölü', 'Orman Nehri', 'Ege Koyu', 'Açık Okyanus', 'Dağ Vadisi', 'Fizik Atölyesi', 'Turna Göleti', 'Giriş Deneyi', 'Çam Geçidi', 'Bahçe Salonu', 'Salon · Yakın plan', 'Plak Odası', 'Pikap · Yakın plan', 'Gece Vardiyası 16', '16 · Konsol', '16 · Pencere', '16 · Plan', '16 · Kamera turu']
const keyBits = { KeyW: 1, KeyA: 2, KeyS: 4, KeyD: 8, ArrowLeft: 16, ArrowRight: 32 }
const wasd = 15
const params = new URLSearchParams(location.search)
const capture = params.get('capture') === '1'

function fail(error) {
  console.error(error)
  status.textContent = `Sahne gösterilemedi.\n${error?.message ?? error}`
  status.hidden = false
}

export async function readAsset(path, signal) {
  const url = new URL(path, location.origin)
  if (url.origin !== location.origin || !url.pathname.startsWith('/assets/')) {
    throw new Error(`Dosya assets/ dizininde olmalı. ${path}`)
  }
  const response = await fetch(url, {signal})
  if (!response.ok) throw new Error(`Dosya yüklenemedi. ${path} (${response.status})`)
  return new Uint8Array(await response.arrayBuffer())
}
globalThis.readAsset = readAsset

function resize() {
  const width = Math.max(1, Math.round(canvas.clientWidth * devicePixelRatio))
  const height = Math.max(1, Math.round(canvas.clientHeight * devicePixelRatio))
  if (canvas.width === width && canvas.height === height) return false
  if (canvas.width !== width) canvas.width = width
  if (canvas.height !== height) canvas.height = height
  return true
}

// Read a single summary a few times a second, independently of game packets.
// The longest stage sets the chart scale because stages can overlap.
function gpuPanel(engine) {
  const panel = document.getElementById('gpu-profile')
  const detail = params.get('profile') === 'detail'
  panel.querySelector('footer div').hidden = !detail
  const message = panel.querySelector('p')
  const report = panel.querySelector('div')
  const span = report.querySelector('strong')
  const samples = report.querySelector('span')
  const list = report.querySelector('ol')
  const ms = value => Number(value).toFixed(2).replace('.', ',') + ' ms'
  const rows = []
  let next = 0
  let enabled = false
  let supported = false

  function pending() {
    report.hidden = true
    message.hidden = false
    panel.dataset.state = supported ? 'waiting' : 'unsupported'
    message.textContent = supported ? 'Ölçümler bekleniyor…' : 'Bu oturumda GPU süreleri okunamıyor.'
  }
  function set(active) {
    if (enabled || active) supported = engine.set_gpu_profiling(active, detail)
    enabled = active
    panel.hidden = !enabled
    document.body.dataset.profile = enabled ? 'on' : 'off'
    if (enabled) pending()
    else panel.dataset.state = 'off'
    next = 0
  }
  set(detail || params.get('profile') === '1')
  return {
    invalidate() {
      if (enabled && supported) pending()
      next = 0
    },
    toggle() {
      set(!enabled)
      const url = new URL(location.href)
      if (enabled) url.searchParams.set('profile', detail ? 'detail' : '1')
      else url.searchParams.delete('profile')
      history.replaceState(null, '', url)
    },
    update(now, final) {
      if (!enabled || !supported || (now < next && !final)) return
      next = now + 400
      const text = engine.gpu_profile()
      if (!text) return pending()
      const [summary, ...stages] = text.split('\n')
      const [frames, interval] = summary.split('\t')
      span.textContent = ms(interval)
      samples.textContent = frames + ' kare ortalaması'
      let peak = 0
      stages.forEach((stage, i) => {
        if (!rows[i]) {
          const row = document.createElement('li')
          row.append(document.createElement('span'), document.createElement('small'), document.createElement('span'))
          list.append(row)
          rows.push(row)
        }
        const [label, mean, active] = stage.split('\t')
        const row = rows[i]
        row.hidden = false
        row.children[0].textContent = label
        row.children[1].textContent = active === frames ? '' : active + '/' + frames
        row.children[2].textContent = ms(mean)
        peak = Math.max(peak, Number(mean))
        row.style.setProperty('--bar', (peak ? Number(mean) / peak * 100 : 0) + '%')
      })
      for (let i = stages.length; i < rows.length; i++) rows[i].hidden = true
      message.hidden = true
      report.hidden = false
      panel.dataset.state = 'ready'
    },
  }
}

async function start() {
  const skyTime = Math.fround(Number(params.get('skyTime') ?? 0))
  if (!Number.isFinite(skyTime) || skyTime < 0) throw new Error('skyTime sıfır veya pozitif bir saniye değeri olmalı.')
  if (!navigator.gpu) throw new Error('Bu sayfa için WebGPU destekli bir tarayıcı ve güvenli bağlantı veya localhost gerekiyor.')
  const [{ default: init, create_engine }] = await Promise.all([import('/luma.js'), import('/host.js')])
  await init()
  resize()
  const engine = await create_engine(canvas)
  const profile = gpuPanel(engine)
  let held = 0, pressed = 0, firstFrame = true
  let probes = params.get('gi') !== 'ssgi'
  let reflections = params.get('reflections') !== 'ssr'
  let dynamicSky = params.get('sky') !== 'static'
  let wind = params.get('wind') !== 'off'
  const water = params.get('water') !== 'off'
  engine.set_water(water)
  document.body.dataset.water = water ? 'on' : 'off'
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
    const staticLod = lod && params.get('staticLod') !== 'off'
    engine.set_static_lod(staticLod)
    document.body.dataset.staticLod = staticLod ? 'on' : 'off'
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
    profile.invalidate()
    updateTitle()
  }
  // Until the new scene's first packet, the engine still describes the old scene.
  function wantsMovement() {
    if (lantern) return false
    if (!firstFrame) return engine.wants_movement()
    return ['input', 'walk'].includes(scenes[slot]) || scenes[slot].startsWith('night')
  }
  function updateTitle(hidden) {
    if (wantsMovement()) {
      const controls = scenes[slot].startsWith('night') ? 'WASD Yürü · Sürükle Bak · Tıkla Kullan'
        : scenes[slot] === 'walk' ? 'WASD Yürü · Sürükle Bak · Tekerlek Yaklaş' : 'WASD Hareket · Tıkla · Sürükle'
      document.title = ['Luma', labels[slot], controls].join(' · ')
      return
    }
    const label = hidden === undefined ? 'Eleme açık' : hidden + ' nesne elendi'
    document.title = ['Luma', lantern ? 'Fener' : labels[slot], occlusion ? label : 'Eleme kapalı',
      glass ? 'Saydam cam' : 'Opak cam',
      wind ? 'Rüzgâr açık' : 'Rüzgâr kapalı', !lod ? 'LOD kapalı' : impostors ? 'LOD + Impostor' : 'LOD açık',
      volumetricFog ? 'Hacimsel sis' : 'Basit sis',
      dof ? 'Sığ odak' : 'Tam netlik', dynamicSky ? 'Bulutlar' : 'Panorama',
      probes ? 'Hibrit GI' : 'SSGI', reflections ? 'Yerel + SSR' : 'SSR'].join(' · ')
  }
  let dx = 0, dy = 0, wheel = 0, time = 0, loading = 0
  let pointerId = null, dragging = false
  let px = -1, py = -1, clickX = -1, clickY = -1
  let lastX = 0, lastY = 0
  function cancelPointer() {
    if (pointerId !== null && canvas.hasPointerCapture(pointerId)) canvas.releasePointerCapture(pointerId)
    pointerId = null
    dragging = false
    px = py = clickX = clickY = -1
    dx = dy = 0
  }
  function resetInput() {
    cancelPointer()
    wheel = held = pressed = 0
  }
  let settledFrames = 0
  let slot = 0, lantern = false
  const sceneSelect = document.getElementById('scene-select')
  if (!capture) {
    scenes.forEach((name, i) => sceneSelect.add(new Option(labels[i], name)))
    sceneSelect.add(new Option('Fener', 'lantern'))
    sceneSelect.addEventListener('change', () => {
      select(sceneSelect.value)
      sceneSelect.blur()
    })
    document.getElementById('scene-browser').hidden = false
  }
  function select(name) {
    const index = scenes.indexOf(name)
    lantern = name === 'lantern'
    if (index >= 0) {
      slot = index
      globalThis.selectScene(index)
      firstFrame = true
      time = 0
    }
    engine.set_model(lantern)
    resetInput()
    const url = new URL(location.href)
    const active = lantern ? 'lantern' : scenes[slot]
    if (active === 'main') url.searchParams.delete('scene')
    else url.searchParams.set('scene', active)
    history.replaceState(null, '', url)
    lighting()
    document.body.dataset.ready = 'false'
    sceneSelect.value = active
    document.body.dataset.scene = active
    status.hidden = false
  }
  select(params.get('scene') ?? 'main')
  engine.set_sky_time(skyTime)
  // Work in CSS pixels so the threshold and positions are independent of Retina scale.
  function pointerPosition(event) {
    const rect = canvas.getBoundingClientRect()
    const x = event.clientX - rect.left, y = event.clientY - rect.top
    if (x >= 0 && x < rect.width && y >= 0 && y < rect.height) {
      px = x / rect.width
      py = y / rect.height
    } else {
      px = py = -1
    }
    if (pointerId !== event.pointerId) return
    const mx = event.clientX - lastX, my = event.clientY - lastY
    // Until the first real drag, lastX/Y remain the press point.
    if (!dragging && mx * mx + my * my <= 16) return
    dragging = true
    dx += mx
    dy += my
    lastX = event.clientX
    lastY = event.clientY
  }
  canvas.addEventListener('pointerdown', event => {
    if (capture || !event.isPrimary || event.button !== 0 || pointerId !== null) return
    pointerPosition(event)
    if (px < 0) return
    if (event.isTrusted) canvas.setPointerCapture(event.pointerId)
    pointerId = event.pointerId
    lastX = event.clientX
    lastY = event.clientY
  })
  canvas.addEventListener('pointermove', event => {
    if (capture || !event.isPrimary || (pointerId !== null && pointerId !== event.pointerId)) return
    if (pointerId !== null && !(event.buttons & 1)) cancelPointer()
    pointerPosition(event)
  })
  canvas.addEventListener('pointerup', event => {
    if (event.pointerId !== pointerId || event.button !== 0) return
    pointerPosition(event)
    if (!dragging && px >= 0) {
      clickX = px
      clickY = py
    }
    pointerId = null
    dragging = false
  })
  for (const name of ['pointercancel', 'lostpointercapture']) {
    canvas.addEventListener(name, event => {
      if (event.pointerId === pointerId) cancelPointer()
    })
  }
  canvas.addEventListener('pointerleave', event => {
    if (event.isPrimary && pointerId === null) px = py = -1
  })
  canvas.addEventListener('wheel', event => {
    event.preventDefault()
    if (!capture) wheel += event.deltaY * [1, 16, canvas.clientHeight][event.deltaMode]
  }, { passive: false })
  addEventListener('keydown', event => {
    if (capture || document.hidden || event.repeat || event.metaKey || event.ctrlKey || event.altKey) return
    const bit = keyBits[event.code]
    if (event.target === sceneSelect) return
    if (bit && (!(bit & wasd) || wantsMovement())) {
      held |= bit
      pressed |= bit
      return
    }
    if (event.code === 'KeyH') profile.toggle()
    if (event.code === 'KeyW') {
      wind = !wind
      lighting()
    }
    if (event.code === 'KeyL') {
      lod = !lod
      lighting()
    }
    if (event.code === 'KeyI') {
      impostors = !impostors
      lighting()
    }
    if (event.code === 'KeyO') {
      occlusion = !occlusion
      lighting()
    }
    if (event.code === 'KeyF') {
      volumetricFog = !volumetricFog
      lighting()
    }
    if (event.code === 'KeyB') {
      dof = !dof
      lighting()
    }
    if (event.code === 'KeyV') {
      glass = !glass
      lighting()
    }
    if (event.code === 'KeyC') {
      dynamicSky = !dynamicSky
      lighting()
    }
    if (event.code === 'KeyR') {
      reflections = !reflections
      lighting()
    }
    if (event.code === 'KeyG') {
      probes = !probes
      lighting()
    }
  })
  addEventListener('keyup', event => {
    held &= ~keyBits[event.code]
  })
  addEventListener('blur', resetInput)

  // Region I/O is independent of first-scene readiness, weather and TAA.
  engine.set_streaming(params.get('stream') !== 'off')
  // Open Web Audio only inside an input event. The visual capture path
  // and CI replay never acquire a speaker or wait for a sound.
  if (!capture) {
    function unlock(event) {
      if (event.repeat || event.metaKey || event.altKey || event.ctrlKey) return
      engine.enable_audio()
    }
    // A later gesture can resume a suspended context. Keep one CPAL stream.
    addEventListener('pointerdown', unlock)
    addEventListener('keydown', unlock)
    let sleep
    function visibility(hidden) {
      if (hidden) resetInput()
      clearTimeout(sleep)
      engine.pause_audio(hidden)
      // Drain the 16 ms fade and already scheduled buffers before suspending.
      if (hidden) sleep = setTimeout(() => engine.suspend_audio(), 200)
    }
    document.addEventListener('visibilitychange', () => visibility(document.hidden))
    addEventListener('pagehide', () => visibility(true))
    addEventListener('pageshow', () => visibility(document.hidden))
    if (document.hidden) visibility(true)
  }
  const audioLoads = new Set()
  let audioGeneration
  async function sound(path, generation) {
    const controller = new AbortController()
    audioLoads.add(controller)
    const timeout = setTimeout(() => controller.abort(), 10000)
    let data
    try {
      data = await readAsset(path, controller.signal)
    } catch (error) {
      if (generation !== audioGeneration) return
      console.warn(error)
      data = new Uint8Array()
    } finally {
      clearTimeout(timeout)
      audioLoads.delete(controller)
    }
    if (generation === audioGeneration) engine.provide_sound(generation, path, data)
  }
  function loadSounds() {
    if (audioLoads.size && engine.sound_generation() !== audioGeneration) {
      for (const old of audioLoads) old.abort()
      audioLoads.clear()
      audioGeneration = undefined
    }
    while (audioLoads.size < 4) {
      const path = engine.next_sound()
      if (!path) break
      audioGeneration = engine.sound_generation()
      sound(path, audioGeneration).catch(console.warn)
    }
  }
  const fetching = new Set()
  async function region(path) {
    // A new visit can ask for a still outstanding page from the previous visit.
    if (fetching.has(path)) return
    fetching.add(path)
    let data
    try {
      data = await readAsset(path, AbortSignal.timeout(10000))
    } catch (error) {
      console.warn(error)
      data = new Uint8Array()
    }
    fetching.delete(path)
    engine.provide_region(path, data)
  }
  async function load(path) {
    loading++
    let bytes
    try {
      bytes = await readAsset(path)
    } catch (error) {
      console.error(error)
      engine.asset_failed(path)
    }
    if (bytes) engine.provide_asset(path, bytes)
    loading--
    // Asset discovery may take several rounds (e.g. external glTF buffers).
    // Restart the capture clocks together, even if a rig arrived before the
    // rest of the scene. Live games keep their state and stream normally.
    if (capture && !loading) {
      globalThis.selectScene(slot)
      engine.set_sky_time(skyTime)
    }
  }

  let last = performance.now(), scriptError
  function render(now, step) {
    try {
      if (capture && loading) {
        requestAnimationFrame(render)
        return
      }
      if (resize()) {
        cancelPointer()
        profile.invalidate()
      }
      const dt = capture ? Math.fround(1 / 60) : Math.min(0.1, Math.max(0, (now - last) / 1000))
      last = now
      time += dt
      const keys = held | pressed
      let key = ((keys & keyBits.ArrowRight ? 1 : 0) - (keys & keyBits.ArrowLeft ? 1 : 0)) * dt
      if (capture) [dx, dy, wheel, key] = step ?? [0, 0, 0, 0]
      let packet
      const flight = scenes[slot] === 'flight'
      try {
        const t = capture ? Math.fround(settledFrames * dt) : time
        const clicked = clickX >= 0
        const flags = Number(clicked) | (dragging ? 2 : 0)
        if (lantern) {
          packet = globalThis.engineFrame(dt, t, 0, 0, 0, 0, 0, -1, -1, 0)
        } else {
          const hit = clicked && !firstFrame ? engine.pick(clickX, clickY) : undefined
          const x = clicked ? clickX : px, y = clicked ? clickY : py
          const pose = engine.character_frame()
          // Preserve the ten-number idle ABI. A pick and simulation feedback
          // are optional and never require a second call into the game.
          packet = pose
            ? globalThis.engineFrame(dt, t, dx, dy, wheel, key, keys & wasd, x, y, flags, hit, undefined, pose)
            : typeof hit === 'string'
              ? globalThis.engineFrame(dt, t, dx, dy, wheel, key, keys & wasd, x, y, flags, hit)
              : globalThis.engineFrame(dt, t, dx, dy, wheel, key, keys & wasd, x, y, flags)
        }
        scriptError = undefined
      } catch (error) {
        // Keep polling for fixes even if a later game tick throws.
        if (scriptError !== String(error)) console.error(error)
        scriptError = String(error)
        packet = new Float32Array()
      }
      engine.tick(packet, dx, dy, wheel, !lantern && flight ? 0 : key, dt)
      if (scriptError === undefined) firstFrame = false
      dx = dy = wheel = pressed = 0
      clickX = clickY = -1
      let path
      while ((path = engine.next_asset())) load(path).catch(fail)
      while ((path = engine.next_region())) region(path).catch(fail)
      loadSounds()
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
      if (!loading) profile.update(now, capture && settledFrames === 31)
      // Match native --capture for the demos, including TAA jitter
      // and exposure adaptation. Live playback never stops at this point.
      if (capture && !loading && ++settledFrames >= 32) {
        document.body.dataset.captured = 'true'
        document.body.dataset.captureFrame = String(settledFrames)
        // The comparison tool advances one frame at a time. Hold this
        // image until the browser has captured it, even on slow machines.
        if (params.get('step') === '1') {
          addEventListener('luma-step', ({ detail }) => {
            if (!Array.isArray(detail) || detail.length !== 4 || !detail.every(Number.isFinite)) {
              fail(new Error('Geçersiz kamera girdisi'))
              return
            }
            requestAnimationFrame(now => render(now, detail))
          }, { once: true })
        }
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
