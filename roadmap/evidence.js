// V2 ölçümleri çevrimdışı çalışır. İşlerin güncel durumu ayrı tutulur.
function showEvidence(id, panel) {
  const { stats, areas, totals, states } = globalThis.lumaV2
  const link = (parent, label, path) => {
    const a = add(parent, 'a', label)
    a.href = path
    return a
  }
  const fmt = (n,d=2) => n.toFixed(d).replace('.',',')
  panel.replaceChildren()
  const head = add(panel,'div','','heading')
  if (id === 'evidence') {
    add(head,'h2','60 FPS için hangi sahneler hazır?')
    const select = add(head,'select')
    select.setAttribute('aria-label','Kare süresi ölçütü')
    for (const [key,label] of [['p95','p95 · 100 kareden 95’i'],['mean','Ortalama süre'],['p99','p99 · 100 kareden 99’u']]) {
      select.add(new Option(label,key))
    }
    add(panel,'p','M3 Pro · Metal · 1080p · 3 tur × 180 kare · 15 Aralık 2026. Çizgi 16,67 ms bütçeyi gösterir. Kısa çubuk daha iyi.', 'hint')
    const plot = add(panel,'div','','plot')
    const result = add(panel,'p','','readout')
    result.setAttribute('aria-live','polite')
    const budget = 1000/60
    function draw() {
      const key = select.value
      const scale = Math.max(50,...stats.map(s => s.p99))
      plot.style.setProperty('--limit',budget*100/scale+'%')
      plot.replaceChildren()
      const col = add(plot,'div','','measure caption')
      for(const title of ['Sahne','Kare süresi','Süre','Ort. FPS','Bütçede']) add(col,'span',title)
      for(const s of stats.toSorted((a,b)=>a[key]-b[key])) {
        const row = add(plot,'div','','measure')
        add(row,'strong',s.name)
        const track = add(row,'div','','track')
        add(track,'div','',s[key]<=budget?'under':'over').style.width = (100*s[key]/scale)+'%'
        add(row,'span',fmt(s[key])+' ms')
        add(row,'span',fmt(s.fps,1))
        add(row,'span',s.within+' / 540')
      }
      result.textContent = stats.filter(s=>s[key]<=budget).length+' / '+stats.length+' sahne seçilen ölçüte göre bütçede. FPS sütunu her zaman ortalama sürenin karşılığıdır. Son sütun 16,67 ms içinde biten kareleri sayar.'
    }
    select.onchange=draw
    draw()
    add(panel,'p','Oyuncu her karede GPU’yu bekledi. Canlı ekran hızı, UE5 ve M1 bu deneyde ölçülmedi. Üstteki video daha önce kaydedildi.', 'hint')
  } else if (id === 'sample30') {
    add(head,'h2','Arşiv · UE5 ile ortak 30 iş')
    link(head,'Güncel karşılaştırmaya dön','#sample').className = 'ue-return'
    add(head,'strong',states.map((s,i)=>totals[i]+' '+s.toLocaleLowerCase('tr')).join(' · '))
    add(panel,'p','15 Aralık 2026 · Altı alandan seçtiğimiz işlerin her biri yalnız aşağıdaki kapsamı temsil eder. UE5 toplamına veya görsel kaliteye yüzde vermiyoruz. Satırdaki bağlantılar Luma kaydını ve Epic belgesini açar.', 'hint')
    for (const area of areas) {
      const section = add(panel,'details','','sample')
      const title = add(section,'summary',area.name)
      add(title,'small',area.rows.filter(r=>r.status===states[0]).length+' / '+area.rows.length+' hazır')
      section.open = area===areas[0]
      for (const r of area.rows) {
        const line = add(section,'div','','case')
        add(line,'strong',r.status,'mark '+['done','waiting','proposal'][states.indexOf(r.status)])
        add(line,'span',r.task)
        link(line,r.note,'../'+r.proof)
        link(line,'Epic ↗',r.url)
      }
    }
  } else {
    add(head,'h2','Bir ajan ilk denemede ne yapabiliyor?')
    add(head,'strong','3 oturum · 6 istek')
    add(panel,'p','Aynı ayrıntılı istemi, 63 satırlık ortak TS sözleşmesini ve boş dosyaları verdik. İlk yanıtları düzeltme yapılmadan kaydettik.','hint')
    for (const [i,title] of ['Küp, küre, zemin ve güneş','Otomobil ve kamera','Sabit zemine düşen küre','Aynı kutuyu zamanla döndürme','Kanat sesini klibe bağlama','Tıklanan parçayı boyama'].entries()) {
      const line=add(panel,'div','','pilot')
      add(line,'strong',title)
      add(line,'span',i===5?'0 / 3 · API eksik':'3 / 3 · Doğru paket','mark '+(i===5?'waiting':'done'))
    }
    add(panel,'p','Üç ajan da desteklenmeyen işlemi doğru açıkladı. Bu küçük deney tipleri ve komut verisini sınadı. İlk görüntüye kadar süre, insan deneyimi, MCP ve rakip araçlar ayrıca ölçülecek.', 'readout')
    const sources=add(panel,'div','','refs')
    link(sources,'Görevler','../output/v2/istem.txt')
    for (const i of [1,2,3]) link(sources,'Yanıt '+i,'../output/v2/pilot'+i+'.ts')
    link(sources,'Doğrulama','../scripts/pilot.test.mjs')
  }
  const links = add(panel,'div','','refs')
  link(links,'Teknik inceleme','V2.md')
  link(links,'Başlangıç ölçümleri','../output/v2/README.md')
  link(links,'Ham süreler','../output/v2/frames.tsv')
  link(links,'58 özellik','../output/capabilities/index.html')
}
