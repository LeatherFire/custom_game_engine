// Uzun kabul yürüyüşünü kısa geliştirme turundan, GPU karelerini ses olaylarından ayır.
import assert from 'node:assert/strict'
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {engine,json,text} from '../projects/project.mjs'

const images=['metal-menu','metal-pine','metal-salute','metal-finish','metal-protected','metal-quota',
  'web-english','web-narrow','web-load','web-wave','web-sun','web-confirm','web-quota']
const data=['metal.json','web.json','packages.json','diagnostics.json']
const archive=join(engine,'output/trail')

// İlk önizlemenin arşivden çalıştırılan kısa turu da aynı kayıt ve hareket koşullarına tabidir.
export function checkWalk(records,web,seconds) {
  const trace=records.slice()
  if(web) {
    const quota=trace.pop(), invalid=trace.pop()
    assert(quota.part==='quota' && quota.saves===1 && quota.paused && quota.modal)
    assert.deepEqual(JSON.parse(quota.stored),{version:1,stop:2,english:true})
    assert(invalid.part==='invalid' && invalid.stored==='{bad' && invalid.saves===0)
    for(const t of [invalid,quota]) {
      assert.deepEqual(t.errors,[])
      assert(t.ready && t.clears===0)
    }
  }
  assert.deepEqual(trace.slice(0,6).map(t=>t.part),['open','pine','reload','wave','sun','reset'])
  const opened=trace[0], loaded=trace[2], end=trace.at(-1)
  assert(opened.metres>4 && opened.steps>=5)
  assert.equal(loaded.pose[3],0)
  assert(Math.abs(loaded.pose[2]-17)<1e-6)
  assert.equal(end.part,'reset')
  const phases=['pine','wave','sun','reset']
  for(const [i,t] of trace.entries()) {
    if(i>5) assert.equal(t.part,phases[(i-6)%4])
    if(web) {
      assert.deepEqual(t.errors,[])
      assert(t.ready)
    }
    assert(Number.isFinite(t.active) && t.wall>=t.active)
    assert.deepEqual(t.size,[1280,800])
    const stop={open:0,pine:1,reload:1,wave:2,sun:3,reset:0}[t.part]
    assert.deepEqual(JSON.parse(t.stored),stop?{version:1,stop,english:false}:null)
    assert.equal(t.paused,t.part==='sun')
    assert.equal(t.modal,t.paused)
    assert.equal(t.pose[4],true)
    if(t.part==='reset') {
      assert.equal(t.pose[3],0)
      assert(Math.abs(t.pose[2]-25)<1e-6)
    }
    if (i>2) {
      assert(t.active>=trace[i-1].active && t.frames>trace[i-1].frames)
      assert(t.steps>=trace[i-1].steps && t.metres>=trace[i-1].metres)
    }
    assert.equal(t.drops,0)
  }
  const rounds=trace.filter(t=>t.part==='reset').length
  const metres=end.metres-loaded.metres, steps=end.steps-loaded.steps
  assert(end.active-loaded.active>=seconds && end.wall-loaded.wall>=seconds)
  assert(metres>=38*rounds && steps>=46*rounds && Math.abs(metres/.8-steps)<rounds*2)
  if(web) {
    assert.equal(end.saves,rounds*3-1)
    assert.equal(end.clears,rounds)
  } else assert(end.maxVoices>=3)
  return {rounds,active:end.active-loaded.active,wall:end.wall-loaded.wall,metres,steps,
    frames:end.frames-loaded.frames,maxGapMs:end.maxGapMs,...(web?{browser:end.chrome}:{maxVoices:end.maxVoices})}
}

export function report(dir,seconds=600) {
  const read=name=>JSON.parse(text(join(dir,name+'.json')))
  const packages=read('packages'), checks=read('diagnostics')
  assert.equal(packages.smoke,24)
  assert.equal(packages.signature,'ad hoc')
  assert.deepEqual(packages.probes,[])
  for(const name of ['appBytes','webBytes']) assert(packages[name]>1_000_000)
  for(const path of ['assets/audio/left.wav','assets/audio/right.wav','assets/animation/walker.glb',
    'assets/trail/pine-mark.glb','assets/trail/wave-mark.glb','assets/trail/sun-mark.glb',
    'licenses/woodland.md','licenses/trail.md','NOTICE.md']) assert.match(packages.files[path],/^[a-f0-9]{64}$/)
  assert.notEqual(packages.files['assets/audio/left.wav'],packages.files['assets/audio/right.wav'])
  assert.equal(checks.web.source,checks.metal.source)
  const summary={images:{}}
  for(const platform of ['metal','web']) {
    const diag=checks[platform], web=platform==='web'
    assert.equal(diag.projectId,packages.id)
    assert.equal(diag.steps,40)
    assert(diag.objects>500 && diag.focus==='play')
    for(const issue of diag.issues) {
      assert.equal(issue.severity,'warning')
      assert.equal(issue.code,'WIND_NAME_DEPENDENT')
    }
    summary[platform]=checkWalk(read(platform),web,seconds)
  }
  for(const name of images) {
    const png=readFileSync(join(dir,name+'.png'))
    assert.equal(png.toString('ascii',1,4),'PNG')
    const size=['web-narrow','web-english'].includes(name)?[360,640]:[1280,800]
    assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],size)
    summary.images[name]=sha(png)
  }
  assert.equal(new Set(Object.values(summary.images)).size,images.length)
  return summary
}

if(import.meta.main && process.argv[2]==='--quick') {
  if(!process.argv[3]) throw Error('Kısa tur kayıtlarının bulunduğu klasörü belirtin.')
  const dir=resolve(process.argv[3])
  for(const platform of ['metal','web']) {
    const data=JSON.parse(text(join(dir,platform+'.json')))
    const summary=checkWalk(data,platform==='web',0)
    assert.equal(summary.rounds,1)
    console.log('J07 · '+platform+' · bir kısa tur, '+summary.steps+' adım olayı')
  }
} else if(import.meta.main) {
  const publish=process.argv[2]==='--reviewed'
  if(publish && !process.argv[3]) throw Error('İncelenen kanıt klasörünü belirtin.')
  const summary=report(publish?resolve(process.argv[3]):archive)
  const file=join(archive,'summary.json')
  if(publish) {
    mkdirSync(archive,{recursive:true})
    for(const name of [...data,...images.map(n=>n+'.png')]) {
      copyFileSync(join(resolve(process.argv[3]),name),join(archive,name))
    }
    writeFileSync(file,json(summary))
  } else assert.deepEqual(JSON.parse(text(file)),summary)
  console.log('U05 · Metal ve WebGPU · '+summary.metal.rounds+' / '+summary.web.rounds+' tur')
}
