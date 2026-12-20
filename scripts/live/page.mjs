// Only the local H01 harness serves these hooks. No clock adjustments,
// readback, frame capture, or completion waits in the animation loop.
function probe(route, gpu, markFrames) {
  const rows = []
  let ready, first, start, prev = -1, row, began = false
  const result = Promise.withResolvers()
  globalThis.liveResult = result.promise
  // requestAnimationFrame can stop completely while occluded. Checking
  // document.hidden only from the next render misses a hidden interval.
  document.addEventListener('visibilitychange', () => {
    if (document.hidden && began) result.reject(Error('Live run hidden during playback'))
  })
  setTimeout(() => {
    if (!began) result.reject(Error('Live run failed to start, visibility='+document.visibilityState))
  }, 10000)
  const mark = name => performance.mark('luma-live-' + name).startTime
  async function finish(engine) {
    const reports = []
    try {
      if (gpu) {
        for (let i = 0; i < 200; i++) {
          const part = engine.take_gpu_trace()
          reports.push(part)
          if (part.split('\n',1)[0].split('\t')[2] === '0') break
          await new Promise(r => setTimeout(r, 10))
        }
      }
      result.resolve({ rows, first, ready, start, reports })
    } catch (error) { result.reject(error) }
  }
  return {
    begin(engine, canvas, stamp) {
      if (document.hidden || canvas.width !== 1920 || canvas.height !== 1080) {
        throw Error('H01 requires visible 1920x1080')
      }
      if (!began) {
        if (gpu && !(engine.set_gpu_profiling(true, gpu === 'detail') && engine.start_gpu_trace())) {
          throw Error('GPU timestamp queries unavailable')
        }
        began = true
      }
      const now = performance.now()
      if (ready !== undefined && now - ready >= 2000) start ??= mark('start')
      const t = start === undefined ? -1 : Math.max(0, now - start)
      let keys = 0, dx = 0, dy = 0, base = 0
      for (const { end, mask, x, y } of route) {
        if (t >= base && t < end) keys = mask
        if (x || y) {
          const ease = a => .5 - .5 * Math.cos(Math.PI * Math.max(0, Math.min(1, (a-base)/(end-base))))
          const delta = ease(t) - ease(prev)
          dx += delta * x
          dy += delta * y
        }
        base = end
      }
      prev = t
      if (markFrames) performance.mark('luma-frame-' + rows.length)
      row = { start: now, stamp, route: t, keys, dx }
      return [keys, dx, dy]
    },
    script() { row.scripted = performance.now() },
    tick() { row.rendered = performance.now() },
    end(engine, loading, dt) {
      row.submitted = performance.now()
      row.dt = dt * 1000
      if (engine.probe_events) row.probes = Array.from(engine.probe_events())
      rows.push(row)
      if (!loading && ready === undefined) {
        first = row.rendered
        ready = mark('ready')
      }
      if (row.route < route.at(-1).end) return false
      mark('end')
      void finish(engine)
      return true
    }
  }
}

export function instrument(source, route, gpu) {
  let code = 'const live = (' + probe + ')(' + JSON.stringify(route) + ',' + JSON.stringify(gpu) + ',' + (process.env.LUMA_FRAME_IDS === '1') + ')\n' + source
  function replace(a,b) {
    if (code.split(a).length !== 2) throw Error('H01 hook changed: ' + a)
    code = code.replace(a, b)
  }
  replace('const keys = held | pressed', 'let keys; [keys, dx, dy] = live.begin(engine, canvas, now)')
  replace('engine.tick(packet,', 'live.script(); engine.tick(packet,')
  replace('if (scriptError === undefined) firstFrame = false', 'live.tick(); if (scriptError === undefined) firstFrame = false')
  replace('if (capture && !loading && ++settledFrames', 'if (live.end(engine, loading, dt)) return; if (capture && !loading && ++settledFrames')
  return code
}
