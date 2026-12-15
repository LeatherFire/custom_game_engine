// H11 · Metal'de yalnız canlı turların sunum kimlikleri oyun kareleriyle eşleşir.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {gunzipSync} from 'node:zlib'
import {numbers,stats} from './stats.mjs'
import {phase,phases,readWindow} from './window.mjs'

const args=process.argv.slice(2)
const check=args[0]==='--check'
if (check) args.shift()
const [out='output/reflection-cost']=args
assert(args.length<=1 && !out.startsWith('--'),'node scripts/live/spikes.mjs [--check] [OUTPUT]')
const duration=phases.at(-1).end
const details=[],summary=[]

function trial(raw,archive,variant,run) {
  const name='metal-'+run
  const data=Object.fromEntries(['run.json','host.tsv','rss.tsv','probes.tsv']
    .map(file=>[file,raw[variant+'/'+name+'/'+file]]))
  const {meta,live,host,origin,points}=readWindow(name,data)
  assert(meta.localReflections && meta.frames===undefined)
  const probes=numbers(data['probes.tsv'])
  assert.equal(probes.length,host.length)

  // src/live.rs eksik bildirim için -1, Metal'in sıfır yanıtı için 0 yazar.
  // Her aralığın iki ucunu sunum zamanına göre bul. Araya gönderilmiş ama
  // sunum zamanı olmayan kare girebilir. Isınma kareleri de ilk uç olabilir.
  const shown=host.filter(h=>h.presented>0 && h.presented>=origin && h.presented<origin+duration)
    .sort((a,b)=>a.presented-b.presented)
  assert.equal(shown.length,points.length+1)
  const intervals=new Map(points.map(([end,gap],i)=>{
    const a=shown[i], b=shown[i+1]
    assert.equal(b.presented-origin,end)
    const span=b.submitted-a.submitted
    const delta=(b.presented-b.submitted)-(a.presented-a.submitted)
    assert(Math.abs(span+delta-gap)<.00001)
    return [b.id,{prev_shown_id:a.id,submit_span_ms:span,latency_delta_ms:delta,gap_ms:gap}]
  }))
  let shift
  const rows=live.map(h=>{
    const {id,route,dx,submitted,presented}=h
    const p=probes[id]
    assert.equal(p.id,id)
    const {grid,changed,record,reuse,patch,status,faces,center}=p
    assert([grid,changed,record,reuse,patch,status,faces,center].every(Number.isInteger))
    if (grid) shift=id
    const stage=phase(route).key
    const moving=stage==='orbit' && dx<0 && center===63 && faces===63 &&
      reuse===1 && status===2 && !changed && !grid && !record && !patch
    const {prev_shown_id,submit_span_ms,latency_delta_ms,gap_ms}=intervals.get(id)??{}
    // submitted, frame.present() dönüşünde alınır. latency_ms sürücü,
    // kuyruk ve sunum beklemesini de içerebilir. GPU süresi değildir.
    return {archive,variant,run,id,route,phase:stage,near:+(Math.abs(route-11425)<=125),moving:+moving,
      dx,dt_ms:h.dt,grid,grid_age:shift===undefined?null:id-shift,changed,record,reuse,patch,status,faces,center,
      idle_ms:id?h.start-host[id-1].submitted:null,acquire_ms:h.acquired-h.start,script_ms:h.scripted-h.acquired,
      host_render_ms:h.rendered-h.scripted,present_call_ms:submitted-h.rendered,
      submit_step_ms:id?submitted-host[id-1].submitted:null,submitted,presented,
      latency_ms:presented>0?presented-submitted:null,prev_shown_id,submit_span_ms,latency_delta_ms,gap_ms}
  })
  const peak=Math.max(...rows.map(r=>r.gap_ms??0))
  const context=new Set()
  for (const r of rows) {
    if (r.gap_ms===peak || r.gap_ms>30 || r.presented===0) {
      context.add(r.prev_shown_id)
      for (let k=-2;k<=2;k++) context.add(r.id+k)
    }
  }
  for (const r of rows) {
    if (r.near || context.has(r.id)) details.push({...r,peak:+(r.gap_ms===peak)})
  }
  return rows
}

function describe(archive,variant,run,rows) {
  for (const group of ['all','near','moving']) {
    const sample=group==='all'?rows:rows.filter(r=>r[group])
    const row={archive,variant,run,group,frames:sample.length,zero_time:sample.filter(r=>r.presented===0).length,
      intervals:sample.filter(r=>Number.isFinite(r.gap_ms)).length,over30:sample.filter(r=>r.gap_ms>30).length}
    for (const key of ['acquire_ms','host_render_ms','submit_step_ms','latency_ms','gap_ms']) {
      const values=sample.map(r=>r[key]).filter(Number.isFinite)
      const dist=values.length?stats(values):{}
      for (const p of ['p50','p95','max']) row[key+'_'+p]=dist[p]
    }
    summary.push(row)
  }
}

// H08 eski olayı açıklar. Yeni hız kıyasının iki tarafı da H11 arşivinden gelir.
for (const [archive,dir,variants] of [['H08','output/scroll',['new']],['H11',out,['base','new']]]) {
  const raw=JSON.parse(gunzipSync(readFileSync(join(dir,'records.json.gz'))))
  for (const variant of variants) {
    const rows=[1,2,3].flatMap(run=>{
      const frames=trial(raw,archive,variant,run)
      describe(archive,variant,run,frames)
      return frames
    })
    describe(archive,variant,'all',rows)
  }
}
for (const [file,rows] of [['spikes.tsv',details],['spike-stats.tsv',summary]]) {
  const path=join(out,file)
  const header=Object.keys(rows[0])
  const fmt=v=>typeof v==='number'?+v.toFixed(5):v??'NA'
  const text=[header,...rows.map(r=>header.map(k=>fmt(r[k])))].map(row=>row.join('\t')).join('\n')+'\n'
  if (check) assert(readFileSync(path,'utf8')===text,'Güncel olmayan kayıt · '+path)
  else writeFileSync(path,text)
}
console.log('H11 · Metal sunum aralıkları ·',check?'arşivle eşleşiyor':'rapor yazıldı')

// H08'deki uzun aralığın gerçek olayları. İki satır aynı zaman eksenini
// paylaşır. Sıfır kayda yapay bir gösterim anı yerleştirme.
const old=details.filter(r=>r.archive==='H08' && r.run===2)
const end=old.find(r=>r.peak), first=old.find(r=>r.id===end.prev_shown_id)
const middle=old.find(r=>r.id===first.id+1)
assert(end.id===middle.id+1 && middle.presented===0 && first.presented>0)
const ms=t=>t.toFixed(2).replace('.',',')+' ms'
const x=t=>155+720*(t-first.submitted)/(end.presented-first.submitted)
const lane=(y,label,times)=>{
  const xs=times.map(([r,t])=>x(r[t]))
  return `<text x="26" y="${y+5}" font-weight="600">${label}</text>
    <path d="M${xs[0]} ${y} H${xs.at(-1)}" stroke="currentColor" stroke-width="2"/>
    ${times.map(([r],i)=>`<circle cx="${xs[i]}" cy="${y}" r="6" fill="currentColor"/>
      <text text-anchor="middle" x="${xs[i]}" y="${y-15}">${r.id}</text>
      ${i?`<text text-anchor="middle" x="${(xs[i]+xs[i-1])/2}" y="${y+24}">${ms(times[i][0][times[i][1]]-times[i-1][0][times[i-1][1]])}</text>`:''}`).join('')}`
}
const timeline=`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 940 276" width="752" height="220.8" role="img" aria-labelledby="title detail">
<title id="title">Metal · H08 ikinci tur · ${ms(end.gap_ms)}</title>
<desc id="detail">666, 667 ve 668 gönderildi. 667 için geçerli bir sunum zamanı yok. Ekrandaki aralık 666 ile 668 arasında.</desc>
<rect width="940" height="276" rx="14" fill="#101a20"/>
<g font-family="-apple-system,system-ui,sans-serif" font-size="15" fill="#f1f6f6" style="font-variant-numeric:tabular-nums">
<text x="26" y="33" font-size="19" font-weight="650">Kamera dönüşü · Aynı saatle kaydedilen üç kare</text>
<text x="906" y="32" text-anchor="end" fill="#afc3cc">H08  /  Metal  /  2. tur</text>
<g fill="none" stroke="#54707e" stroke-dasharray="4 5">
${[first,end].map(r=>`<path d="M${x(r.submitted)} 96 V122 L${x(r.presented)} 150 V159"/>`).join('')}
</g>
<g fill="#a5c8ff" color="#a5c8ff">${lane(88,'Gönderim',[first,middle,end].map(r=>[r,'submitted']))}</g>
<g fill="#7ce2cd" color="#7ce2cd">${lane(190,'Sunum',[first,end].map(r=>[r,'presented']))}</g>
<text x="26" y="252" fill="#f7d392">667. kare için Metal sıfır bildirdi. Bu karenin ekrana ulaştığını doğrulayamıyoruz.</text>
</g>
</svg>\n`
const diagram=join(out,'presentation.svg')
if (check) assert(readFileSync(diagram,'utf8')===timeline,'Güncel olmayan kayıt · '+diagram)
else writeFileSync(diagram,timeline)
