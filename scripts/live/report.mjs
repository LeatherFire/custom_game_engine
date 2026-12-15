// Derive every summary from the archived measurements. No device required for --check.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { gzipSync, gunzipSync } from 'node:zlib'
import { join } from 'node:path'
import { numbers, intervals, pacing, stats, gpuFrames, stageStats } from './stats.mjs'

const [dir,dest='output/live',option] = process.argv.slice(2)
assert(dir,'node scripts/live/report.mjs RUN_DIRECTORY|--check [OUTPUT_DIRECTORY]')
const check = dir==='--check'
const archive = join(dest,'records.json.gz')
const read = path => readFileSync(path,'utf8')
const names = {idle:'Bekleme',approach:'Yaklaşma',stairs:'Basamaklar',terrace:'Teras',contact:'Temas',
  slide:'Duvar boyunca',turn:'Dönüş',return:'Geri yürüyüş',settle:'Yavaşlama',orbit:'Kamera turu',rest:'Duruş'}
const route = read('scripts/live/route.tsv')
const phases = []
for (const line of route.trim().split('\n').slice(1)) {
  const [end,key,mask,x] = line.split('\t')
  const start = phases.at(-1)?.end ?? 0
  assert(names[key] && +end>start)
  phases.push({start,end:+end,name:names[key],key,mask:+mask,x:+x})
}
const duration = phases.at(-1).end
const active = r => r.route>=0 && r.route<duration
const phase = t => phases.find(p=>t>=p.start && t<p.end)
const round = x => typeof x==='number' ? +x.toFixed(5) : x
const records = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {
  device:execFileSync('sysctl',['-n','machdep.cpu.brand_string'],{encoding:'utf8'}).trim()
}
const runs = [], gpu = [], diagnostic = [], tables = {}
function table(file,row) {
  const rows = tables[file] ??= [Object.keys(row).join('\t')]
  assert.equal(rows[0],Object.keys(row).join('\t'))
  rows.push(Object.values(row).map(round).join('\t'))
}
function emit(file,content) {
  const path = join(dest,file)
  if (check) assert(read(path)===content,'Outdated: '+path)
  else writeFileSync(path,content)
}

const paired = check ? 'metal-full1' in records : option==='--pairs'
const controls = paired ? ['full1','ssr1','full2','ssr2','full3','ssr3'] : []
let hashes,version
for (const [target,platform] of [['metal','Metal'],['web','WebGPU']]) {
  for (const mode of [1,2,3,'gpu','detail',...controls]) {
    const name = target+'-'+mode
    const profile = mode==='gpu'||mode==='detail'
    const web = target==='web'
    if (!check) {
      const files = ['run.json','host.tsv','rss.tsv']
      if (web) files.push('trace.json')
      if (profile) files.push('gpu.txt')
      records[name] = Object.fromEntries(files.map(f=>[f,read(join(dir,name,f))]))
    }
    const raw = records[name]
    const meta = JSON.parse(raw['run.json'])
    const trace = web && JSON.parse(raw['trace.json'])
    assert.equal(meta.name,name)
    hashes ??= meta.hashes
    assert.deepEqual(hashes,meta.hashes)
    assert.equal(hashes['scripts/live/route.tsv'],createHash('sha256').update(route).digest('hex'))
    const host = numbers(raw['host.tsv'])
    const memory = numbers(raw['rss.tsv'])
    const live = host.filter(active)
    assert.equal(host.length,meta.submissions)
    assert(host.at(-1).route>=duration && live[0].route===0 && memory.length>=40)
    assert(Math.abs(host.reduce((n,r)=>n+r.dx,0)-phases.reduce((n,p)=>n+p.x,0))<.01)
    for (const [i,r] of host.entries()) {
      assert(r.id===i && r.start<=(r.acquired??r.scripted) && (r.acquired??r.start)<=r.scripted &&
        r.scripted<=r.rendered && r.rendered<=r.submitted && (!i || r.start>=host[i-1].submitted))
      assert.equal(r.keys,phase(r.route)?.mask??0)
    }
    if (web) {
      version ??= trace.version
      assert.equal(trace.version,version)
      assert(trace.valid && !trace.dataLossOccurred && trace.durationMs>=duration && trace.firstReadyFeedbackMs>=0)
      assert.equal(trace.presentMs.length,meta.presentations)
    } else {
      assert.equal(host.filter(r=>r.presented>0).length,meta.presentations)
      assert(!live.some(r=>r.presented<0),'Missing live Metal callbacks')
    }
    const origin = web ? trace.start : live[0].acquired
    const presented = web ? trace.presentMs : host.filter(r=>r.presented>0).map(r=>r.presented-origin)
    const points = intervals(presented,duration)
    assert(points[0][0]-points[0][1]<250 && points.at(-1)[0]>duration-250)
    const byPhase = (items,getTime,fn) => {
      for (const p of phases) fn(p,items.filter(item=>phase(getTime(item))===p))
    }
    const perf = pacing(points)
    if (controls.includes(mode)) {
      assert.equal(meta.localReflections,mode.startsWith('full'))
      diagnostic.push({platform,pair:+mode.at(-1),local:meta.localReflections,ms:perf.mean})
      table('diagnostic',{name,localReflections:meta.localReflections,...perf})
      continue
    }
    const rss = Math.max(...memory.map(r=>r.sum_KiB))/1024
    const first = web ? trace.first : host[0].submitted
    const feedback = web ? trace.ready+trace.firstReadyFeedbackMs : Math.min(...presented)+origin
    table('checks',{name,submittedAll:host.length,submittedRoute:live.length,feedbackRoute:points.length+1,
      skippedGpuAll:meta.skipped??'',missingMetal:web?'':host.filter(r=>r.presented<0).length,
      zeroMetalRoute:web?'':live.filter(r=>r.presented===0).length,partialChrome:web?trace.partialFrames:'',
      warmMs:origin-(web?trace.ready:host[0].acquired),dx:host.reduce((n,r)=>n+r.dx,0),rssSamples:memory.length})
    if (profile) {
      const frames = gpuFrames(raw['gpu.txt'],host).filter(active)
      assert(frames.length>=live.length*.95,'Insufficient GPU coverage: '+name)
      const span = stats(frames.map(f=>f.span))
      const stages = stageStats(frames)
      for (const stage of stages) table('gpu',{run:name,frames:frames.length,spanMs:span.mean,spanP95:span.p95,...stage})
      if (mode==='gpu') gpu.push({platform,frames:frames.length,span:span.mean,stages})
      byPhase(frames,r=>r.route,(p,group)=>{
        const spanMs = stats(group.map(f=>f.span)).mean
        for (const stage of stageStats(group)) table('gpu-phases',{run:name,phase:p.key,frames:group.length,spanMs,...stage})
      })
      continue
    }
    const callbackFps = 1000*(live.length-1)/(live.at(-1).start-live[0].start)
    table('summary',{name,...perf,hostFps:callbackFps,first,feedback,rss,rootMiB:Math.max(...memory.map(r=>r.root_KiB))/1024})
    runs.push({platform,round:mode,...perf,rss,first,points})
    byPhase(points,point=>point[0],(p,group)=>table('phases',{name,phase:p.key,...pacing(group)}))
    for (const [end,gap] of points) {
      if (gap>33.4 || gap===perf.max) table('stalls',{name,end,gap,phase:phase(end).key,peak:+(gap===perf.max)})
    }
    if (!web) {
      // A zero Metal timestamp has a frame id but no display time. Keep it
      // between its neighbours so skipped drawables are visible in the log.
      const end = points.find(([,gap])=>gap===perf.max)[0]
      const peak = host.findIndex(r=>r.presented-origin===end)
      assert(peak>=0)
      for (const r of host.slice(Math.max(0,peak-3),peak+4)) {
        table('metal-peaks',{name,id:r.id,route:r.route,shown:r.presented>0?r.presented-origin:'',
          surface:r.acquired-r.start,script:r.scripted-r.acquired,render:r.rendered-r.scripted,
          present:r.submitted-r.rendered,submit:r.submitted-origin})
      }
    }
    const stages = web
      ? {script:r=>r.scripted-r.start,wasmTick:r=>r.rendered-r.scripted,afterTick:r=>r.submitted-r.rendered}
      : {surface:r=>r.acquired-r.start,script:r=>r.scripted-r.acquired,render:r=>r.rendered-r.scripted,
         present:r=>r.submitted-r.rendered,submitToShown:r=>r.presented>0?r.presented-r.submitted:null}
    for (const [stage,measure] of Object.entries(stages)) {
      const values = live.map(measure).filter(v=>v!==null)
      table('cpu',{name,stage,frames:values.length,...stats(values)})
    }
  }
}
if (!check) {
  mkdirSync(dest,{recursive:true})
  writeFileSync(archive,gzipSync(JSON.stringify(records),{level:9}))
}
for (const [file,rows] of Object.entries(tables)) emit(file+'.tsv',rows.join('\n')+'\n')
const data = {device:records.device,version,phases,runs,gpu,diagnostic}
emit('data.js','globalThis.liveData='+JSON.stringify(data,(_,v)=>round(v))+'\n')
console.log('H01 · 6 canlı tur, 4 GPU profili'+(paired?', 6 ayrı tanı çifti':'')+' · '+(check?'arşivle eşleşiyor':'rapor yazıldı'))
