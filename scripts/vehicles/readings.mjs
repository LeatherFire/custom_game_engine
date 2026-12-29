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

function sections(dir,reviewed){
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
  function finish(){
    if(reviewed && original!==report)writeFileSync(file,report)
    else assert(report===original,dir+' · reviewed tables no longer match the recordings')
  }
  return {block,finish}
}

const rms=audio=>number(audio.rmsError*1e9)+' × 10⁻⁹'

export function readings(dir,{read},series,runs,reviewed){
  const {block,finish}=sections(dir,reviewed)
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
  const replay=series.reduce((a,b)=>b.predictedPx>a.predictedPx?b:a)
  block('peak-shift',[
    'Eski tahminle en büyük ölçülebilen kayma '+number(replay.ms/1000)+' saniyede, '+number(replay.kmh,1)+
    ' km/sa hızda görüldü. Aynı anda şasiye bağlı TS kamerasında '+number(replay.tsPx,3)+
    ' px ve Rust kamerasında '+number(replay.rustPx,3)+' px kayma ölçtük.'
  ])
  const metal=read('ts-metal.json')
  block('instruments',[
    '[Metal TS](ts-metal.json) ve [Metal Rust](rust-metal.json) koşularının her biri '+metal.frames+
    ' kare sürdü. TS kaydında en yüksek hız '+number(metal.peakKmh)+' km/sa, en büyük simit açısı '+
    number(metal.maxSteeringDeg)+'°, ibrenin son fizik hızına göre en büyük açı farkı '+number(metal.needleErrorDeg,4)+'°.'
  ])
  const bundle=read('ts-package.json'),audio=read('audio.json')
  block('package',[
    '[TS](ts-package.json) ve [Rust](rust-package.json) projelerinde `main` aynı '+bundle.nodes+' düğümlü, '+
    number(bundle.bytes,0)+' baytlık belgeydi. İki hedefe de ana sahneyle birlikte [çarpışma sahnesini](../../impact/README.md) koyduk. '+
    bundle.assets+' varlık ve yan dosyalarla birlikte '+bundle.filesCompared+' kaynak dosyasını paketlerle karşılaştırdık.',
    '',
    '[Sesli sürüşte](regent.mp4) ilk '+audio.trimStartFrames+' kareden sonra '+audio.frames+' kare ve kanal başına '+
    number(audio.frames*audio.sampleRate/audio.fps,0)+' örnek alındı. [Kira karışımının](audio.json) tepe değeri TS’de '+
    number(audio.ts.peak,6)+', Rust’ta '+number(audio.rust.peak,6)+'. Diller arası örnek farkının kareli ortalama kökü '+rms(audio)+
    '. Metal sürüşünde '+metal.samples.length+' noktada TS ve Rust konum farkı 0 m.'
  ])
  finish()
}

export function circuitReadings(dir,{read},reviewed){
  const {block,finish}=sections(dir,reviewed)
  const {cars,files}=read('models.json')
  const models=[cars.kora,cars.coupe]
  const {validator,files:checked}=read('inspection.json')
  const total=key=>number(Object.values(checked).reduce((sum,m)=>sum+m[key],0),0)
  block('inventory',[
    '| [Kaynak geometri](models.json) | Kora 4×4 | Vela GT |',
    '|---|---:|---:|',
    ...[
      ['Araç başına model dosyası',m=>m.files],['Model örneği',m=>m.instances],
      ['İki noktaya bağlanan parça',m=>m.links],['Kurulu araçta üçgen',m=>number(m.triangles,0)],
      ['Tekil dosyaların toplamı',m=>number(m.bytes,0)+' bayt'],['Taranan teker durumu',m=>m.fit.poses],
      ['Nominal direksiyon sınırı',m=>'±'+m.fit.steeringDeg[1]+'°'],
      ['Düşey hareket aralığı',m=>m.fit.travelMetres.map(v=>(v>0?'+':'')+number(v*1000,0)).join(' … ')+' mm']
    ].map(([name,get])=>row([name,...models.map(get)])),'',
    'İki araç yarım aks modelini paylaşır. Toplam '+Object.keys(files).length+' farklı araç dosyası var. '+
    'Üçgen sayısı tekerlerin ve kolların tekrarını içerir. Bir kameranın kare başına çizdiği üçgen sayısı ayrıca ölçülmelidir.',
    '',
    '[Pist, çarpışma sahnesi ve araçlardaki '+Object.keys(checked).length+' GLB](inspection.json) toplam '+total('bytes')+
    ' bayt. Khronos glTF Validator '+validator+' hata, uyarı, bilgi veya ipucu üretmedi. Luma tüm dosyaları kabul etti. '+
    '[Ek denetim](../../scripts/vehicles/inspect.mjs) '+total('normals')+' normal haritalı bölümde '+
    total('frames')+' teğet çerçevesini ve kalınlık kullanan camın malzemesini sınadı.'
  ])
  const packet=read('ts-package.json'),check=packet.checks.metal,drive=read('ts-metal.json')
  const langs=['ts','rust']
  const tabs=langs.map(k=>read(k+'-web.json'))
  block('delivery',[
    '| Deney | TypeScript | Rust |','|---|---|---|',
    row(['Mac ve web',...langs.map(l=>link('Paket raporu',l+'-package.json'))]),
    row(['Metal, '+drive.frames+' kontrollü güncelleme',...langs.map(l=>[
      link('Sürüş',l+'-metal.json'),link('Vela',l+'-metal-coupe.png'),link('Kora',l+'-metal-jump.png')].join(' · '))]),
    row(['Chrome '+tabs[0].chrome.split('/')[1].split('.')[0]+', '+tabs[0].size.join(' × '),
      ...langs.map((l,i)=>[link(number(tabs[i].frames,0)+' kare',l+'-web.json'),
        link('Teker',l+'-web-wheel.png'),link('Uçuş',l+'-web-jump.png')].join(' · '))]),
    row(['Elle vites değiştirme',...langs.map((l,i)=>[link('Sıra',l+'-manual.json'),
      i?link('İkinci',l+'-manual-second.png'):link('Geri',l+'-manual-reverse.png')].join(' · '))]),'',
    'Paketlerdeki ana belge '+packet.nodes+' düğüm ve '+number(packet.bytes,0)+' bayt içeriyor. '+
    'Ayrı [çarpışma sahnesi](../impact/README.md) ve '+packet.assets+' varlık dâhil her dilde '+
    packet.filesCompared+' kaynak dosyası karşılaştırıldı. [AI02](ts-package.json) iki hedefte '+
    check.vehicleAssets+' araç dosyası ve '+check.vehicleParts+' araç parçası buldu.','',
    '**Sabit girişle Metal.** [Yerel deney](../../examples/vehicle_check.rs) JavaScriptCore oyunuyla Rust sürümünü ayrı çalıştırır. '+
    drive.samples.length+' konum örneğinin en büyük farkı 0 m. Vela '+number(drive.peakKmh[0])+', Kora '+
    number(drive.peakKmh[1])+' km/sa hız gördü. Kora '+number(drive.airSeconds)+' sn havada kaldı.'
  ])
  const mix=read('audio.json')
  block('mix',[
    '| 48 kHz stereo | TypeScript | Rust |','|---|---:|---:|',
    row(['[Çevrimdışı karışım](../../scripts/vehicles/mix.mjs), tepe',...langs.map(l=>number(mix[l].peak,6))]),
    row(['Aynı '+mix.frames+' karede ortalama güç, dBFS',...langs.map(l=>number(mix[l].rmsDb))]),
    row(['Web Audio, stereo farkı olan blok / tüm bloklar',
      ...tabs.map(({audio:a},i)=>link(pair([a.stereo,a.blocks]),langs[i]+'-web.json'))]),
    row(['Web Audio, tepe',...tabs.map(w=>number(w.audio.peak,4))]),'',
    'Sabit girdide sol ve sağ kanalların TS ve Rust arasındaki RMS farkı '+rms(mix)+'.'
  ])
  const lamps=[]
  for(const [key,car] of [['coupe','Vela'],['kora','Kora']])for(const web of [false,true]){
    const path=key+(web?'-web':'')+'-lamps'
    const [,brake,reverse]=read(path+'.json')
    lamps.push(row([link(car+' · '+(web?'WebGPU':'Metal'),path+'.json'),link(pair(brake.red),path+'-brake.png'),
      link(pair(reverse.white),path+'-reverse.png'),link('Fren + geri',path+'-both.png'),link('D1',path+'-reset.png')]))
  }
  block('lamps',['| İki örnek | Fren, kırmızı | Geri vites, beyaz | İkisi birlikte | Sıfırlama |','|---|---:|---:|---|---|',...lamps])
  const trials=['impact-live-1.json','impact-live-2.json']
  block('impact-live',[
    '| Parçalar ve hasar | Metal | WebGPU | Ham aralıklar |','|---|---:|---:|---|',
    ...trials.map((name,i)=>{
      const data=read(name)
      return row(['Koşu '+(i+1),...[data.metal,data.web].map(p=>number(p.updatesPerSecond)+' ('+number(p.p95Ms)+')'),link('Kayıt',name)])
    })])
  finish()
}
