// H12 · Otomobilde aynı 13,2 saniyelik giriş kaydı. Yürüyüş tuşlarını
// kullanmayan sahne, son bölümdeki kamera sürüklemesine tepki verir.
import assert from 'node:assert/strict'
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { gunzipSync, gzipSync } from 'node:zlib'
import { phases, readWindow } from './window.mjs'
import { numbers, pacing } from './stats.mjs'

const [dir,out] = process.argv.slice(2)
assert(dir && out && process.argv.length===4,'node scripts/live/second.mjs DIR|--check OUTPUT')
const check = dir==='--check'
const archive = join(out,'car-records.json.gz')
const raw = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {}
const variants = ['base','new']
const platforms = ['metal','web']
const hashes = {}, times = []
let chrome, runs, loaded

for (const variant of variants) {
  const names = check
    ? [...new Set(Object.keys(raw).filter(k=>k.startsWith(variant+'/')).map(k=>k.split('/')[1]))]
    : readdirSync(join(dir,variant)).filter(k=>/^(metal|web)-\d+$/.test(k))
  runs ??= names.length / platforms.length
  assert([1,2,3].includes(runs),'Bir, iki veya üç tam ölçüm çifti gerekli')
  const expected = platforms.flatMap(p=>Array.from({length:runs},(_,i)=>p+'-'+(i+1)))
  assert.deepEqual(names.sort(),expected,variant+' otomobil turları eksik')
}

function trial(platform,variant,run) {
  const name = platform+'-'+run
  const files = ['run.json','host.tsv','rss.tsv','probes.tsv']
  if (platform==='web') files.push('trace.json')
  const data = {}
  for (const file of files) {
    const key = variant+'/'+name+'/'+file
    if (!check) raw[key]=readFileSync(join(dir,key),'utf8')
    data[file]=raw[key]
  }
  const {meta,trace,points,host,live} = readWindow(name,data)
  // The camera orbits the same focus. A geometry redraw during playback
  // would invalidate this control. This counter does not count relights.
  const probes = numbers(data['probes.tsv'])
  assert.equal(probes.length,host.length)
  assert.equal(probes[0].faces,63)
  // Web first draws the courtyard while the GLB is being loaded. Confirm
  // the same full scene as Metal was present before the timed interval.
  const warm = probes.slice(0,live[0].id).findLast(p=>p.faces===63)
  assert(warm && warm.fixed>0 && warm.live>0)
  assert.deepEqual([warm.fixed,warm.live],loaded ??= [warm.fixed,warm.live])
  assert(live.every(({id})=>probes[id].id===id && probes[id].faces===0 && probes[id].center===0))
  assert.equal(meta.scene,'car')
  assert(meta.localReflections && meta.frames===undefined,'Profil ve SSR tanı turları FPS hesabına giremez')
  if (trace) {
    chrome ??= trace.version
    assert.equal(chrome,trace.version)
    assert.equal(chrome,meta.version)
  }
  hashes[variant] ??= meta.hashes
  assert.deepEqual(hashes[variant],meta.hashes)
  times.push({name, variant, start:Date.parse(meta.started), end:Date.parse(meta.finished)})
  return points
}

const header = 'platform\tvariant\truns\tintervals\tfps\tmean_ms\tp95_ms\tp99_ms\tmax_ms\tover30'
const summary = [header], timings = [header.replace('runs','run')]
// Half the orbit corresponds to fixed frame 139. The following section
// crosses the back wall. Retain the full comparison and disclose both parts.
const orbit = phases.find(p=>p.key==='orbit')
const middle = (orbit.start+orbit.end)/2
assert.equal(middle,10800)
const phasesReport = ['section\t'+header]
for (const platform of platforms) {
  for (const variant of variants) {
    const all = []
    function row(run,points) {
      const {count,fps,mean,p95,p99,max} = pacing(points)
      const over30 = points.filter(([,ms])=>ms>30).length
      return [platform,variant,run,count,...[fps,mean,p95,p99,max].map(n=>+n.toFixed(5)),over30].join('\t')
    }
    for (let run=1; run<=runs; run++) {
      const points = trial(platform,variant,run)
      timings.push(row(run,points))
      all.push(...points)
    }
    // Kullanılabilir sunum aralıklarını birleştir. Turlar arası süreyi alma.
    summary.push(row(runs,all))
    for (const [section,points] of [['start',all.filter(([t])=>t<middle)],
      ['end',all.filter(([t,dt])=>t-dt>=middle)]]) {
      phasesReport.push(section+'\t'+row(runs,points))
    }
  }
}
for (const name of ['dist/game.js','scripts/live/route.tsv','assets/car/concept.glb']) {
  assert(hashes.base[name] && hashes.base[name]===hashes.new[name],name)
}
for (const name of ['luma-live','luma_bg.wasm']) {
  assert(hashes.base[name] && hashes.new[name] && hashes.base[name]!==hashes.new[name],name)
}
times.sort((a,b)=>a.start-b.start)
for (const [i,t] of times.entries()) {
  assert(t.start<t.end && (!i || times[i-1].end<t.start),'Ölçümler çakışıyor')
  if (i%2) assert.equal(times[i-1].name,t.name,'Aynı hedefin iki sürümünü art arda çalıştır')
  else assert.equal(t.variant,(t.name.startsWith('metal')!==t.name.endsWith('-2'))?'base':'new')
}
if (!check) {
  mkdirSync(out,{recursive:true})
  writeFileSync(archive,gzipSync(JSON.stringify(raw),{level:9}))
}
for (const [name,rows] of Object.entries({summary,timings,phases:phasesReport})) {
  const path = join(out,'car-'+name+'.tsv')
  const text = rows.join('\n')+'\n'
  if (check) assert.equal(readFileSync(path,'utf8'),text,path)
  else writeFileSync(path,text)
}
console.log('H12 · Otomobil ·',times.length,'canlı tur ·',check?'arşivle eşleşiyor':'rapor yazıldı')
