// J01 oyuncuları aynı mantıksal alanı kullanır. Motor işaretçiyi fiziksel
// piksel, oyun ise 0..1 konum ve fiziksel kamera farkı olarak alır.
export function resize(canvas) {
  const w = Math.max(1, Math.round(canvas.clientWidth * devicePixelRatio))
  const h = Math.max(1, Math.round(canvas.clientHeight * devicePixelRatio))
  if (canvas.width === w && canvas.height === h) return false
  if (canvas.width !== w) canvas.width = w
  if (canvas.height !== h) canvas.height = h
  return true
}

// W3C standard gamepad order, shared with actions/controller.rs.
export function gamepadFrame(pads, values) {
  values.fill(0)
  for (const pad of pads ?? []) {
    if (!pad?.connected || pad.mapping !== 'standard') continue
    for (let i=0;i<17;i++) values[i]=pad.buttons[i]?.value ?? 0
    for (let i=0;i<4;i++) values[17+i]=pad.axes[i] ?? 0
    break
  }
  return values
}

export function controls(canvas, engine, bindings = typeof __LUMA_INPUT__ === 'undefined' ? null : __LUMA_INPUT__) {
  if (bindings) engine.bind_input(JSON.stringify(bindings))
  const bound = bindings && new Set(Object.values(bindings).flat().map(b=>b.source))
  const pad = bound && [...bound].some(code=>code.startsWith('Pad')) ? new Float32Array(21) : null
  function key(code,down) {
    if (bound?.has(code)) return engine.action_key(code,down)
    return false
  }
  function clear() {
    held = pressed = 0
    if (bound) engine.reset_actions()
  }
  const bits = {KeyW:1, KeyA:2, KeyS:4, KeyD:8, ArrowLeft:16, ArrowRight:32}
  const idle = [-1,-1]
  let last, sleep, time = 0, held = 0, pressed = 0, dx = 0, dy = 0, zoom = 0
  let down, captured = false, dragging = false, point = idle, click
  let scale = devicePixelRatio
  engine.ui_scale(scale)
  let active = engine.ui_active(), modal = engine.ui_modal(), paused = engine.ui_paused()

  function resetPointer(event = 'cancel') {
    if (active) engine.ui_pointer(event, -1, -1, 0)
    if (down && canvas.hasPointerCapture(down.pointerId)) canvas.releasePointerCapture(down.pointerId)
    key('MouseLeft', false)
    down = click = undefined
    point = idle
    captured = dragging = false
    dx = dy = zoom = 0
  }
  function blur() {
    last = undefined
    clear()
    resetPointer('blur')
  }
  function visibility(hidden) {
    blur()
    clearTimeout(sleep)
    engine.pause_audio(hidden)
    if (hidden) sleep = setTimeout(() => engine.suspend_audio(), 200)
  }
  addEventListener('blur', blur)
  document.addEventListener('visibilitychange', () => visibility(document.hidden))
  addEventListener('pagehide', () => visibility(true))
  addEventListener('pageshow', () => visibility(document.hidden))
  if (document.hidden) visibility(true)

  addEventListener('keydown', e => {
    if (document.hidden || e.metaKey || e.ctrlKey || e.altKey) return
    if (e.repeat) {
      if (modal || bound?.has(e.code) || (active && ['Tab','Space','ArrowUp','ArrowDown'].includes(e.code))) e.preventDefault()
      return
    }
    engine.enable_audio()
    const code = e.code === 'NumpadEnter' ? 'Enter' : e.code
    if ((active && engine.ui_key(code, !!e.shiftKey)) || modal) {
      e.preventDefault()
      clear()
      resetPointer()
      return
    }
    const bit = bits[code]
    if (key(code,true)) e.preventDefault()
    if (!bit) return
    e.preventDefault()
    held |= bit
    pressed |= bit
  })
  addEventListener('keyup', e => { held &= ~bits[e.code]; key(e.code==='NumpadEnter'?'Enter':e.code,false) })
  if (bound?.has('MouseRight') || bound?.has('MouseMiddle')) {
    const button = e=>e.button===2?'MouseRight':e.button===1?'MouseMiddle':''
    canvas.addEventListener('mousedown',e=>{if(!modal&&!paused&&key(button(e),true))e.preventDefault()})
    addEventListener('mouseup',e=>key(button(e),false))
    if (bound.has('MouseRight')) canvas.addEventListener('contextmenu',e=>e.preventDefault())
  }

  // İki oyuncuda da canvas tüm pencereyi kaplar. Ölçek kesirliyken fiziksel
  // konum boyut yuvarlaması dahil, çizilen yüzeyin pikseline denk gelir.
  function pointer(event, e, delta = 0) {
    const x = e.clientX / canvas.clientWidth, y = e.clientY / canvas.clientHeight
    const taken = (active && engine.ui_pointer(event, x * canvas.width, y * canvas.height, delta * scale)) || modal
    if (event === 'scroll') return taken
    point = taken || captured || x < 0 || y < 0 || x >= 1 || y >= 1 ? idle : [x,y]
    if (taken || captured) {
      // Sahnede başlayıp menüye geçen bir basışı bile tıklamaya dönüştürme.
      if (down) captured = true
      if (event === 'down' || event === 'up') {
        if (modal || paused) clear()
        dx = dy = zoom = 0
        click = undefined
      }
      dragging = false
      return true
    }
    if (down) {
      const mx = e.clientX - down.clientX, my = e.clientY - down.clientY
      if (dragging || mx*mx + my*my > 16) {
        dx += mx * scale
        dy += my * scale
        dragging = true
        down = e
      }
    }
    return false
  }
  canvas.onpointerdown = e => {
    if (document.hidden || !e.isPrimary || e.button !== 0 || down) return
    engine.enable_audio()
    if (e.isTrusted) canvas.setPointerCapture(e.pointerId)
    down = e
    key('MouseLeft', !pointer('down', e))
  }
  canvas.onpointermove = e => {
    if (!e.isPrimary || (down && down.pointerId !== e.pointerId)) return
    if (down && !(e.buttons & 1)) resetPointer()
    pointer('move', e)
  }
  canvas.onpointerup = e => {
    if (down?.pointerId !== e.pointerId || e.button !== 0) return
    key('MouseLeft', false)
    if (!pointer('up', e) && !dragging && point !== idle) click = point
    down = undefined
    captured = dragging = false
  }
  canvas.onpointercancel = canvas.onlostpointercapture = e => {
    if (down?.pointerId === e.pointerId) resetPointer()
  }
  canvas.onpointerleave = e => {
    if (e.isPrimary && !down) {
      point = idle
      if (active) engine.ui_pointer('move', -1, -1, 0)
    }
  }
  canvas.onwheel = e => {
    e.preventDefault()
    const delta = e.deltaY * [1,16,canvas.clientHeight][e.deltaMode]
    if (!pointer('scroll', e, delta) && !captured) zoom += delta
  }

  function sample(now) {
    if (resize(canvas) || scale !== devicePixelRatio) {
      scale = devicePixelRatio
      engine.ui_scale(scale)
      resetPointer()
    }
    const elapsed = last === undefined ? 1/60 : Math.min(0.1, Math.max(0, (now - last) / 1000))
    last = now
    const dt = paused ? 0 : elapsed
    if (pad && !modal && !paused) {
      let pads
      try { if (document.hasFocus() && !document.hidden) pads=navigator.getGamepads?.() } catch {}
      engine.gamepad(gamepadFrame(pads,pad))
    }
    const mask = held | pressed, axis = ((mask >> 5) - ((mask >> 4) & 1)) * dt
    const [x,y] = click ?? point
    const flags = Number(!!click) + 2 * Number(dragging)
    return {dt, time, dx, dy, zoom, axis, keys:mask & 15, x, y, flags}
  }
  // Menü bu karede açılmış veya kapanmış olabilir. Yeni odağa önceki
  // tuşları aktarma. Duraklama süresini sonraki karede telafi etme.
  function finish(dt) {
    click = undefined
    dx = dy = zoom = pressed = 0
    const wasModal = modal, wasPaused = paused, wasActive = active
    active = engine.ui_active()
    modal = engine.ui_modal()
    paused = engine.ui_paused()
    if (!paused) time += dt
    if (wasModal !== modal || wasPaused !== paused || (wasActive && !active)) {
      clear()
      resetPointer()
    }
  }
  return {sample, finish}
}
