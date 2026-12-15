// H07 · Fixed Metal steps and timestamp runs stay separate from FPS trials.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { gunzipSync, gzipSync } from 'node:zlib'
import { gpuFrames, numbers, pacing, stageStats } from './stats.mjs'
import { active, phase, readWindow } from './window.mjs'

const [dir, out='output/gi-cache'] = process.argv.slice(2)
assert(dir, 'node scripts/live/gi.mjs DIR|--check [OUTPUT]')
const check = dir === '--check'
const path = file => join(out, file)
const read = file => readFileSync(file, 'utf8')
const archive = path('probes.json.gz')
const raw = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {}
const live = JSON.parse(gunzipSync(readFileSync(path('records.json.gz'))))
function load(file) {
  if (!check) raw[file] = read(join(dir,file))
  return raw[file]
}
function emit(file, data) {
  if (check) assert(read(path(file)) === data, 'Güncel olmayan kayıt · '+file)
  else writeFileSync(path(file), data)
}

let hits = 0, frames = 0
const summary = ['route\tframe\tmode\tms']
for (const [route, count] of [['walk',547],['orbit',265]]) {
  const data = load('new/'+route+'/gi.tsv')
  const times = numbers(load('new/'+route+'/metal.tsv'))
  const rows = numbers(data)
  assert.equal(rows.length, count)
  assert.equal(times.length, count)
  let valid = false
  for (const [i,r] of rows.entries()) {
    assert.equal(i,r.frame)
    assert.equal(i,times[i].frame)
    assert(r.live > 0 && r.static > 0 && r.bytes <= 64 * 1024 * 1024)
    if (r.changed) valid = false
    if (r.moved) assert(r.changed)
    if (r.reuse) {
      assert(valid && !r.record && r.samples > 0 && r.samples * 40 + 8 <= r.bytes)
      hits++
    }
    if (r.record) valid = true
    const mode = r.reuse ? 'reuse' : r.record ? 'record' : r.moved ? 'grid' : 'full'
    summary.push([route,i,mode,times[i].ns/1e6].join('\t'))
  }
  assert(rows.some(r=>r.record) && rows.some(r=>r.reuse))
  frames += rows.length
  emit(route+'-cache.tsv',data)
}
emit('steps.tsv',summary.join('\n')+'\n')

// Pool only within one backend and one build. A slower trial has fewer
// submitted frames. Averaging the three FPS or percentile values would bias it.
const combined = ['platform\tvariant\tintervals\tmean_ms\tp95_ms\tp99_ms\tmax_ms\tslower_than_50_ms\tfps']
for (const platform of ['metal','web']) {
  for (const variant of ['base','new']) {
    const points = [1,2,3].flatMap(i => {
      const name = platform+'-'+i
      const files = ['run.json','host.tsv','rss.tsv']
      if (platform === 'web') files.push('trace.json')
      return readWindow(name,Object.fromEntries(files.map(f=>[f,live[join('series',variant,name,f)]]))).points
    })
    const {count,mean,p95,p99,max,slow,fps} = pacing(points)
    combined.push([platform,variant,count,mean,p95,p99,max,slow,fps]
      .map(x=>typeof x==='number'?+x.toFixed(5):x).join('\t'))
  }
}
emit('summary.tsv',combined.join('\n')+'\n')

const gpu = ['platform\tframe\troute_ms\tphase\tcapture_ms\trelight_ms\ttrace_ms']
for (const platform of ['metal','web']) {
  const name = platform+'-gpu'
  const files = ['run.json','host.tsv','rss.tsv','gpu.txt']
  if (platform === 'web') files.push('trace.json')
  const data = Object.fromEntries(files.map(f=>[f,load(join('gpu',name,f))]))
  const run = readWindow(name,data)
  assert.deepEqual(run.meta.hashes,JSON.parse(live['series/new/'+platform+'-1/run.json']).hashes)
  const profile = gpuFrames(data['gpu.txt'],run.host).filter(active)
  const byTime = new Map(run.live.map(r=>[r.route,r.id]))
  assert(profile.length > 0 && profile.length <= run.live.length)
  for (const frame of profile.sort((a,b)=>a.route-b.route)) {
    const ms = key => frame.stages.get(key)?.window ?? 'NA'
    gpu.push([platform,byTime.get(frame.route),frame.route,phase(frame.route).key,
      ms('GI yüzey kaydı'),ms('GI yeniden aydınlatma'),ms('GI ışınları')].join('\t'))
  }
  const relit = stageStats(profile).find(s=>s.name==='GI yeniden aydınlatma')
  assert(relit?.active > 0)
  console.log(platform, '·',relit.active,'/',profile.length,'karede sabit yüzeyler kullanıldı · eksik',run.live.length-profile.length)
}
emit('gpu.tsv',gpu.join('\n')+'\n')
if (!check) writeFileSync(archive,gzipSync(JSON.stringify(raw),{level:9}))
console.log('H07 ·',hits,'/',frames,'sabit adımda yeniden kullanım')
