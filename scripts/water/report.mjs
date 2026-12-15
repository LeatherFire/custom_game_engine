import { createHash } from 'node:crypto'
import { copyFileSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { summarize } from '../check-platform.mjs'
import { scenes, enabled, blocks } from './metal.mjs'

const read = path => readFileSync(path, 'utf8')
const systems = ['metal', 'web']
const modes = ['dry', 'wet']
const table = header => [header.split(' ')]
const save = (dir, name, rows) => writeFileSync(join(dir, name+'.tsv'), rows.map(row => row.join('\t')).join('\n')+'\n')
const check = (condition, message) => { if (!condition) throw Error(message) }

export function timing(first, second) {
  for (const ns of [first, second]) {
    check(ns?.length === 180 && ns.every(n => Number.isSafeInteger(n) && n > 0), 'Geçersiz tur')
  }
  const frames = [...first, ...second].map(n => n / 1e6)
  const mean = frames.reduce((a,b) => a+b) / frames.length
  const p95 = [...frames].sort((a,b) => a-b)[Math.ceil(frames.length * .95)-1]
  return {frames, mean, p95}
}

export function profile(text, system) {
  const lines = text.trim().split('\n')
  let header, rows
  if (system === 'metal') {
    header = text.match(/GPU aralığı · (\d+) kare ölçüldü · (\d+) atlandı · ortalama ([\d.]+) ms · p95 ([\d.]+) ms/)?.slice(1)
    rows = lines.flatMap(line => {
      const match = line.match(/^(.+?)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+(\d+)\s*$/)
      return match ? [match.slice(1)] : []
    })
  } else {
    header = lines.shift().split('\t')
    rows = lines.map(row => row.split('\t'))
  }
  const [sampled, skipped, span, spanP95] = (header ?? []).map(Number)
  check(rows.length && sampled === 180 && skipped === 0 && span > 0 && spanP95 > 0,
    'Eksik GPU ölçümü')
  const stages = rows.map(([label, ...values]) => {
    const [ms, activeMs, p95, raw, active] = values.map(Number)
    check(label && values.length === 5 && values.every(v => v && Number.isFinite(+v) && +v >= 0)
      && Number.isInteger(active) && active <= sampled, 'Geçersiz GPU aşaması · ' + label)
    return {label, ms, activeMs, p95, raw, active}
  }).sort((a,b) => b.ms - a.ms)
  return {sampled, skipped, span, spanP95, stages}
}

// The mirrored view can extend the sun's receiver volume. Keep it separate
// from the main camera when checking that the underlying scene did not drift.
export function plantWork(text, scene) {
  const camera = text.match(/Plant triangles · camera · (\d+)\//)
  const sun = text.match(/Plant triangles · sun · (\d+)\//)
  const draws = text.match(/Indexed plant draws · 180-frame totals · (\d+) camera · (\d+) sun/)
  if (scene === 'ocean' && !camera && !sun && !draws) return [0,0,0,0]
  check(camera && sun && draws, 'Eksik bitki sayaçları · '+scene)
  return [+camera[1],+draws[1],+sun[1],+draws[2]]
}

function measure(root, scene, system, mode, tables) {
  const wet = mode === 'wet'
  const path = join(root,system,scene+'-')
  const tours = []
  let gpu
  for (const block of blocks.filter(b => enabled(b) === wet)) {
    const isProfile = block.endsWith('profile')
    let ns, report
    if (system === 'metal') {
      report = read(path + block + '.txt')
      check(report.includes('Metal 1920×1080 · '+scene+' ·') && report.includes(wet ? 'water on' : 'water off')
        && report.includes('180 frames · CPU + GPU (serialized)'), 'Metal ayarları · '+path+block)
      if (!isProfile) {
        ns = report.match(/^frames_ns\t(.+)$/m)?.[1].split(',').map(Number)
        const work = plantWork(report,scene)
        const previous = tables.plants.find(row => row[0] === scene)
        if (previous) check(previous[3] === work[0] && previous[4] === work[1], 'Ana kamera iş yükü değişti · '+scene)
        tables.plants.push([scene,mode,block,...work])
      }
    } else {
      const run = JSON.parse(read(path + block + '.json'))
      check(run.slot === 13+scenes.indexOf(scene) && run.wet === wet && run.files.length, 'Web ayarları · '+path+block)
      const meta = [run.browser, run.adapter, run.architecture, run.files.join(',')]
      if (tables.web[1]) check(tables.web[1].slice(1,4).join() === meta.slice(0,3).join(), 'Tarayıcı değişti')
      const previous = tables.web.find(row => row[0] === scene)
      if (previous) check(previous[4] === meta[3], 'Varlıklar değişti · ' + scene)
      else tables.web.push([scene,...meta])
      ns = run.ns
      report = run.report
    }
    if (isProfile) {
      gpu = profile(report, system)
      check(gpu.stages.some(s => s.label === 'Su yüzeyi') === wet, 'Su profili · ' + path + block)
      for (const s of gpu.stages) tables.stages.push([scene,system,mode,s.label,s.ms,s.activeMs,s.p95,s.raw,s.active])
    } else {
      tours.push(ns)
    }
  }
  const stats = timing(...tours)
  for (let i = 0; i < 180; i++) tables.timings.push([scene,system,mode,i,tours[0][i],tours[1][i]])
  tables.summary.push([scene, system, mode, ...tours.map(t => (t.reduce((a,b) => a+b)/180e6).toFixed(4)),
    stats.mean.toFixed(4), stats.p95.toFixed(4), (1000/stats.mean).toFixed(2),
    stats.frames.filter(x => x <= 1000/60).length, gpu.sampled, gpu.skipped, gpu.span, gpu.spanP95])
  return {...stats, ...gpu}
}

export function pictures(root, out, tables) {
  mkdirSync(join(out,'shots'), {recursive:true})
  let build, hardware
  const parity = {}
  for (const scene of scenes) {
    parity[scene] = {}
    let route
    for (const mode of modes) {
      const log = read(join(root,'frames',scene+'-'+mode+'.txt'))
      const dir = log.match(/^Kayıtlar · (output\/playwright\/platform-frames-[\w-]+)$/m)?.[1]
      const adapter = log.match(/^Luma \| Metal \| (.+?) \| 1920×1080$/m)?.[1]
      hardware ??= adapter
      check(dir && adapter && hardware === adapter && dir.includes('frames-dry-') === (mode === 'dry'), 'Geçersiz çekim · '+scene)
      const manifest = read(join(dir,'build.txt'))
      const trajectory = read(join(dir,'route.tsv'))
      build ??= manifest
      route ??= trajectory
      check(build === manifest && route === trajectory, 'Sürüm veya kamera değişti · '+dir)
      const [head, ...lines] = read(join(dir,'metrics.tsv')).trimEnd().split('\n')
      if (!tables.parity) tables.parity = [['mode',...head.split('\t')]]
      const rows = lines.map(line => {
        const fields = line.split('\t')
        check(fields[0] === scene, 'Sahne uyuşmuyor · '+dir)
        tables.parity.push([mode,...fields])
        return Object.fromEntries(head.split('\t').map((k,i) =>
          [k, ['scene','phase'].includes(k) ? fields[i] : fields[i] ? Number(fields[i]) : null]))
      })
      const {rgb, temporal} = summarize(rows)
      parity[scene][mode] = {mae:rgb, temporal}
      for (const system of systems) {
        for (const frame of ['00','06','12','36']) {
          const file = join(dir,system,scene+'-'+frame+'.png')
          copyFileSync(file,join(out,'shots',[scene,system,mode,frame].join('-')+'.png'))
        }
      }
    }
  }
  const hashes = read(join(root, 'run-hash.txt')).trim().split('\n')
  const manifest = build.trimEnd().split('\n')
  for (const line of hashes.slice(1)) check(manifest.includes(line), 'Metal ve çekim derlemeleri farklı · '+line)
  manifest.push(hashes[0])
  for (const line of manifest.slice(1)) {
    const [hash, path] = line.split('  ')
    check(createHash('sha256').update(readFileSync(path)).digest('hex') === hash, 'Ölçüm sırasında değişti · '+path)
  }
  const safe = manifest.map(line => line.replace(/  \/.*\/release\//, '  target/release/'))
  writeFileSync(join(out,'build.txt'), safe.join('\n')+'\n')
  const date = statSync(join(root,'run-hash.txt')).mtime.toLocaleDateString('tr-TR', { dateStyle:'long' })
  return {parity, hardware, date}
}

export function report(root, out) {
  const tables = {
    timings: table('scene system mode frame tour1_ns tour2_ns'),
    stages: table('scene system mode stage mean_ms active_ms p95_ms raw_ms active'),
    plants: table('scene mode block camera_triangles camera_draws sun_triangles sun_draws'),
    summary: table('scene system mode tour1_ms tour2_ms mean_ms p95_ms fps within_16.67ms sampled skipped gpu_span_ms gpu_p95_ms'),
    web: table('scene browser vendor architecture files'),
  }
  const {parity, hardware, date} = pictures(root, out, tables)
  const data = {}
  for (const scene of scenes) {
    data[scene] = {parity:parity[scene]}
    for (const system of systems) {
      data[scene][system] = Object.fromEntries(modes.map(mode => [mode,measure(root,scene,system,mode,tables)]))
    }
    const details = read(join(root,'detail',scene+'.txt'))
    check(details.startsWith('Metal 1920×1080 · '+scene+' ·') && details.includes('water on') &&
      profile(details,'metal').stages.some(stage => stage.label === 'Opak yüzeyler'), 'Geçersiz ayrıntılı tur')
    writeFileSync(join(out,scene+'-detail.txt'), details)
  }
  for (const [name, rows] of Object.entries(tables)) save(out, name, rows)
  writeFileSync(join(out,'data.js'), 'globalThis.WATER_META = '+JSON.stringify({hardware,date})+'\n'+
    'globalThis.WATER = '+JSON.stringify(data)+'\n')
  console.log(tables.summary.map(row => row.join('\t')).join('\n'))
}
