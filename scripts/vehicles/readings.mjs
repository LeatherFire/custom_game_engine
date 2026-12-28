// Keep changing readings next to their interpretation in the reviewed report.
// Rendering and re-measuring pixels are separate, explicit commands.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'

const number=(n,d=2)=>n.toLocaleString('tr-TR',{minimumFractionDigits:d,maximumFractionDigits:d}).replace('-','−')
const pair=values=>values.map(n=>number(n,0)).join(' / ')
const link=(text,path)=>'['+text+']('+path+')'
const row=cells=>'| '+cells.join(' | ')+' |'
const offset=({badge,fast})=>number(Math.hypot(badge.x-fast.x,badge.y-fast.y))+' px'

export function readings(dir,{read},series,runs,reviewed){
  const file=join(dir,'README.md')
  const original=readFileSync(file,'utf8')
  let report=original
  function block(key,rows){
    const start='<!-- '+key+' -->'
    const end='<!-- /'+key+' -->'
    const a=report.indexOf(start), b=report.indexOf(end)
    assert(a>=0 && b>a && a===report.lastIndexOf(start) && b===report.lastIndexOf(end),key)
    report=report.slice(0,a+start.length)+'\n\n'+rows.join('\n')+'\n\n'+report.slice(b)
  }
  const car=read('models.json').cars.regent
  block('inventory',[
    '| [Dosya envanteri](models.json) | GLB | Boyut | Parça örneği | Teker bağlantısı | Üçgen |',
    '| --- | ---: | ---: | ---: | ---: | ---: |',
    row(['Yatay ızgara',car.files,number(car.bytes,0)+' bayt',car.instances,car.links,number(car.triangles,0)])])
  const old=read('old-camera.json')
  const camera=[],browser=[]
  for(const [lang,name] of [['ts','TypeScript'],['rust','Rust']]){
    const prefix=lang+'-web'
    const {cluster,frames,stats,panels,audio}=read(prefix+'.json')
    const {needle,lifted,selector,reverse}=cluster
    const title=link(name,prefix+'.json')
    camera.push(row([title, link(offset(old[lang]),'old-camera-'+lang+'-speed.png'),
      link(offset(cluster),prefix+'-speed.png'), number(needle.angle)+'° → '+number(lifted.angle)+'°',
      link(number(Math.abs(selector.x-reverse.x))+' px',prefix+'-driver-r.png'),
      link(number(Math.max(...series.map(s=>s[lang+'Px'])),3)+' px',lang+'-seat.json')]))
    browser.push(row([title,number(frames,0),number(stats[0].maxKmh)+' km/sa',
      ...['half','open','shut'].map(key=>link(number(panels[key],0),prefix+'-'+key+'.png')),
      pair([audio.active,audio.blocks]),number(audio.stereo,0)]))
  }
  block('camera',[
    '| Paket | [Önce](old-camera.json) | Şasi bağlantısıyla | İbrenin ekseni | D ve R arası | Değişken adımda en büyük sapma |',
    '| --- | ---: | ---: | ---: | ---: | ---: |', ...camera])
  block('browser',[
    '| Paket | Kare | En yüksek hız | Yarım kaput | Tümü açık | Yeniden kapalı | Sesli blok / toplam | Stereo farkı olan blok |',
    '| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |', ...browser])
  const seatRows=[
    '| Kamera | Görünen kare | Ortanca sapma | En büyük sapma | En yüksek hızda | İlk ABS örneğinde |',
    '| --- | ---: | ---: | ---: | ---: | ---: |',
  ]
  const peak=series.reduce((a,b)=>a.kmh>b.kmh?a:b)
  const brake=series.find(s=>s.abs)
  for(const [key,name] of [['predicted','TS · Önceki tahmin'],['ts','TS · Şasi'],['rust','Rust · Şasi']]){
    const px=s=>s[key+'Px']
    const sorted=series.map(px).filter(v=>v!==null).sort((a,b)=>a-b)
    const middle=(sorted.length-1)/2
    const median=(sorted[Math.floor(middle)]+sorted[Math.ceil(middle)])/2
    const values=[median,sorted.at(-1),px(peak),px(brake)]
    seatRows.push(row([link(name,key+'-seat.png'),sorted.length+' / '+series.length,
      ...values.map(v=>v===null?'Görünmüyor':number(v,3)+' px')]))
  }
  block('replay',seatRows)
  const lamps=[],timing=[]
  for(const [key,name] of [['metal','Metal'],['web','WebGPU']]){
    const prefix=key==='metal'?'regent-lamps':'regent-web-lamps'
    const [,brake,reverse,both]=read(prefix+'.json')
    lamps.push(row([link(name,prefix+'.json'),link(pair(brake.red),prefix+'-brake.png'),
      pair(brake.white),link(pair(reverse.white),prefix+'-reverse.png'),
      link(pair(both.red),prefix+'-both.png'),pair(both.white)]))
    for(const [index,run] of runs.entries())for(const fog of [false,true]){
      const n=index+1, path=(fog?'fog-live-':'live-')+n+'.json'
      const v=(fog?read(path):run)[key]
      timing.push(row([link(name+' '+n+(fog?' · Sisli':' · Açık hava'),path),v.frames,number(v.seconds,3)+' sn',
        number(v.updatesPerSecond),number(v.medianMs)+' ms',number(v.p95Ms)+' ms',v.over33,number(v.maxKmh)+' km/sa']))
    }
  }
  block('lamps',[
    '| Hedef | Fren, kırmızı | Fren, beyaz | Geri, beyaz | Fren ve geri, kırmızı | Fren ve geri, beyaz |',
    '| --- | ---: | ---: | ---: | ---: | ---: |', ...lamps])
  block('timing',[
    '| Deneme | Aralık | Süre | Güncelleme/sn | Ortanca | p95 | 33,33 ms üzeri | Hız |',
    '| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |', ...timing])
  if(reviewed && original!==report)writeFileSync(file,report)
  else assert(report===original,'Regent LX · reviewed tables no longer match the recordings')
}
