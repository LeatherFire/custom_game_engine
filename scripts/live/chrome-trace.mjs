// H01 · For a fresh, single-tab Chrome process only. Capture two categories,
// discard URLs, script arguments and unrelated events at the CDP boundary.
// A PipelineReporter end for a presented frame uses Chrome's feedback timestamp.
// See chromium/src/cc/metrics/compositor_frame_{reporting_controller,reporter}.cc.
// That timestamp can be estimated. It does not establish physical scan-out.
const category = 'disabled-by-default-devtools.timeline.frame'
const marks = new Set(['luma-live-ready', 'luma-live-start', 'luma-live-end'])

// H09 is diagnostic only. Keep Chrome's frame identifiers, not page URLs,
// script arguments or raw track handles. Never round a 64-bit numeric ID.
const frameEvents = new Set(['BeginFrame', 'BeginMainThreadFrame', 'RequestMainThreadFrame',
  'Commit', 'ActivateLayerTree', 'DrawFrame', 'DroppedFrame', 'SubmitCompositorFrame'])
const frameKeys = ['frameSeqId', 'frameId', 'frameToken', 'layerTreeId', 'layerTreeHostId',
  'frame_source', 'frame_sequence', 'source_id', 'sequence_number', 'frame_token',
  'layer_tree_host_id', 'begin_frame_id', 'frame_id', 'display_trace_id']
function identifiers(args) {
  const ids = {}
  for (const item of [args, args?.data, args?.frame_reporter, args?.begin_frame_id]) {
    if (!item) continue
    for (const key of frameKeys) {
      const value = item[key]
      if (Number.isSafeInteger(value) ||
          (typeof value === 'string' && /^(?:0x[0-9a-f]{1,16}|\d{1,20})$/i.test(value))) ids[key] = value
    }
  }
  return ids
}

function collect(events, batch, linkFrames) {
  for (const { pid, ts, cat, name, ph, args, id2 } of batch) {
    if (!Number.isSafeInteger(ts) || !Number.isSafeInteger(pid)) continue
    if (cat === 'blink.user_timing' && marks.has(name) && ph === 'I') {
      events.push({ pid, ts, name })
    } else if (linkFrames && cat === 'blink.user_timing' && ph === 'I' && /^luma-frame-\d{1,9}$/.test(name)) {
      events.push({ pid, ts, name: 'host', host: Number(name.slice(11)) })
    } else if (cat?.includes(category)) {
      if (name === 'PipelineReporter' && (ph === 'b' || ph === 'e')) {
        const reporter = args?.frame_reporter
        events.push({ pid, ts, name, ph, id: id2?.local, state: reporter?.state,
          tree: reporter?.layer_tree_host_id, ids: linkFrames && ph === 'b' ? identifiers(args) : undefined })
      } else if (linkFrames && frameEvents.has(name) && ['I','X','B','E'].includes(ph)) {
        events.push({ pid, ts, name, ph, ids: identifiers(args) })
      } else if (name === 'DrawFrame' && ph === 'I') {
        events.push({ pid, ts, name })
      }
    }
  }
}

function summarize(events, dataLossOccurred, linkFrames) {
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
  const links = linkFrames ? { marks: [], events: [], reports: [] } : null
  for (const e of renderer) {
    if (e.ts >= end) break
    if (links && e.name === 'host') links.marks.push({ host: e.host, us: e.ts - start })
    if (links && frameEvents.has(e.name)) {
      links.events.push({ name: e.name, us: e.ts - start, ph: e.ph, ...e.ids })
    }
    if (e.name === 'DrawFrame' && e.ts >= start && (!e.ph || e.ph === 'I')) result.drawFrames++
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
    if (links && /^STATE_[A-Z_]+$/.test(begin.state)) {
      links.reports.push({ beginUs: begin.ts - start, endUs: e.ts - start, state: begin.state, ...begin.ids })
    }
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
  if (links) result.links = links
  result.valid = true
  return result
}

// send(method, params) targets the browser socket. on(method, fn) delivers
// params and returns an unsubscribe function. Stop after the last feedback.
export async function startChromeTrace(send, on) {
  const events = []
  const linkFrames = process.env.LUMA_FRAME_IDS === '1'
  const complete = Promise.withResolvers()
  const offData = on('Tracing.dataCollected', ({ value }) => collect(events, value, linkFrames))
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
      return summarize(events, dataLossOccurred ?? null, linkFrames)
    } finally {
      clearTimeout(timer)
      cleanup()
    }
  }
}
