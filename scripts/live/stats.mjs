import assert from 'node:assert/strict'

// H16 · A moving cube may keep a previously cleared, still empty face.
// Historical captures required a full redraw on every centre change.
export function checkReflectionMasks(row, web = false) {
  const {drawn, moved, kept_empty: kept = 0} = row
  assert([drawn, kept].every(v => Number.isInteger(v) && v >= 0 && v <= 63))
  assert(moved === 0 || moved === 63)
  assert.equal(kept, moved & ~drawn)
  if (!web) {
    const required = row.cold | row.posed | row.prior | row.changed | row.fallback
    assert.equal(drawn, required | (moved & ~kept))
  }
}

export function numbers(tsv) {
  const [head,...lines] = tsv.trim().split('\n')
  const fields = head.split('\t')
  return lines.map(line => {
    const values = line.split('\t')
    assert.equal(values.length,fields.length)
    return Object.fromEntries(fields.map((key,i) => {
      assert(values[i] && Number.isFinite(+values[i]))
      return [key,+values[i]]
    }))
  })
}

export function stats(values) {
  assert(values.length && values.every(Number.isFinite))
  const sorted = values.toSorted((a,b) => a-b)
  const percentile = p => sorted[Math.ceil(p*sorted.length)-1]
  const mean = values.reduce((a,b)=>a+b,0)/values.length
  return {mean, p50:percentile(.50), p95:percentile(.95), p99:percentile(.99), max:sorted.at(-1)}
}

// Only complete intervals inside the window. The phase is the one at
// the end of the gap. This is a time correlation, not causal attribution.
export function intervals(times, duration) {
  assert(times.every(Number.isFinite))
  const samples = times.filter(t => t>=0 && t<duration).sort((a,b)=>a-b)
  assert(samples.length>=2)
  return samples.slice(1).map((t,i) => {
    assert(t>samples[i], 'Deduplicate feedback timestamps before analysis')
    return [t,+((t-samples[i]).toFixed(5))]
  })
}

export function pacing(points) {
  const gaps = points.map(([,gap])=>gap)
  const summary = stats(gaps)
  const expected = Math.round(summary.mean*gaps.length*60/1000)
  return {...summary, fps:1000/summary.mean, count:gaps.length,
    missed:Math.max(0,expected-gaps.length),
    slow:gaps.filter(ms=>ms>50).length, late:gaps.filter(ms=>ms>33.4).length}
}

// Readbacks may be out of order. A missing id is NOT a zero-cost frame.
export function gpuFrames(raw,host) {
  const frames = new Map()
  let count,skipped,pending
  for (const block of raw.trim().split('\n---\n')) {
    const [head,...lines] = block.split('\n')
    ;[count,skipped,pending] = head.split('\t').map(Number)
    assert.equal(count,host.length)
    for (const line of lines) {
      const [id,span,name,window,estimate] = line.split('\t')
      assert(name && +span>0 && +window>=0 && +estimate>=0 && +estimate<=+window)
      assert.equal(host[id]?.id,+id)
      if (!frames.has(+id)) frames.set(+id,{id:+id,route:host[id].route,span:+span,stages:new Map()})
      const frame = frames.get(+id)
      assert.equal(frame.span,+span)
      assert(!frame.stages.has(name))
      frame.stages.set(name,{window:+window,estimate:+estimate})
    }
  }
  assert.equal(pending,0)
  assert.equal(frames.size+skipped,count)
  return [...frames.values()]
}

// Inactive passes (e.g. cached reflections) contribute zero in a *valid*
// frame. Pass windows overlap. Do not sum either column to estimate FPS.
export function stageStats(frames) {
  const names = new Set(frames.flatMap(f => [...f.stages.keys()]))
  return [...names].map(name => {
    const rows = frames.map(f => f.stages.get(name))
    const {mean:ms,p95} = stats(rows.map(r => r?.window ?? 0))
    const estimate = stats(rows.map(r => r?.estimate ?? 0)).mean
    return {name,active:rows.filter(Boolean).length,ms,p95,estimate}
  }).sort((a,b)=>b.estimate-a.estimate)
}
