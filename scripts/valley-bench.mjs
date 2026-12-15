// A01 · node scripts/valley-bench.mjs .tools/valley/bench
// A02 · node scripts/valley-bench.mjs .tools/a02/bench-valley --contact
// B01 · node scripts/valley-bench.mjs .tools/b01/bench --static-lod
// B01'de model ve oyun paketi sabittir. Yalnızca sabit nesne LOD'u değişir.
import { execFileSync, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { constants, copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs } from 'node:util'
import { plantWork, profile, timing } from './water/report.mjs'
import { withWebOrbit } from './water/web.mjs'

const {values:{contact,'static-lod':staticLod}, positionals} = parseArgs({
  options:{contact:{type:'boolean'}, 'static-lod':{type:'boolean'}}, allowPositionals:true,
})
if (positionals.length > 1 || contact && staticLod) throw Error('Beklenen · [çıktı dizini] [--contact | --static-lod]')
const root = fileURLToPath(new URL('../', import.meta.url))
const model = 'assets/nature/valley.glb'
const subject = staticLod ? null : contact ? 'dist/game.js' : model
const modes = staticLod ? ['full','lod'] : contact ? ['a01','a02'] : ['single','tiled']
const source = mode => mode + (contact ? '.js' : '.glb')
const player = 'target/release/luma-engine'
const order = ['a1', 'b1', 'b2', 'a2']
const blocks = [...order, 'a-profile', 'b-profile']
const variant = block => modes[block.startsWith('a') ? 0 : 1]
function config(mode, startup=false) {
  const flags = ['--scene', 'valley','--no-stream']
  if (mode==='full') {
    flags.push('--no-static-lod')
    if (startup) flags.push('--no-static-build')
  }
  return flags
}
const check = (ok, message) => { if (!ok) throw Error(message) }
const copy = (source, dest) => copyFileSync(source, dest, constants.COPYFILE_FICLONE)
const digest = file => createHash('sha256').update(readFileSync(file)).digest('hex')
const table = header => [header.split(' ')]

// Oyuncu ve arazi sabitken yalnızca sahne yerleşimini karşılaştır. İki
// sürüm de aynı ts/ dizinini ve üretim paketleyicisini kullanır.
function bundleGames() {
  cpSync(join(root,'ts'), 'ts', {recursive:true})
  for (const [i, game] of ['.tools/a02/base/game','game'].entries()) {
    cpSync(join(root,game), 'game', {recursive:true})
    execFileSync(process.execPath,[join(root,'scripts/bundle.mjs')])
    copy('dist/game.js', source(modes[i]))
    rmSync('game',{recursive:true})
  }
}

function prepare(dir) {
  mkdirSync('dist')
  mkdirSync('assets/nature', {recursive:true})
  const files = ['dist/game.js', 'dist/host.js', 'dist/luma.js', 'dist/luma_bg.wasm',
    ...readdirSync(join(root,'assets/nature')).filter(name => name.endsWith('.glb'))
      .sort().map(name => 'assets/nature/'+name)].filter(file => file !== subject)
  for (const path of files) copy(join(root,path), path)
  copy(join(root,player),'luma-engine')
  if (contact) bundleGames()
  else if (!staticLod) {
    copy(join(root,model),'tiled.glb')
    copy(join(root,'.tools/valley/single.glb'),'single.glb')
  }
  const variants = subject ? modes.map(source) : []
  const hashes = new Map([...files, 'luma-engine', ...variants].map(path => [path,digest(path)]))
  if (subject) check(hashes.get(variants[0]) !== hashes.get(variants[1]), 'Karşılaştırılan dosyalar aynı')
  const build = [...hashes].map(([path,hash]) => hash+'  '+path)
  writeFileSync(join(dir,'build.txt'),build.join('\n')+'\n')
}

// Her satır bir görünümün 180 karelik toplamı. Yalnızca sabit LOD adayı
// malzeme parçaları sayılır. Her parça tek bir ayrıntı seviyesinde çizilir.
const passes = ['camera','sun','mirror']
function counters(report) {
  const records = [...report.matchAll(/^Static LOD · (camera|sun|mirror) · (\d+) triangles · (\d+) full · (\d+) draws · (\d+) instances · (\d+) reduced$/gm)]
  check(records.length === passes.length, 'Eksik Metal sabit LOD sayaçları')
  return passes.flatMap(pass => records.find(row => row[1]===pass)?.slice(2).map(Number) ?? [])
}

function staticRows(system, block, data) {
  const mode = variant(block)
  check(data?.length===15 && data.every(n=>Number.isSafeInteger(n) && n>=0),
    'Geçersiz sabit LOD sayaçları · '+system+' '+block)
  return passes.map((pass,i)=>{
    const [triangles,full,draws,instances,reduced] = data.slice(i*5,i*5+5)
    check(triangles<=full && reduced<=instances && (mode!=='full' || reduced===0) &&
      (triangles===full)===(reduced===0) && (pass!=='camera' || instances>0),
      'Tutarsız sabit LOD sayaçları · '+system+' '+block+' '+pass)
    return [system,mode,block,pass,triangles,full,draws,instances,instances-reduced,reduced]
  })
}

function metal(block, tables, dir) {
  const mode = variant(block)
  const flags = block.endsWith('profile') ? ['--bench','--profile'] : ['--bench-frames']
  const report = execFileSync('./luma-engine', [...config(mode), ...flags], {encoding:'utf8'})
  writeFileSync(join(dir,'metal-'+block+'.txt'),report)
  const counts = report.match(/^Terrain · 180-frame totals · (\d+) triangles · (\d+) before culling · (\d+) draws$/m)
  check(report.includes('Metal 1920×1080 · valley · DDGI + SSGI · Local + SSR') && !report.includes('Editor panel') &&
    report.includes('water on') && report.includes('180 frames · CPU + GPU (serialized)') &&
    counts && +counts[1] > 0 && +counts[1] <= +counts[2] && +counts[3] > 0, 'Geçersiz Metal turu · '+block)
  if (tables.terrain[1]) check(tables.terrain[1][3] === counts[2], 'Vadi üçgen sayısı değişti')
  tables.terrain.push([mode, block, ...counts.slice(1)])
  if (contact || staticLod) tables.plants.push([mode, block, ...plantWork(report,'valley')])
  if (staticLod) {
    check(report.includes('LOD on · impostors on'), 'Bitki LOD ayarı değişti')
    tables.static.push(...staticRows('metal', block, counters(report)))
  }
  return {report,ns:report.match(/^frames_ns\t(.+)$/m)?.[1].split(',').map(Number)}
}

async function web(block, tables, dir, run, loadOnly=false) {
  // A ve B aynı su, kamera ve Quality ayarlarını kullanır.
  const mode = variant(block)
  const profile = block.endsWith('profile')
  const load = loadOnly || (contact === true && !profile)
  const result = await run({slot:17, wet:true, profile, load, loadOnly,
    staticLod: staticLod ? mode==='lod' : undefined})
  writeFileSync(join(dir,(loadOnly?'web-load-':'web-')+block+'.json'),JSON.stringify(result)+'\n')
  check(result.slot === 17 && result.wet && result.files.includes(model), 'Vadi yüklenemedi · '+block)
  if (staticLod && profile) tables.static.push(...staticRows('web',block,result.staticWork))
  const meta = [result.browser, result.adapter, result.architecture, result.files.join(',')]
  if (tables.web[1]) check(tables.web[1].slice(0,3).join() === meta.slice(0,3).join(), 'WebGPU ortamı değişti')
  const previous = contact ? tables.web.find(row => row[4] === mode) : tables.web[1]
  if (previous) check(previous[3] === meta[3], 'WebGPU varlıkları değişti')
  else tables.web.push(contact ? [...meta,mode] : meta)
  if (load) {
    const {setup,first,total} = result.load
    check([setup,first,total].every(t => Number.isFinite(t) && t > 0), 'WebGPU yükleme ölçümü eksik')
    tables['web-load'].push([mode,block,setup,first,total])
  }
  return result
}

async function orbit(system, tables, dir, run) {
  const tours = {}
  for (const block of blocks) {
    const mode = variant(block)
    if (subject) copy(source(mode),subject)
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
    if (subject) copy(source(mode),subject)
    const {status,stdout,stderr,error} = spawnSync('/usr/bin/time',['-l','./luma-engine',...config(mode,true),'--bench-load'],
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
  const dir = resolve(positionals[0] ?? (staticLod ? '.tools/b01/bench' : contact ? '.tools/a02/bench-valley' : '.tools/valley/bench'))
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
  if (contact) tables.web[0].push('mode')
  if (contact || staticLod) {
    tables.plants = table('mode block camera_triangles camera_draws sun_triangles sun_draws')
    tables['web-load'] = table('mode block setup_ms first_ms total_ms')
  }
  if (staticLod) tables.static = table('system mode block pass triangles full_triangles draws instances full_instances reduced_instances')
  try {
    process.chdir(stage)
    prepare(dir)
    await orbit('metal',tables,dir)
    await withWebOrbit(async run => {
      await orbit('web',tables,dir,run)
      if (staticLod) {
        for (const block of order) await web(block,tables,dir,run,true)
      }
    })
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
