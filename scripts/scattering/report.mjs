// İki dağıtım ve tek deney derlemesi. Kimlikler ve eşleşmeler açık tutulur.
// --check arşivdeki PNG'leri yeniden ölçer, .tools ve GPU gerektirmez.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join} from 'node:path'
import {models} from '../models/corpus.mjs'
import {extension,lights,plate,samples} from './plates.mjs'
import {difference,rgb,strip} from './pixels.mjs'

const dest='output/scattering', file=join(dest,'measurements.json')
const check=process.argv[2]==='--check'
const verify=process.argv[2]==='--verify'
assert(process.argv.length===(check||verify?3:2))
const read=path=>JSON.parse(readFileSync(path,'utf8'))
const hash=data=>createHash('sha256').update(data).digest('hex')
const phases=['before','after','scatter'], platforms=['metal','web']
const ids=phase=>samples(phase).flatMap(name=>lights.map(light=>name+'-'+light))
const copy=new Map(), image=new Map()

function capture(phase) {
  // Use the reviewed pre-change recording on a clean checkout.
  if (verify && phase==='before') return read(file).runs.before
  const path=readFileSync(join('.tools/m06',phase,'latest.txt'),'utf8').trim()
  const raw=read(path)
  assert.equal(raw.phase,phase)
  assert.deepEqual(raw.rows.map(r=>r.id),ids(phase))
  const rows={}
  for(const {id,path:model,packet,metal,web} of raw.rows) {
    for(const k of ['gpu','status','issues','features']) assert.deepEqual(metal.report[k],web.report[k],id)
    assert.notEqual(metal.report.status,'error')
    assert.equal(metal.report.path,model)
    const png={}
    for(const target of platforms) {
      const frame=join(dirname(path),'frames',id+'-'+target+'.png')
      png[target]=hash(readFileSync(frame))
      copy.set(phase+'-'+id+'-'+target+'.png',frame)
    }
    const {textureBytes,geometryBytes,triangles}=metal.report.gpu
    const issues=metal.report.issues.map(i=>[i.code,i.extension??null])
    const diffuse=metal.report.features.diffuseTransmissionMaterials??[]
    rows[id]={model,packet,textureBytes,geometryBytes,triangles,issues,diffuse,ms:{metal:metal.ms,web:web.ms},png}
  }
  return {inputs:raw.inputs,builds:raw.builds,rows}
}

const records=check?read(file):{schema:1,runs:Object.fromEntries(phases.map(p=>[p,capture(p)]))}
assert.equal(records.schema,1)
const metrics={platforms:{},versions:{},strips:{},zero:{}}
const get=(phase,id,platform)=>image.get(phase+'-'+id+'-'+platform)
const inputs={}
for(const phase of phases) {
  const {builds,rows}=records.runs[phase]
  for (const binary of ['luma_bg.wasm','model_check','luma.js']) assert.match(builds[binary],/^[a-f0-9]{64}$/)
  assert.deepEqual(Object.keys(rows),ids(phase))
  for(const sample of samples(phase)) {
    const m=models.find(item=>item.id===sample)
    const path=m?'assets/q03/'+sample+'/'+m.files[0].path:'assets/m06/'+sample+'.gltf'
    if(m) for(const f of m.files) inputs['assets/q03/'+sample+'/'+f.path]=f.sha256
    else inputs[path]=hash(plate(sample))
    for(const light of lights) {
      const id=sample+'-'+light, row=rows[id]
      assert.equal(row.model,path)
      assert.equal(records.runs[phase].inputs[path],inputs[path])
      assert.deepEqual(row.packet,records.runs.before.rows[id].packet,id+' · TS paketi')
      const camera=records.runs.before.rows[(m?sample:'plain')+'-front'].packet.slice(-32,-16)
      assert.deepEqual(row.packet.slice(-32,-16),camera,id+' · kamera')
      assert.deepEqual(row.packet.slice(-16),records.runs.before.rows['plain-'+light].packet.slice(-16),id+' · ışık')
      assert.equal(row.packet.at(-12),light==='front'?1:-1,id+' · ışık yönü')
      assert.equal(row.triangles,records.runs.before.rows[id].triangles)
      assert(row.geometryBytes>0 && row.textureBytes>0)
      const baseline=records.runs.before.rows[id]
      // The large opaque fruit previously had extra static LOD indices.
      // Layered materials keep their original mesh at every distance.
      if(sample==='orange' && phase==='after') assert(row.geometryBytes<baseline.geometryBytes)
      else assert.equal(row.geometryBytes,baseline.geometryBytes,id+' · geometri belleği')
      if(phase!=='before') {
        if(['thin','orange','plant'].includes(sample)) assert(row.textureBytes>baseline.textureBytes)
        else assert.equal(row.textureBytes,baseline.textureBytes,id+' · ek doku gerekmiyor')
      }
      const missing=row.issues.some(([code,ext])=>code==='UNSUPPORTED_OPTIONAL_EXTENSION' && ext===extension)
      assert.equal(missing,phase==='before' && sample!=='plain',phase+' · '+id+' · destek tanısı')
      const active=phase!=='before' && !['plain','zero'].includes(sample)
      assert.deepEqual(row.diffuse,active?[sample==='plant'?1:0]:[],phase+' · '+id+' · malzeme')
      for(const p of platforms) {
        assert(Number.isFinite(row.ms[p]) && row.ms[p]>0)
        const key=phase+'-'+id+'-'+p, name=key+'.png'
        const bytes=readFileSync(check || (verify && phase==='before')?join(dest,'frames',name):copy.get(name))
        assert.equal(hash(bytes),row.png[p],name)
        const data=rgb(bytes)
        image.set(key,data)
        if(!m) metrics.strips[key]=[0.25,0.5,0.75].map(v=>strip(data,v))
        if(phase!=='before') {
          const prev=phase==='scatter'?'after':'before'
          metrics.versions[key]=difference(get(prev,id,p),data)
        }
      }
      const diff=difference(get(phase,id,'metal'),get(phase,id,'web'))
      metrics.platforms[phase+'-'+id]=diff
      assert(diff.mae<1,phase+' · '+id+' · Metal/WebGPU farkı')
    }
  }
}
for(const phase of ['before','after']) assert.deepEqual(records.runs[phase].inputs,inputs)
for(const binary of ['luma_bg.wasm','model_check']) {
  assert.equal(new Set(phases.map(p=>records.runs[p].builds[binary])).size,3,binary+' derlemeleri')
}

// Bölgesel renklerin yönü sınanır. Ton eşleme nedeniyle ekrandaki RGB,
// hacimden çıkan toplam enerjiye veya fiziksel saçılma katsayısına eşit değildir.
for(const p of platforms) {
  const row=(name,i)=>metrics.strips[name+'-'+p][i]
  for(const light of lights) {
    const zero=difference(get('after','plain-'+light,p),get('after','zero-'+light,p))
    metrics.zero[light+'-'+p]=zero
    assert.equal(zero.peak,0,p+' · sıfır katsayılı levha')
    assert(metrics.versions['after-zero-'+light+'-'+p].mae<0.01,p+' · ön sürümdeki sıfır')
    assert.equal(metrics.versions['scatter-thin-'+light+'-'+p].peak,0,p+' · ince levhada deney kapalı kalmalı')
    assert(metrics.versions['scatter-wedge-'+light+'-'+p].pixels>500,p+' · hacim deneyi '+light)
  }
  const front=row('after-thin-front',0), back=row('after-thin-back',0)
  const tint=row('after-thin-back',2)[2]
  const total=rgb=>rgb[0]+rgb[1]+rgb[2]
  const wedge=row('after-wedge-back',1)
  const scatter=row('scatter-wedge-back',1)
  console.log(p,JSON.stringify({front,back,tint,wedge,scatter}))
  assert(total(front[0])>total(front[1]) && total(front[1])>total(front[2]),p+' · önde azalan yansıma')
  assert(total(back[0])<total(back[1]) && total(back[1])<total(back[2]),p+' · arkada artan geçiş')
  assert(tint[0]>tint[2]+15 && back[2][2]>tint[2]+15,p+' · aktarım rengi')
  assert(scatter[1][1]>wedge[1][1] && scatter[2][2]>wedge[2][2],p+' · deneyde orta yeşil ve kalın mavi')
  assert(wedge[0][1]>wedge[1][1] && wedge[1][1]>wedge[2][1] && wedge[2][0]>wedge[2][2]+10,p+' · kalınlığa bağlı renk')
  for(const model of ['orange','plant']) {
    assert(metrics.versions['after-'+model+'-back-'+p].pixels>100,p+' · '+model)
  }
}
if(check) {
  assert.deepEqual(records.metrics,metrics,'M06-C ölçümleri güncel değil')
} else if(!verify) {
  mkdirSync(join(dest,'frames'),{recursive:true})
  for(const [name,src] of copy) copyFileSync(src,join(dest,'frames',name))
  writeFileSync(file,JSON.stringify({...records,metrics},null,2)+'\n')
}
console.log('M06-C · '+image.size+' kare · '+Object.keys(metrics.platforms).length+' Metal/WebGPU çifti doğrulandı.')
