// H08 / H11 / H12 · Aynı Çam Geçidi rotası. GPU sorgulu turlar FPS hesabına girmez.
import assert from 'node:assert/strict'
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {gunzipSync,gzipSync} from 'node:zlib'
import {metalGaps} from './probe-events.mjs'
import {gpuFrames,numbers,pacing,stageStats,stats} from './stats.mjs'
import {phase,phases,readWindow} from './window.mjs'

const args=process.argv.slice(2)
const coverage=args[0]==='--coverage'
const reflection=coverage || args[0]==='--reflection'
if (reflection) args.shift()
const [dir,out=coverage?'output/reflection-coverage':reflection?'output/reflection-cost':'output/scroll'] = args
assert(dir && args.length<=2,'node scripts/live/scroll.mjs [--reflection|--coverage] DIR|--check [OUTPUT]')
const check = dir==='--check'
const archive = join(out,'records.json.gz')
const raw = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {}
const duration = phases.at(-1).end
const tables = new Map()
const report = {summary:[],timings:[],transitions:[]}
const hashes = {}, times = []
let chrome

function read(file) {
  if (!check) raw[file]=readFileSync(join(dir,file),'utf8')
  return raw[file]
}
function add(name,row) {
  const header = Object.keys(row).join('\t')
  if (!tables.has(name)) tables.set(name,[header])
  const table = tables.get(name)
  assert.equal(table[0],header)
  table.push(Object.values(row).map(v=>typeof v==='number'?+v.toFixed(5):v??'NA').join('\t'))
  // Çevrimdışı grafiğe tekil kareleri ve GPU profillerini aktarma.
  if (Object.hasOwn(report,name)) report[name].push(row)
}

function probeRows(tsv,variant) {
  const rows=numbers(tsv)
  const base=!reflection && variant==='base'
  const fields='id grid changed fixed live record reuse samples bytes serial status faces center'.split(' ')
  assert(rows.length && fields.every(key=>Object.hasOwn(rows[0],key)))
  for (const [i,r] of rows.entries()) {
    assert.equal(r.id,i)
    assert(Object.values(r).every(n=>Number.isSafeInteger(n) && n>=0))
    assert([r.grid,r.changed,r.record,r.reuse].every(n=>n===0 || n===1))
    assert(r.faces<64 && (r.center===0 || r.center===63))
    assert(r.bytes<=64*1024*1024 && (!r.reuse || r.samples>0))
    if (r.samples) assert((base?8+40*r.samples:16+44*r.samples)<=r.bytes)
    if (base) {
      r.patch ??= 0
      r.patch_triangles ??= 0
      assert.equal(r.patch,0)
    }
    // Şeritte çizilecek sabit üçgen bulunmaması geçerli bir sonuç.
    assert([0,1,2].includes(r.patch))
    if (r.patch) {
      assert(r.reuse && r.patch_triangles<=r.fixed)
      assert.equal(r.record,Number(r.patch===1))
    } else {
      assert(!(r.record && r.reuse) && r.patch_triangles===0)
    }
    r.submittedFixed=r.reuse?r.patch_triangles:r.fixed
  }
  return rows
}

function trial(platform,variant,run) {
  const name=platform+'-'+run, web=platform==='web', gpu=run==='gpu'
  const files=['run.json','host.tsv','probes.tsv','rss.tsv']
  if (web) files.push('trace.json')
  if (gpu) files.push('gpu.txt')
  const data=Object.fromEntries(files.map(f=>[f,read(variant+'/'+name+'/'+f)]))
  const {host,live,meta,memory,points,trace,origin}=readWindow(name,data)
  if (coverage) assert.equal(meta.scene,'walk')
  assert(meta.localReflections && (meta.frames!==undefined)===gpu)
  if (web) {
    chrome ??= trace.version
    assert.equal(chrome,trace.version)
    assert.equal(chrome,meta.version)
  }
  hashes[variant] ??= meta.hashes
  assert.deepEqual(hashes[variant],meta.hashes)
  times.push({name,variant,gpu,start:Date.parse(meta.started),end:Date.parse(meta.finished)})
  const probes=probeRows(data['probes.tsv'],variant)
  assert.equal(probes.length,host.length)
  // Chrome sunum kimliğini oyun karesine bağlamaz. Metal'de sunum
  // penceresindeki ilk aralık sıradaki ısınma karesine ait olabilir.
  const gaps=web ? new Map() : metalGaps(host,origin,duration)
  if (!web) assert.equal(gaps.size,points.length)
  const profile=new Map((gpu?gpuFrames(data['gpu.txt'],host):[]).map(g=>[g.id,g]))
  let crossing=0, shifted
  const frames=live.map(({id,route})=>{
    const r=probes[id]
    if (r.grid) {
      crossing++
      shifted=id
    }
    // H07'de kayıt genellikle kaymadan bir kare sonra başlıyor. Onay
    // kayıttan 2–6 kare sonra geliyor. Bir aralık iki geçişte sayılmaz.
    const offset=shifted===undefined?null:id-shifted
    const band=r.grid?'grid':offset===1?'next':offset>=2 && offset<=6?'tail':'outside'
    const gap=gaps.get(id)
    if (!gpu && (r.grid || offset===1 || r.record || r.patch || gap>30)) {
      add('events',{platform,variant,run,id,route,phase:phase(route).key,crossing,offset,
        grid:r.grid,record:r.record,reuse:r.reuse,patch:r.patch,fixed:r.fixed,
        submittedFixed:r.submittedFixed,serial:r.serial,status:r.status,
        center:r.center,faces:r.faces,samples:r.samples,metal_gap_ms:gap})
    }
    return {...r,route,band,gap,profile:profile.get(id)}
  })
  assert(crossing>0 && frames.some(r=>r.reuse))
  const treeMiB=Math.max(...memory.map(m=>m.sum_KiB))/1024
  return {points,frames,treeMiB}
}

// Aynı karede kayma, kayıt ve yeniden kullanım birlikte görülebilir.
function work(frames) {
  const count=test=>frames.filter(test).length
  const sum=field=>frames.reduce((total,r)=>total+field(r),0)
  return {frames:frames.length,grid:count(r=>r.grid),gridReuse:count(r=>r.grid && r.reuse),
    reuse:count(r=>r.reuse),fullDraw:count(r=>!r.reuse),fullRecord:count(r=>r.record && !r.reuse),
    patchRecord:count(r=>r.patch===1),patchWait:count(r=>r.patch===2),
    fixed:sum(r=>r.fixed),submittedFixed:sum(r=>r.submittedFixed),
    patchFixed:sum(r=>r.patch?r.fixed:0),patchSubmitted:sum(r=>r.patch_triangles),
    peakListBytes:Math.max(...frames.map(r=>r.bytes))}
}
function summary({points,frames,treeMiB}) {
  return {...pacing(points),over30:points.filter(([,ms])=>ms>30).length,...work(frames),treeMiB}
}
function average(rows) {
  const values=rows.filter(Number.isFinite)
  return values.length?stats(values).mean:null
}
function profile(frames) {
  const rows=frames.map(r=>r.profile).filter(Boolean)
  // Geçişlerin zaman damgaları arasındaki aralıklar.
  // Örtüşebilirler. Eksik ölçümler sıfır süreyle hesaba katılmaz.
  const stage=name=>rows.map(r=>r.stages.get(name)?.window).filter(Number.isFinite)
  const capture=stage('GI yüzey kaydı'), relight=stage('GI yeniden aydınlatma')
  return {profiled:rows.length,span_ms:average(rows.map(r=>r.span)),
    captures:capture.length,capture_ms:average(capture),relights:relight.length,
    relight_ms:average(relight),rays_ms:average(stage('GI ışınları'))}
}

// Aynı karedeki GPU geçişlerinin pencereleri örtüşür. İkili farkları
// toplama. Önbellekten gelen yüzeylerin çizim süresi o karede sıfırdır.
function cubeProfiles(key,gpu) {
  const valid=gpu.filter(r=>r.profile)
  const groups = {
    all:valid,
    outside:valid.filter(r=>r.band==='outside'),
    moved:valid.filter(r=>r.center),
    partial:valid.filter(r=>!r.center && r.faces),
    cached:valid.filter(r=>!r.faces),
    near:valid.filter(r=>Math.abs(r.route-11425)<=125),
  }
  for (const [group,rows] of Object.entries(groups)) {
    assert(rows.length)
    const frames=rows.map(r=>r.profile)
    const row={...key,group,frames:rows.length,span_ms:average(frames.map(r=>r.span))}
    for (const [stage,name] of [['geometry','Yansıma yüzeyleri'],['light','Yerel yansımalar'],['filter','Yansıma filtresi']]) {
      const windows=frames.map(f=>f.stages.get(name)?.window)
      const active=windows.filter(Number.isFinite)
      if (stage!=='geometry') assert.equal(active.length,frames.length,name)
      row[stage+'_active']=active.length
      row[stage+'_ms']=average(windows.map(w=>w??0))
      row[stage+'_p95']=stats(windows.map(w=>w??0)).p95
    }
    add('passes',row)
  }
}

for (const platform of ['metal','web']) {
  for (const variant of ['base','new']) {
    const key={platform,variant}
    const runs=[1,2,3].map(run=>{
      const data=trial(platform,variant,run)
      add('timings',{...key,run,...summary(data)})
      return data
    })
    const frames=runs.flatMap(r=>r.frames), points=runs.flatMap(r=>r.points)
    const treeMiB=Math.max(...runs.map(r=>r.treeMiB))
    add('summary',{...key,...summary({points,frames,treeMiB})})
    for (const [band,group] of Map.groupBy(frames,r=>r.band)) {
      const gaps=group.map(r=>r.gap).filter(Number.isFinite)
      const m=gaps.length?stats(gaps):{}
      add('transitions',{...key,band,...work(group),intervals:gaps.length,mean_ms:m.mean,
        p95_ms:m.p95,max_ms:m.max,over30:gaps.length?gaps.filter(ms=>ms>30).length:null})
    }
    const gpu=trial(platform,variant,'gpu').frames
    assert(gpu.some(r=>r.profile?.stages.has('GI yüzey kaydı')))
    if (reflection) {
      cubeProfiles(key,gpu)
      continue
    }
    // Geçişten bağımsız bütçe. Aralıklar örtüşür, toplamları tasarruf sayılmaz.
    const outside=gpu.filter(r=>r.band==='outside' && r.profile).map(r=>r.profile)
    for (const {name,active,ms,p95,estimate} of stageStats(outside)) {
      add('outside',{...key,stage:name,profiled:outside.length,active,window_ms:ms,p95_ms:p95,estimate_ms:estimate})
    }
    for (const [band,group] of [['all',gpu],...Map.groupBy(gpu,r=>r.band)]) {
      add('gpu',{...key,band,...work(group),...profile(group)})
    }
  }
}

// Aynı varlıklar ve rota, ayrı derlemeler, çakışmayan turlar ve sıra değişimi.
for (const key of ['luma-live','luma_bg.wasm']) {
  assert(hashes.base[key] && hashes.new[key] && hashes.base[key]!==hashes.new[key])
}
for (const [key,value] of Object.entries(hashes.base)) {
  if (!['luma-live','luma_bg.wasm','luma.js'].includes(key)) assert.equal(hashes.new[key],value,key)
}
times.sort((a,b)=>a.start-b.start)
for (const [i,t] of times.entries()) assert(t.start<t.end && (!i || times[i-1].end<t.start))
const controls=times.filter(t=>!t.gpu)
for (let i=0;i<controls.length;i+=2) {
  const {name,variant}=controls[i]
  assert.equal(name,controls[i+1].name)
  assert.equal(variant,(name.startsWith('metal')!==name.endsWith('-2'))?'base':'new')
}
if (!check) {
  mkdirSync(out,{recursive:true})
  writeFileSync(archive,gzipSync(JSON.stringify(raw),{level:9}))
}
function emit(name,data) {
  const file=join(out,name)
  if (check) assert(readFileSync(file,'utf8')===data,'Güncel olmayan kayıt · '+file)
  else writeFileSync(file,data)
}
for (const [name,rows] of tables) emit(name+'.tsv',rows.join('\n')+'\n')
const chart=JSON.stringify(report,(_,v)=>typeof v==='number'?+v.toFixed(5):v)
if (!reflection) emit('data.js','globalThis.scrollReport='+chart+'\n')
console.log(coverage?'H12 ·':reflection?'H11 ·':'H08 ·',controls.length,'canlı tur ve',times.length-controls.length,'GPU profili ·',
  check?'arşivle eşleşiyor':'rapor yazıldı')
