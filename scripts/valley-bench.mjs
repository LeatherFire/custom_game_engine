// A01 · node scripts/valley-bench.mjs .tools/valley/bench
// İki model aynı isimle, yalnızca ölçümün kendi çalışma dizininde sunulur.
import { execFileSync, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { constants, copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { profile, timing } from './water/report.mjs'
import { withWebOrbit } from './water/web.mjs'

const root = fileURLToPath(new URL('../', import.meta.url))
const model = 'assets/nature/valley.glb'
const player = 'target/release/luma-engine'
const order = ['a1', 'b1', 'b2', 'a2']
const blocks = [...order, 'a-profile', 'b-profile']
const variant = block => block.startsWith('a') ? 'single' : 'tiled'
const config = ['--scene', 'valley']
const check = (ok, message) => { if (!ok) throw Error(message) }
const copy = (source, dest) => copyFileSync(source, dest, constants.COPYFILE_FICLONE)
const digest = file => createHash('sha256').update(readFileSync(file)).digest('hex')
const table = header => [header.split(' ')]

// Sayısal sonuçlara kaynak olan TS paketi, oyuncu ve modeller tüm turlarda sabit.
// Yarıda kesilen ölçümler de oyun dosyalarını değiştirmez.
function prepare(dir) {
  mkdirSync('dist')
  mkdirSync('assets/nature', {recursive:true})
  const files = ['dist/game.js', 'dist/host.js', 'dist/luma.js', 'dist/luma_bg.wasm',
    ...readdirSync(join(root,'assets/nature')).filter(name => name.endsWith('.glb') && name !== 'valley.glb')
      .sort().map(name => 'assets/nature/'+name)]
  for (const path of files) copy(join(root,path), path)
  copy(join(root,player),'luma-engine')
  copy(join(root,model),'tiled.glb')
  copy(join(root,'.tools/valley/single.glb'),'single.glb')
  const hashes = new Map([...files, 'luma-engine', 'single.glb', 'tiled.glb'].map(path => [path,digest(path)]))
  check(hashes.get('single.glb') !== hashes.get('tiled.glb'), 'Tek parça ve parçalı modeller aynı')
  const build = [...hashes].map(([path,hash]) => hash+'  '+path)
  writeFileSync(join(dir,'build.txt'),build.join('\n')+'\n')
}

function metal(block, tables, dir) {
  const flags = block.endsWith('profile') ? ['--bench','--profile'] : ['--bench-frames']
  const report = execFileSync('./luma-engine', [...config, ...flags], {encoding:'utf8'})
  writeFileSync(join(dir,'metal-'+block+'.txt'),report)
  const counts = report.match(/^Terrain · 180-frame totals · (\d+) triangles · (\d+) before culling · (\d+) draws$/m)
  check(report.includes('Metal 1920×1080 · valley ·') && report.includes('water on') && report.includes('180 frames · CPU + GPU (serialized)') &&
    counts && +counts[1] > 0 && +counts[1] <= +counts[2] && +counts[3] > 0, 'Geçersiz Metal turu · '+block)
  if (tables.terrain[1]) check(tables.terrain[1][3] === counts[2], 'Vadi üçgen sayısı değişti')
  tables.terrain.push([variant(block), block, ...counts.slice(1)])
  return {report,ns:report.match(/^frames_ns\t(.+)$/m)?.[1].split(',').map(Number)}
}

async function web(block, tables, dir, run) {
  // A ve B aynı su, kamera ve Quality ayarlarını kullanır.
  const result = await run({slot:17, wet:true, profile:block.endsWith('profile')})
  writeFileSync(join(dir,'web-'+block+'.json'),JSON.stringify(result)+'\n')
  check(result.slot === 17 && result.wet && result.files.includes(model), 'Vadi yüklenemedi · '+block)
  const meta = [result.browser, result.adapter, result.architecture, result.files.join(',')]
  if (tables.web[1]) check(tables.web[1].join() === meta.join(), 'WebGPU ortamı değişti')
  else tables.web.push(meta)
  return result
}

async function orbit(system, tables, dir, run) {
  const tours = {}
  for (const block of blocks) {
    const mode = variant(block)
    copy(mode+'.glb', model)
    const {ns,report} = system === 'metal' ? metal(block,tables,dir) : await web(block,tables,dir,run)
    if (!block.endsWith('profile')) {
      tours[block] = ns
      console.log(system, block, mode, (ns.reduce((a,b) => a+b)/180e6).toFixed(3)+' ms')
      continue
    }
    const gpu = profile(report,system)
    const pair = [tours[block[0]+'1'],tours[block[0]+'2']]
    const {mean,p95,frames} = timing(...pair)
    for (let i = 0; i < 180; i++) tables.timings.push([system,mode,i,pair[0][i],pair[1][i]])
    for (const s of gpu.stages) tables.stages.push([system,mode,s.label,s.ms,s.activeMs,s.p95,s.raw,s.active])
    tables.summary.push([system,mode,...pair.map(t => (t.reduce((a,b) => a+b)/180e6).toFixed(4)),
      mean.toFixed(4),p95.toFixed(4),(1000/mean).toFixed(2),frames.filter(t => t <= 1000/60).length,
      gpu.sampled,gpu.skipped,gpu.span,gpu.spanP95])
  }
}

// /usr/bin/time -l Darwin'de bayt verir. Bunlar tüm sürecin tepe değerleridir.
function measureLoad(tables,dir) {
  for (const block of order) {
    const mode = variant(block)
    copy(mode+'.glb',model)
    const {status,stdout,stderr,error} = spawnSync('/usr/bin/time',['-l','./luma-engine',...config,'--bench-load'],
      {encoding:'utf8',env:{...process.env,LC_ALL:'C'}})
    if (error) throw error
    writeFileSync(join(dir,'load-'+block+'.txt'),stdout+stderr)
    const times = stdout.match(/load scene=valley detail=false ms setup=([\d.]+) first=([\d.]+) total=([\d.]+)/)
    const rss = stderr.match(/(\d+)\s+maximum resident set size/)
    const peak = stderr.match(/(\d+)\s+peak memory footprint/)
    check(status === 0 && times && rss && peak, 'Yükleme ölçümü eksik · '+block+' · '+stderr)
    tables.load.push([mode,block,...times.slice(1),rss[1],peak[1]])
  }
}

async function main() {
  check(process.platform === 'darwin', 'Metal ölçümü için macOS gerekir')
  const dir = resolve(process.argv[2] ?? '.tools/valley/bench')
  mkdirSync(dir,{recursive:true})
  const stage = mkdtempSync(join(dir,'.run-'))
  const cwd = process.cwd()
  const tables = {
    summary: table('system mode tour1_ms tour2_ms mean_ms p95_ms fps within_16.67ms sampled skipped gpu_span_ms gpu_p95_ms'),
    timings: table('system mode frame tour1_ns tour2_ns'),
    stages: table('system mode stage mean_ms active_ms p95_ms raw_ms active'),
    terrain: table('mode block triangles before_culling draws'),
    load: table('mode block setup_ms first_ms total_ms max_rss_bytes peak_footprint_bytes'),
    web: table('browser vendor architecture files'),
  }
  try {
    process.chdir(stage)
    prepare(dir)
    await orbit('metal',tables,dir)
    await withWebOrbit(run => orbit('web',tables,dir,run))
    measureLoad(tables,dir)
    for (const [name,rows] of Object.entries(tables)) {
      const text = rows.map(row => row.join('\t')).join('\n')+'\n'
      writeFileSync(join(dir,name+'.tsv'), text)
      if (name === 'summary') console.log(text)
    }
  } finally {
    process.chdir(cwd)
    rmSync(stage,{recursive:true,force:true})
  }
}
await main()
