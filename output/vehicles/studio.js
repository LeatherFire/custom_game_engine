'use strict'
const $ = id => document.getElementById(id)
const all = selector => document.querySelectorAll(selector)
const vehicles={kora:'Kora 4×4',coupe:'Vela GT',regent:'Regent LX'}
const seatLink=()=>location.hash==='#regent-seat'
const gridLink=()=>location.hash==='#regent-grid'
const modelLink=()=>seatLink()||gridLink()?'regent':location.hash.slice(1)
let model=Object.hasOwn(vehicles,modelLink())?modelLink():'kora'
let mode=gridLink()?'circuit':'studio', index=0, test='brake', en=false, film='', second=false, fog=false
const sedan=()=>model==='regent'
const tr=(a,b)=>en?b:a
const fmt=(n,max=2)=>n.toLocaleString(en?'en-US':'tr-TR',{maximumFractionDigits:max})
const selected=(key,v)=>all('[data-'+key+']').forEach(b=>b.setAttribute('aria-pressed',b.dataset[key]===v))
const el=(name,text)=>{const e=document.createElement(name);e.textContent=text;return e}
function record(){
  const data=figures[model], truck=model==='kora'
  $('name').textContent=vehicles[model]
  $('class').textContent=truck?tr('Arazi yarış aracı','Off-road racer'):tr('Yol otomobili','Road coupe')
  if(sedan())$('class').textContent=tr('2001 · Dört kapılı sedan','2001 · Four-door sedan')
  document.querySelector('.bench').dataset.sedan=sedan()
  document.querySelector('[data-mode=detail]').hidden=!sedan()
  const clock=document.querySelector('[data-film=studio] time')
  clock.dateTime=sedan()?'PT36S':'PT32S'
  clock.textContent=sedan()?'0:36':'0:32'
  $('backend').hidden=mode!=='lamps' && !(sedan() && ['studio','detail','circuit'].includes(mode))
  document.querySelector('.bench').dataset.galleryMode=mode
  document.querySelector('[data-film=travel]').hidden=!truck || typeof travelData==='undefined'
  const facts=[
    [tr('Kütle','Mass'),fmt(data.mass)+' kg'],
    [tr('En yüksek tork','Peak torque'),fmt(data.torque)+' N·m'],
    [tr('Şanzıman','Transmission'),data.gears+tr(' ileri otomatik','-speed auto')],
    [tr('0–100 km/sa','0–100 km/h'),fmt(data.zero100,3)+' s']
  ]
  $('facts').replaceChildren(...facts.map(([k,v])=>{
    const r=el('div','')
    r.append(el('dt',k),el('dd',v))
    return r
  }))
}
function bodyShots(){
  const names={
    hero:tr('Yatay ızgara','Touring grille'),front:tr('Petek ızgara','Honeycomb grille'),
    side:tr('Sol profil','Left profile'),right:tr('Sağ profil','Right profile'),back:tr('Arka üç çeyrek','Rear quarter'),
    nose:tr('Ön','Front'),tail:tr('Arka','Rear'),rim:tr('Tel jant','Wire wheel'),lamps:tr('Far','Headlamp'),
    open:tr('Altı panel','Six panels'),bay:tr('Motor bölmesi','Engine bay'),luggage:tr('Bagaj','Trunk'),
    room:tr('Kabin','Cabin'),dial:tr('Gösterge tablosu','Cluster'),door:tr('Sürücü kapısı','Driver’s door'),
    plan:tr('Üstten kesit','Cutaway'),chassis:tr('Çıplak şasi','Rolling chassis')
  }
  if(mode==='editor')return [
    ['body',tr('Stüdyo','Studio')],['open',names.open],['bay',names.bay],['trunk',names.luggage],
    ['room',names.room],['plan',names.plan],['section-door',tr('Kesitte kapı','Open door in section')],
    ['chassis',names.chassis],['lamps',tr('Lambalar','Lamps')],['live-hood',tr('Sürücü · Kaput','Driver · Hood')],
    ['driver',tr('Sürüş','Driving')],['track',tr('Damalı alan','Checkerboard')]
  ].map(([key,label])=>['regent/editor-'+key,label,'Luma Editor'])
  if(mode==='circuit'){
    const air=fog?'fog':'clear'
    const origin='Metal · 2560 × 1440'
    const area=[
      ['regent/'+air+'-front',tr('Ön üç çeyrek','Front quarter'),origin,'air'],
      ['regent/'+air+'-profile',tr('Yan görünüm','Side view'),origin,'air']
    ]
    return area.concat([
      ['start',tr('Başlangıç','Grid')],['half',tr('Yarı açık kaput','Half-open hood')],['open',names.open],
      ['reverse',tr('Geri vites','Reverse')],['driver-r',tr('Kadran · R','Selector · R')],
      ['driver',tr('Kadran · D','Selector · D')],['turn',tr('Direksiyon','Steering')],['speed',tr('Hız ibresi','Speedometer')],
      ['side',names.side],['brake',tr('Fren','Braking')]
    ].map(([key,label])=>['regent/ts-'+(second?'web':'metal')+'-'+key,label,second?'WebGPU':'Metal']))
  }
  const angles=mode==='studio'?['hero','front','side','back','nose','right','tail','rim','lamps']:
    ['open','bay','room','dial','door','luggage','plan','chassis']
  return angles.map(key=>['regent/'+(second?'blender':'metal')+'-'+key,names[key],second?'Blender · Cycles':'Luma · Metal'])
}
function shots(){
  const truck=model==='kora'
  if(mode==='lamps'){
    const prefix=sedan()?'regent/':''
    return [
      ['off',tr('Park','Running lights')],['brake',tr('Fren','Brake')],['reverse',tr('Geri vites','Reverse')],
      ['both',tr('Geri ve fren','Reverse and brake')],['reset',tr('Sıfırlama','Reset')]
    ].map(([key,label])=>[prefix+model+(second?'-web':'')+'-lamps-'+key,label,
      (second?'WebGPU':'Metal')+tr(' · Soldaki araç',' · Left car')])
  }
  if(sedan())return bodyShots()
  if(mode==='editor')return [
    tr('Ön üç çeyrek','Front quarter'),tr('Arka üç çeyrek','Rear quarter'),tr('Profil','Profile'),
    tr('Üstten','Top'),tr('Jant','Rim'),truck?tr('Süspansiyon','Suspension'):tr('Poyra','Hub')
  ].map((label,i)=>['studio-'+model+'-'+i,label,'Luma Editor'])
    .concat(truck?[['studio-measure',tr('Bağlantıları ölç','Measure mounts'),'Luma Editor']]:[])
  if(mode==='circuit')return [
    ['circuit',tr('Başlangıç','Grid'),'Metal'],
    [truck?'kora-hood':'coupe-hood',tr('Kaput','Hood'),'Luma Editor'],
    [truck?'kora-rear-wheel':'coupe-exterior',truck?tr('Teker kamerası','Wheel camera'):tr('Dış çekim','Exterior'),'Luma Editor'],
    [truck?'flight':'ts-metal-coupe',truck?tr('Rampa','Jump'):tr('Düzlük','Straight'),'Metal'],
    [model+'-bend',tr('Viraj','Bend'),'Metal · 1600 × 900'],
    [truck?'rust-web-wheel':'ts-web-coupe',truck?tr('Teker kamerası','Wheel camera'):tr('Hızlanma','Acceleration'),'WebGPU'],
    ...(truck?[['wheel-measure',tr('Hareketli yay','Moving spring'),'Luma Editor']]:[]),
  ]
  return [
    ['hero',tr('Ön üç çeyrek','Front quarter')],['back',tr('Arka üç çeyrek','Rear quarter')],
    truck?['shock',tr('Arka süspansiyon','Rear suspension')]:['rim',tr('Jant ve fren','Wheel & brake')],
    truck?['lock',tr('Tam direksiyon','Full lock')]:['tail',tr('Kanat ve egzoz','Wing & exhaust')]
  ].map(([key,label])=>[model+'-'+key,label,'Metal · 2560 × 1440'])
}
function show(){
  const [path,label,origin,pair]=shots()[index]
  const air=pair==='air'
  const [a,b]=$('backend').children
  $('backend').setAttribute('aria-label',air?tr('Sahne sisi','Scene fog'):tr('Görüntü kaynağı','Capture source'))
  a.textContent=air?tr('Sis kapalı','Fog off'):'Luma · Metal'
  b.textContent=air?tr('Sis açık','Fog on'):mode==='circuit'||mode==='lamps'?'Luma · WebGPU':'Blender · Cycles'
  selected('second',String(air?fog:second))
  const text=vehicles[model]+' / '+label+(air?' / '+(fog?b:a).textContent:'')
  $('view').src=path+'.png'
  $('view').alt=text
  $('description').replaceChildren(document.createTextNode(label),el('small',origin))
  $('zoom').setAttribute('aria-label',tr('Büyüt · ','Enlarge · ')+text)
  selected('index',String(index))
  if($('viewer').open && !film){
    $('photo').src=$('view').src
    $('photo').alt=text
    $('caption').textContent=text
    $('source').href=$('view').src
  }
}
function draw(){
  // A second car may not have every detail view of the current one.
  index=Math.min(index,shots().length-1)
  selected('model',model)
  selected('mode',mode)
  record()
  $('shots').replaceChildren(...shots().map(([path,label],i)=>{
    const b=el('button',''),img=document.createElement('img')
    b.type='button'
    img.src=path+'.png'
    img.alt=label
    b.title=label
    b.dataset.index=i
    b.append(img)
    b.onclick=()=>{index=i;show()}
    return b
  }))
  show()
}
function move(step){
  const count=shots().length
  index=(index+step+count)%count
  show()
}
// Each encoded 30 Hz frame is one consecutive 120 Hz physics step.
// Use the decoder's media timestamp during playback. Do not extrapolate
// between samples or let a pending callback overwrite a manual seek.
let step=0, callback=null
const clampFrame=i=>Math.max(0, Math.min(travelData.samples.length-1,i))
const height=travel=>6+88*(travelData.max-travel)/(travelData.max-travelData.min)
function displayStep(i){
  step=clampFrame(i)
  const [speed,travel,length,load,touch,total]=travelData.samples[step]
  $('tick').value=(step+1)+' / '+travelData.samples.length
  $('cursor').value=step
  $('cursor').setAttribute('aria-valuetext',tr('Kare ','Frame ')+(step+1)+', '+travel+' mm')
  $('marker').style.left=100*step/(travelData.samples.length-1)+'%'
  $('marker').style.setProperty('--y',height(travel)+'%')
  $('speed').textContent=fmt(speed*.036,1)+tr(' km/sa',' km/h')
  $('displacement').textContent=(travel>0?'+':'')+travel+' mm'
  $('length').textContent=length+' mm'
  $('load').textContent=fmt(load)+' N'
  $('touch').textContent=total+' / 4'
  $('state').textContent=touch?tr('Yük taşıyor','Loaded'):tr('Yük yok','Unloaded')
  $('state').classList.toggle('air',!touch)
}
function stopTravel(){
  const v=$('clip')
  if(callback!==null){
    if(v.cancelVideoFrameCallback)v.cancelVideoFrameCallback(callback)
    else cancelAnimationFrame(callback)
    callback=null
  }
}
function seekTravel(i){
  const v=$('clip')
  v.pause()
  stopTravel()
  displayStep(i)
  // Seek inside the requested frame to avoid the previous sample on
  // browsers that round a fractional media time toward zero.
  v.currentTime=(step+.45)/travelData.playbackHz
}
function trackTravel(){
  const v=$('clip')
  if(film!=='travel'||v.paused||callback!==null)return
  const update=(_,meta)=>{
    callback=null
    if(film!=='travel'||v.paused)return
    if(!v.seeking){
      const f=meta ? Math.round(meta.mediaTime*travelData.playbackHz)
        : Math.floor(v.currentTime*travelData.playbackHz)
      if(f!==step)displayStep(f)
    }
    trackTravel()
  }
  callback=v.requestVideoFrameCallback?v.requestVideoFrameCallback(update):requestAnimationFrame(update)
}
$('clip').addEventListener('play',trackTravel)
$('clip').addEventListener('pause',stopTravel)
for(const event of ['seeked','ended']){
  $('clip').addEventListener(event,()=>{
    if(film!=='travel')return
    if(!$('clip').seeking)displayStep(Math.floor($('clip').currentTime*travelData.playbackHz))
    trackTravel()
  })
}
$('cursor').oninput=e=>seekTravel(+e.target.value)
all('[data-tick]').forEach(b=>b.onclick=()=>seekTravel(step+Number(b.dataset.tick)))
function startTravel(){
  const {samples,marks}=travelData
  $('cursor').max=samples.length-1
  $('cursor').setAttribute('aria-label',tr('Süspansiyon hareketi, kare seç','Suspension travel, select frame'))
  $('travel-label').textContent=tr('Sıkışma','Compression')
  $('mount-label').textContent=tr('Bağlantı arası','Mount span')
  $('load-label').textContent=tr('Teker yükü','Wheel load')
  $('touch-label').textContent=tr('Temas','Contact')
  $('load-label').title=tr('Sağ arka tekerin zemine dik yükü','Normal load on the right rear tyre')
  $('mount-label').title=tr('Amortisör bağlantılarının arası','Distance between shock mounts')
  $('touch-label').title=tr('Yük taşıyan teker sayısı','Number of loaded wheels')
  all('[data-tick]').forEach(b=>b.setAttribute('aria-label',+b.dataset.tick<0?
    tr('Önceki kare','Previous frame'):tr('Sonraki kare','Next frame')))
  const names=tr(['Tümsek','Kalkış','İniş'],['Bump','Liftoff','Landing'])
  for(const [i,key] of ['bump','launch','landing'].entries()){
    $(key).textContent=names[i]
    $(key).onclick=()=>seekTravel(marks[i])
  }
  $('zero').setAttribute('d','M0 '+height(0)+'H1000')
  $('curve').setAttribute('d',samples.map((s,i)=>
    (i?'L':'M')+(1000*i/(samples.length-1)).toFixed(2)+' '+height(s[1]).toFixed(2)).join(''))
  displayStep(0)
}

function openViewer(key){
  film=key
  const video=$('clip')
  $('travel').hidden=film!=='travel'
  video.hidden=!film
  $('photo').hidden=!!film
  all('#viewer [data-step]').forEach(b=>b.hidden=!!film)
  $('viewer').showModal()
  if(!film){show();return}
  video.src=sedan()?(film==='studio'?'regent/showcase.mp4':'regent/regent.mp4'):film+'.mp4'
  $('source').href=video.src
  $('caption').textContent=film==='travel'?tr('Kora · Sağ arka · ¼ hız','Kora · Right rear · ¼ speed'):(film==='studio'?tr('Stüdyo','Studio'):sedan()?tr('Damalı alan','Grid'):tr('Pist','Track'))+
    (film==='circuit'?tr(' · Metal, stereo sürüş sesi',' · Metal, stereo driving audio'):tr(' · Metal, sessiz',' · Metal, silent'))
  video.currentTime=film==='studio'&&model==='coupe'?16:0
  if(film==='travel')startTravel()
  video.play().catch(()=>{})
}
function chart(){
  selected('test',test)
  const [message,series,unit,note]={
    brake:[
      tr('80 km/sa hızdan duruşa kadar kat edilen mesafe. İki koşuda da ABS açık.','Distance to rest from 80 km/h. ABS is on in both runs.'),
      [tr('Kuru','Dry'),tr('Az tutuş','Low grip')],' m',
      tr('Aynı düzlükte zemin tutuşu 1 ve 0,41. Durma eşiği 0,04 m/s.','Surface grip is 1 or 0.41 on the same straight. Rest threshold is 0.04 m/s.')],
    corner:[
      tr('Yaklaşık 60 km/sa hızla viraja girişte gövdenin yön değişimi.','Change in vehicle heading entering the turn at about 60 km/h.'),
      [tr('Normal','Normal'),tr('El freni','Handbrake')],'°',
      tr('1,23 saniye boyunca yarım direksiyon. İkinci koşuda son 0,73 saniye el freni çekili.','Half steering input for 1.23 s. The second run applies the handbrake for the last 0.73 s.')],
    axle:[
      tr('Aracın sol tekerleri kaygan zemindeyken 2,27 saniyede ileri yönde aldığı yol.','Forward travel over 2.27 s with the left wheels on a slippery surface.'),
      [tr('Açık','Open'),tr('Sınırlı','Limited slip'),tr('Kilitli','Locked')],' m',
      tr('Gaz %80, çekiş kontrolü kapalı. Daha fazla ilerleme yana kaymayı da artırabiliyor.','80% throttle, traction control off. More forward travel can come with more lateral drift.')]
  }[test]
  $('test').textContent=message
  $('note').textContent=note
  const limit=Math.max(...Object.values(figures).flatMap(car=>car[test]))
  $('graph').replaceChildren(...Object.entries(vehicles).map(([car,name])=>{
    const row=el('div',''),g=el('div','')
    figures[car][test].forEach((v,i)=>{
      const bar=el('div',''),line=el('i','')
      bar.className='bar'
      line.style.flexBasis=(v/limit*100)+'%'
      line.style.flexShrink=0
      const track=el('div','')
      track.className='track'
      track.append(line)
      bar.append(el('span',series[i]),track,el('b',fmt(v)+unit))
      g.append(bar)
    })
    row.append(el('strong',name),g)
    return row
  }))
}
// The 32 images are samples at equal intervals. The underlying WebGPU
// frame deltas vary, including zero and 100 ms. No synthetic in-betweens.
function driver(){
  const panel=$('regent-seat')
  panel.hidden=!sedan()
  if(panel.hidden){panel.open=false;return}
  const {seat}=figures.regent, last=seat.length-1
  const cursor=$('seat-cursor')
  const peak=seat.reduce((k,s,i)=>s.kmh>seat[k].kmh?i:k,0)
  const worst=seat.reduce((k,s,i)=>s.predictedPx!==null && s.predictedPx>seat[k].predictedPx?i:k,0)
  const h=v=>110-100*v/seat[peak].kmh
  const path=seat.map(({ms,kmh},i)=>(i?'L':'M')+(ms*1000/seat[last].ms).toFixed(3)+' '+h(kmh).toFixed(3)).join('')
  $('driver-title').textContent=tr('Sürücü kamerası','Driver camera')
  $('driver-count').textContent='WebGPU · '+seat.length+tr(' örnek',' samples')+' · '+fmt(seat[last].ms/1000)+' s'
  $('pace-line').setAttribute('d',path)
  $('pace-area').setAttribute('d',path+'L1000 120L0 120Z')
  $('seat-note').textContent=tr(
    'Hız eğrisini sürükleyerek ibreyi izle. İlk çekimde oyun koltuğun yerini tahmin ediyor. Diğer ikisinde kamera şasiye bağlı. Sayılar direksiyon ambleminin ilk kareye göre kaymasını gösteriyor. İlkinde bazı anlarda koltuk görüşü kapatıyor. Üçü de aynı kare aralıklarını kullanıyor.',
    'Drag across the speed trace to follow the needle. The first run predicts the seat position. The other two mount the camera on the chassis. Each number shows how far the steering wheel badge has moved from its starting point. The seat sometimes blocks the first view. All three runs use the same frame intervals.')
  const labels={predicted:tr('TS · Önce','TS · Before'),ts:tr('TS · Şasi','TS · Fixed'),rust:tr('Rust · Şasi','Rust · Fixed')}
  for(const [id,label] of Object.entries(labels))$(id+'-name').textContent=label
  cursor.max=last
  cursor.setAttribute('aria-label',tr('Sürücü kamerası örneğini seç','Select driver camera sample'))
  function seek(i){
    cursor.value=i
    const sample=seat[i]
    const shifts=[]
    for(const [lang,name] of Object.entries(labels)){
      const img=$(lang+'-dial')
      if(!img.src)img.src=img.parentElement.href
      img.style.left=-(i%8)*100+'%'
      img.style.top=-Math.floor(i/8)*100+'%'
      img.alt=name+tr(' · Tüm gösterge görüntülerini aç',' · Open all cluster captures')
      const px=sample[lang+'Px']
      const shift=px===null?tr('Görünmüyor','Obscured'):fmt(px,3)+' px'
      $(lang+'-shift').textContent=shift
      shifts.push(name+' '+shift)
    }
    const at=fmt(sample.ms/1000)+' s'
    const speed=fmt(sample.kmh,1)+tr(' km/sa',' km/h')
    const state=tr(sample.gear+'. vites','Gear '+sample.gear)+(sample.abs?' · ABS':'')
    $('seat-speed').textContent=speed
    $('drive-state').textContent=state
    $('drive-state').classList.toggle('braking',sample.abs)
    $('instant').value=at+'  ·  '+(i+1)+' / '+seat.length
    $('pace-marker').style.left=sample.ms*100/seat[last].ms+'%'
    $('pace-marker').style.setProperty('--dot',h(sample.kmh)/1.2+'%')
    cursor.setAttribute('aria-valuetext',[at,speed,state,...shifts].join(', '))
  }
  cursor.oninput=()=>seek(+cursor.value)
  for(const [id,name,i] of [['at-rest',tr('Başlangıç','Start'),0],['most-shift',tr('En büyük kayma','Most drift'),worst],['top-speed',tr('En hızlı an','Peak speed'),peak],['abs',tr('ABS devrede','ABS active'),seat.findIndex(s=>s.abs)]]){
    $(id).textContent=name
    $(id).onclick=()=>seek(i)
  }
  seek(+cursor.value)
}
function openSeat(){
  if(!seatLink())return
  $('regent-seat').open=true
  $('regent-seat').scrollIntoView({block:'start'})
}
function labels(){
  document.documentElement.lang=en?'en':'tr'
  $('language').textContent=en?'Türkçe':'English'
  $('language').lang=en?'tr':'en'
  $('language').title=tr('English version','Türkçe sürüm')
  $('title').textContent=sedan()?tr('Araç Atölyesi','Vehicle Studio'):tr('Sürüş Pisti','Circuit')
  document.title='Luma · '+$('title').textContent
  for(const [key,t,e] of [['models','Araç','Vehicle'],['shots','Görüntüler','Captures'],['modes','Görünüm','Views'],['tests','Deney','Tests'],['viewer','Tam ekran','Full view']])$(key).setAttribute('aria-label',tr(t,e))
  for(const [key,t,e] of [['close','Kapat','Close'],['source','Dosyayı aç','Open file']]){
    $(key).title=tr(t,e)
    $(key).setAttribute('aria-label',tr(t,e))
  }
  const names=tr(['Model','Kesit','Editör','Lambalar','Pist','Fren mesafesi','Viraj','Diferansiyel'],
    ['Model','Section','Editor','Lamps','Track','Braking','Cornering','Differential'])
  if(sedan())names[4]=tr('Alan','Grid')
  all('#modes button,#tests button').forEach((b,i)=>b.textContent=names[i])
  all('[data-step]').forEach(b=>b.setAttribute('aria-label',+b.dataset.step>0?tr('Sonraki','Next'):tr('Önceki','Previous')))
  const reels=tr(['Stüdyo filmi','Pist filmi','Süspansiyon · ¼ hız'],['Studio film','Track film','Suspension · ¼ speed'])
  if(sedan())reels[1]=tr('Sürüş filmi','Driving film')
  all('[data-film] span').forEach((s,i)=>s.textContent=reels[i])
  $('report').textContent=tr('Sürüş ölçümleri','Driving tests')
  $('guide').textContent=tr('Direksiyona geç','Take the wheel')
  const instructions=sedan()?tr([
    'Luma Editor’da Yeni proje menüsünden Regent LX’i seç. Sahneyi düzenle ile main’i aç.',
    'Araç seçiliyken Stüdyo’da kaput, bagaj ve dört kapıyı aç. Kesit ve Çıplak şasi ile iç yapıyı incele.',
    'Durdur ile damalı alana dön. Oynat ile sür. Her dama 2 × 2 m. Gösterge mil/saat, oyun ekranı km/sa kullanır.'
  ],[
    'In Luma Editor create a Regent LX project. Choose Edit scene and open main.',
    'Select the car, open Studio and try the six hinges. Use Section and Rolling chassis to see underneath.',
    'Choose Stop to return to the grid, then Play. Each square is 2 × 2 m. The analog dial reads mph and the HUD reads km/h.'
  ]):tr([
    'Luma Editor’da Yeni proje menüsünden Sürüş Pisti’ni seç.',
    'Sahneyi düzenle / main ile aç. Bir araç seçip Stüdyo’da yakından incele.',
    'Piste dönmek için Durdur’a bas. Oynat ile başla. W gaz, A ve D direksiyon, sol ok fren.'
  ],[
    'Choose New project and Luma Circuit in Luma Editor.',
    'Choose Edit scene / main. Select a car and open Studio for a closer look.',
    'Press Stop to return to the track, then Play. W accelerates, A and D steer. Left arrow brakes.'
  ])
  $('steps').replaceChildren(...instructions.map(t=>el('li',t)))
  $('manual').textContent=tr('Sürüş ve modelleme kılavuzu','Driving and modeling guide (Turkish)')
  $('data').href=sedan()?'regent/physics.json':'physics.json'
  $('data').textContent=sedan()?tr('Regent · 16 koşunun verileri','Regent · Data from 16 runs'):
    tr('Kora ve Vela · 32 koşunun verileri','Kora & Vela · Data from 32 runs')
  $('credit').textContent=tr('Luma’nın Metal ve WebGPU çıktıları. Blender çekimleri ayrıca işaretlidir. 120 Hz fizik. Filmler kare kare kaydedildi.','Luma captures on Metal and WebGPU. Blender studies are labeled separately. Physics at 120 Hz. Films recorded frame by frame.')
  draw()
  chart()
  driver()
}
function choose(id){
  if(!Object.hasOwn(vehicles,id))return
  if(id!==model && (id==='regent'||sedan())){index=0;mode='studio';second=false}
  model=id
  labels()
}
all('[data-model]').forEach(b=>b.onclick=()=>{
  choose(b.dataset.model)
  location.hash=model
})
window.addEventListener('hashchange',()=>{
  if($('viewer').open)$('viewer').close()
  const id=modelLink()||'kora'
  if(id!==model)choose(id)
  if(gridLink()){
    mode='circuit'; index=0; second=fog=false; draw()
    document.querySelector('.bench').scrollIntoView({block:'start'})
  }
  openSeat()
})
all('[data-second]').forEach(b=>b.onclick=()=>{
  const choice=b.dataset.second==='true'
  if(shots()[index][3]==='air')fog=choice
  else second=choice
  draw()
})
all('[data-mode]').forEach(b=>b.onclick=()=>{mode=b.dataset.mode;index=0;second=fog=false;draw()})
all('[data-test]').forEach(b=>b.onclick=()=>{test=b.dataset.test;chart()})
all('[data-step]').forEach(b=>b.onclick=()=>move(+b.dataset.step))
all('[data-film]').forEach(b=>b.onclick=()=>openViewer(b.dataset.film))
function browse(node,tap){
  // Keep vertical scroll and pinch to zoom in the browser.
  let start=null,swiped=false
  node.onpointerdown=e=>{
    swiped=false
    if(!e.isPrimary || e.button!==0){start=null;return}
    start=[e.clientX,e.clientY]
    node.setPointerCapture(e.pointerId)
  }
  node.onpointercancel=()=>{start=null}
  node.onpointerup=e=>{
    if(!start)return
    const dx=e.clientX-start[0],dy=e.clientY-start[1]
    start=null
    swiped=Math.abs(dx)>44 && Math.abs(dx)>Math.abs(dy)*1.35
    if(swiped)move(dx<0?1:-1)
  }
  node.onclick=e=>{if(!swiped||e.detail===0)tap()}
}
browse($('zoom'),()=>openViewer(''))
browse($('photo'),()=>$('viewer').close())
$('close').onclick=()=>$('viewer').close()
$('viewer').onclose=()=>{
  const v=$('clip')
  stopTravel()
  v.pause()
  v.removeAttribute('src')
  v.load()
  film=''
}
$('language').onclick=()=>{en=!en;labels()}
document.addEventListener('keydown',e=>{
  if(e.altKey||e.metaKey||e.ctrlKey)return
  if(film==='travel' && ['ArrowRight','ArrowLeft'].includes(e.key)){
    e.preventDefault()
    seekTravel(step+(e.key==='ArrowRight'?1:-1))
    return
  }
  if(film||e.target===$('seat-cursor'))return
  if(e.key==='ArrowRight'||e.key==='ArrowLeft'){
    e.preventDefault()
    move(e.key==='ArrowRight'?1:-1)
    if(document.activeElement?.dataset.index!==undefined)$('shots').children[index].focus()
  }
})
labels()
openSeat()
