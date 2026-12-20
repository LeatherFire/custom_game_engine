// H12-B · Sabit yüzeydeki olası örnek tasarrufu ile canlı sunumu ayrı ölç.
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { gunzipSync, gzipSync } from 'node:zlib'
import { phases, readWindow } from './window.mjs'
import { pacing, stats } from './stats.mjs'

const [dir,out] = process.argv.slice(2)
assert(dir && out && process.argv.length===4,'node scripts/live/contribution.mjs DIR|--check OUTPUT')
const check = dir==='--check'
const archive = join(out,'records.json.gz')
const raw = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {}
const used = new Set()
function read(key) {
  used.add(key)
  if (!check) {
    const text = readFileSync(join(dir,key),'utf8')
    raw[key] = key==='count.log' ? text.split(/\r?\n/).filter(l=>l.startsWith('H12B ')).join('\n')+'\n' : text
  }
  assert(typeof raw[key]==='string' && raw[key].length,'Eksik kayıt · '+key)
  return raw[key]
}

// Aynı G-buffer ile beş gönderim. Gönderim başına üç çizimin ortalaması
// zaten deney kodunda alındı. Bekleme süresi saf GPU zamanı vermiyor.
const countText = read('count.log')
const counts = ['scene\tcube\tsolid\tfloor\tzero\tedge\tskipped\tencode_ms\tsubmit_wait_ms']
const pending = new Set(['walk','car','main','lake','hall'].flatMap(s=>[s+' false',s+' true']))
const pattern = /^H12B (\w+) cube=(true|false) solid=(\d+) floor=(\d+) zero=(\d+) edge=(\d+) times=(.+)$/
for (const line of countText.trimEnd().split('\n')) {
  const match = line.match(pattern)
  assert(match && pending.delete(match[1]+' '+match[2]),'Eksik, yinelenen veya geçersiz sayaç · '+line)
  const [,scene,cube] = match
  const [solid,floor,zero,edge] = match.slice(3,7).map(Number)
  assert(solid>0 && solid<=(cube==='true'?6*512*512:1920*1080))
  assert(zero+edge<=floor && floor<=solid)
  const samples = JSON.parse(match[7])
  assert(Array.isArray(samples) && samples.length===5)
  for (const pair of samples) {
    assert(Array.isArray(pair) && pair.length===2 && pair.every(n=>Number.isFinite(n) && n>0))
  }
  const median = i => stats(samples.map(pair=>pair[i])).p50.toFixed(6)
  counts.push([scene,cube,solid,floor,zero,edge,(zero+edge)*16,median(0),median(1)].join('\t'))
}
assert.equal(pending.size,0,'Beş sahne için ana görüntü ve küp ölçümleri gerekli')

const variants = ['base','new']
const times = []
let chrome
function trial(scene,platform,variant,run,hashes) {
  const name = platform+'-'+run
  const key = scene+'/'+variant+'/'+name+'/'
  const files = ['run.json','host.tsv','rss.tsv']
  if (platform==='web') files.push('trace.json')
  const data = Object.fromEntries(files.map(file=>[file,read(key+file)]))
  const {meta,trace,points} = readWindow(name,data)
  assert.equal(meta.scene,scene,key)
  assert(meta.localReflections===true && meta.frames===undefined,'Profil veya SSR tanı turu · '+key)
  if (trace) {
    assert(trace.version && trace.version===meta.version)
    assert.equal(trace.version,chrome ??= trace.version)
  }
  assert.deepEqual(meta.hashes,hashes[variant] ??= meta.hashes,'Aynı sürümün girdileri değişti · '+key)
  times.push({scene,name,variant,start:Date.parse(meta.started),end:Date.parse(meta.finished)})
  return points
}

const header = 'scene\tsection\tplatform\tvariant\truns\tintervals\tfps\tmean_ms\tp95_ms\tp99_ms\tmax_ms\tover30'
const summary = [header], timings = [header.replace('runs','run')]
const orbit = phases.find(p=>p.key==='orbit')
const middle = (orbit.start+orbit.end)/2
assert.equal(middle,10800)
for (const scene of ['walk','car']) {
  const hashes = {}
  for (const platform of ['metal','web']) for (const variant of variants) {
    function report(table,run,points) {
      function row(section,part) {
        const {count,fps,mean,p95,p99,max} = pacing(part)
        const over30 = part.filter(([,ms])=>ms>30).length
        table.push([scene,section,platform,variant,run,count,
          ...[fps,mean,p95,p99,max].map(n=>n.toFixed(5)),over30].join('\t'))
      }
      row('full',points)
      // Avlu duvarı son bölümde otomobili örtüyor. Kesim iki sürümde de aynı.
      if (scene==='car') row('before_10800ms',points.filter(([t])=>t<middle))
    }
    const runs = [1,2].map(i=>trial(scene,platform,variant,i,hashes))
    runs.forEach((points,i)=>report(timings,i+1,points))
    report(summary,runs.length,runs.flat())
  }
  const models = scene==='car' ? ['assets/car/concept.glb'] : [
    'assets/animation/walker.glb','assets/nature/pine.glb','assets/nature/fern.glb','assets/nature/stone.glb']
  for (const file of ['dist/game.js','scripts/live/route.tsv',...models]) {
    assert(hashes.base[file] && hashes.base[file]===hashes.new[file],scene+' · '+file)
  }
  for (const file of ['luma-live','luma_bg.wasm']) {
    assert(hashes.base[file] && hashes.new[file] && hashes.base[file]!==hashes.new[file],scene+' · '+file)
  }
}
times.sort((a,b)=>a.start-b.start)
for (const [i,t] of times.entries()) {
  assert(t.start<t.end && (!i || times[i-1].end<t.start),'Ölçümler çakışıyor')
  if (i%2) {
    const first = times[i-1]
    assert(first.scene===t.scene && first.name===t.name && first.variant!==t.variant,'Tur çifti bozuk')
  } else assert.equal(t.variant,(t.name.startsWith('metal')!==t.name.endsWith('-2'))?'base':'new')
}
assert.equal(Object.keys(raw).length,used.size,'Arşivde kullanılmayan girdiler var')
if (!check) {
  mkdirSync(out,{recursive:true})
  writeFileSync(archive,gzipSync(JSON.stringify(raw),{level:9}))
}
const reports = {'count.txt':countText}
for (const [name,rows] of Object.entries({counts,summary,timings})) reports[name+'.tsv']=rows.join('\n')+'\n'
for (const [file,text] of Object.entries(reports)) {
  const path = join(out,file)
  if (check) assert.equal(readFileSync(path,'utf8'),text,path)
  else writeFileSync(path,text)
}
console.log('H12-B ·',counts.length-1,'sabit yüzey ölçümü ve',times.length,'canlı tur ·',
  check?'arşivle eşleşiyor':'rapor yazıldı')
