// H01 · For a fresh, single-tab Chrome process only. Capture two categories,
// discard URLs, script arguments and unrelated events at the CDP boundary.
// A PipelineReporter end for a presented frame uses Chrome's feedback timestamp.
// See chromium/src/cc/metrics/compositor_frame_{reporting_controller,reporter}.cc.
// That timestamp can be estimated. It does not establish physical scan-out.
const category = 'disabled-by-default-devtools.timeline.frame'
const marks = new Set(['luma-live-ready', 'luma-live-start', 'luma-live-end'])

function collect(events, batch) {
  for (const { pid, ts, cat, name, ph, args, id2 } of batch) {
    if (!Number.isSafeInteger(ts) || !Number.isSafeInteger(pid)) continue
    if (cat === 'blink.user_timing' && marks.has(name) && ph === 'I') {
      events.push({ pid, ts, name })
    } else if (cat?.includes(category)) {
      if (name === 'PipelineReporter' && (ph === 'b' || ph === 'e')) {
        const reporter = args?.frame_reporter
        events.push({ pid, ts, name, ph, id: id2?.local, state: reporter?.state,
          tree: reporter?.layer_tree_host_id })
      } else if (name === 'DrawFrame' && ph === 'I') {
        events.push({ pid, ts, name })
      }
    }
  }
}

function summarize(events, dataLossOccurred) {
  const result = {
    source: 'Chrome PipelineReporter / presentation_feedback.timestamp',
    physicalVerified: false, dataLossOccurred, valid: false, reason: null,
    durationMs: null, readyMs: null, presentMs: [], intervalsMs: [],
    drawFrames: 0, droppedReports: 0, partialFrames: 0, duplicateReports: 0,
  }
  const invalid = reason => ({ ...result, reason })
  if (dataLossOccurred !== false) return invalid('trace-data-loss-or-unknown')
  const mark = name => events.filter(e => e.name === name)
  const starts = mark('luma-live-start'), ends = mark('luma-live-end'), ready = mark('luma-live-ready')
  if (starts.length !== 1 || ends.length !== 1 || ready.length > 1) return invalid('trace-mark-count')
  const { pid, ts: start } = starts[0]
  const end = ends[0].ts
  if (ends[0].pid !== pid || end <= start || ready.some(e => e.pid !== pid)) {
    return invalid('trace-mark-mismatch')
  }
  result.durationMs = (end - start) / 1000
  if (ready.length) result.readyMs = (ready[0].ts - start) / 1000

  // Local track IDs are recycled during a recording. Pair each begin with
  // its own end in timestamp order, including begins before the start mark.
  const active = new Map(), trees = new Set(), presented = new Map()
  const renderer = events.filter(e => e.pid === pid).sort((a,b) => a.ts - b.ts)
  for (const e of renderer) {
    if (e.ts >= end) break
    if (e.name === 'DrawFrame' && e.ts >= start) result.drawFrames++
    if (e.name !== 'PipelineReporter') continue
    if (e.ph === 'b') {
      if (e.ts >= start && active.has(e.id)) return invalid('overlapping-reporter')
      active.set(e.id, e)
      continue
    }
    const begin = active.get(e.id)
    active.delete(e.id)
    if (e.ts < start) {
      if (begin?.state === 'STATE_PRESENTED_ALL' && ready.length && begin.ts >= ready[0].ts) {
        result.firstReadyFeedbackMs ??= (e.ts - ready[0].ts) / 1000
      }
      continue
    }
    if (e.id == null || !begin?.state) return invalid('unmatched-reporter')
    if (begin.state === 'STATE_DROPPED') result.droppedReports++
    const partial = begin.state === 'STATE_PRESENTED_PARTIAL'
    if (!partial && begin.state !== 'STATE_PRESENTED_ALL') continue
    trees.add(begin.tree)
    // Multiple reporters (e.g. main and compositor) can share one display
    // update. CDP's numeric display_trace_id can exceed JS integer precision.
    if (presented.has(e.ts)) result.duplicateReports++
    presented.set(e.ts, partial && (presented.get(e.ts) ?? true))
  }
  if (presented.size < 2) return invalid('insufficient-presented-frames')
  if (trees.size !== 1 || trees.has(undefined)) return invalid('ambiguous-layer-tree')
  const times = [...presented.keys()]
  result.partialFrames = [...presented.values()].filter(Boolean).length
  result.presentMs = times.map(ts => (ts - start) / 1000)
  result.intervalsMs = times.slice(1).map((ts,i) => (ts - times[i]) / 1000)
  result.valid = true
  return result
}

// send(method, params) targets the browser socket. on(method, fn) delivers
// params and returns an unsubscribe function. Stop after the last feedback.
export async function startChromeTrace(send, on) {
  const events = []
  const complete = Promise.withResolvers()
  const offData = on('Tracing.dataCollected', ({ value }) => collect(events, value))
  const offDone = on('Tracing.tracingComplete', complete.resolve)
  const cleanup = () => {
    offData()
    offDone()
    events.length = 0
  }
  try {
    await send('Tracing.start', {
      transferMode: 'ReportEvents',
      traceConfig: {
        recordMode: 'recordUntilFull', traceBufferSizeInKb: 32768,
        includedCategories: [category, 'blink.user_timing'], excludedCategories: ['*'],
      },
    })
  } catch (error) {
    cleanup()
    throw error
  }
  return async function stopChromeTrace() {
    let timer
    try {
      await send('Tracing.end')
      timer = setTimeout(() => complete.resolve({}), 15000)
      const { dataLossOccurred } = await complete.promise
      return summarize(events, dataLossOccurred ?? null)
    } finally {
      clearTimeout(timer)
      cleanup()
    }
  }
}
