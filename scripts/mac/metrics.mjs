// Pure analysis shared by the offline report and Node's fixture tests.
export const scenes = { main: 'Küp ve küre', lantern: 'Fener · GLB', nature: 'Orman' }
export const budget = 1000 / 60

export function stats(frames) {
  const sorted = [...frames].sort((a,b) => a - b)
  const mean = frames.reduce((a,b) => a + b, 0) / frames.length
  return {
    mean, fps: 1000 / mean, p95: sorted[Math.ceil(0.95 * frames.length) - 1],
    over: frames.filter(ms => ms > budget).length, total: frames.length,
    peak: sorted.at(-1),
  }
}

export function parseReport(input) {
  const fields = new Map()
  const data = Object.fromEntries(Object.keys(scenes).map(scene => [scene, []]))
  const fail = () => { throw Error('Eksik veya geçersiz ölçüm. Testi yeniden çalıştırın.') }
  for (const line of input.trim().split(/\r?\n/)) {
    const [key, value, ...tail] = line.split('\t')
    if (!key || !value) fail()
    if (key !== 'run') {
      if (tail.length || fields.has(key)) fail()
      fields.set(key, value)
      continue
    }
    if (!Object.hasOwn(data, value) || tail.length !== 9) fail()
    const [round, stamp, startPower, startBattery, startLoad, endPower, endBattery, endLoad, samples] = tail
    if (round !== String(data[value].length + 1) || !Number.isFinite(Date.parse(stamp))) fail()
    const ns = samples.split(',').map(Number)
    if (ns.length !== 180 || !ns.every(v => Number.isSafeInteger(v) && v > 0)) fail()
    for (const load of [startLoad, endLoad]) {
      if (!load || !Number.isFinite(+load) || +load < 0) fail()
    }
    for (const percent of [startBattery,endBattery]) {
      if (percent !== '-' && (!/^\d+$/.test(percent) || +percent > 100)) fail()
    }
    if (![startPower,endPower].every(s => ['AC','Battery','UPS','Unknown'].includes(s))) fail()
    const time = ns.map(v => v / 1e6)
    data[value].push({ round, stamp, startPower, startBattery, startLoad, endPower, endBattery, endLoad, time, ...stats(time) })
  }
  const meta = Object.fromEntries(fields)
  if (meta.schema !== 'Luma-Metal-1' || meta.profile !== 'Quality-1920x1080-32-180' ||
      !meta.model || !meta.cpu || !meta.os || !meta.gpu || !/^[1-9]\d*$/.test(meta.cores) ||
      !['0','1','-'].includes(meta.lowPower) ||
      ![meta.app,meta.game,meta.lantern].every(s => /^[\da-f]{64}$/.test(s))) fail()
  const target = meta.cpu === 'Apple M1' && meta.gpu === 'Apple M1' && /^MacBook/.test(meta.model)
  for (const [name, runs] of Object.entries(data)) {
    if (runs.length !== 3) fail()
    data[name] = { runs, ...stats(runs.flatMap(r => r.time)) }
  }
  return { meta, target, data }
}
