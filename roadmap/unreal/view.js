// Çevrimdışı araştırma görünümü. Filtreli bağlantılar dosyadan açıldığında da paylaşılabilir.
function showUnreal(panel, page, params) {
  const {version, date, revision, families, states, totals, index, sourceCount} = globalThis.lumaUnreal
  const topics = families.flatMap(f=>f.groups)
  const keys = Object.keys(states)
  const total = totals.reduce((a,b)=>a+b,0)
  const number = n=>n.toLocaleString('tr')
  const norm = s=>lower(s).normalize('NFD').replace(/\p{M}/gu,'').replace(/[^a-z0-9]+/g,' ').trim()
  const link = (parent, label, href) => {
    const a = add(parent,'a',label)
    a.href=href
    if (!href.startsWith('#')) { a.target='_blank'; a.rel='noopener' }
    return a
  }
  panel.replaceChildren()
  const root=add(panel,'div','','ue')
  const head=add(root,'div','','heading')
  add(head,'h2','Luma ve Unreal Engine '+version)
  const tabs=add(head,'div','','ue-tabs')
  for(const [id,label] of [['sample','İşler'],['epic','Epic dizini'],['sample30','Arşiv · 30']]){
    const a=link(tabs,label,'#'+id)
    if(page===id) a.setAttribute('aria-current','page')
  }
  const input=()=> {
    const box=add(root,'input')
    box.type='search'
    box.value=params.get('q')||''
    return box
  }
  function storeFilters(values) {
    const query=new URLSearchParams()
    for(const [k,v] of Object.entries(values)) if(v) query.set(k,v)
    history.replaceState(null,'','#'+page+(query.size?'?'+query:''))
  }
  function terms(value) {
    const words=norm(value).split(' ')
    return str=>words.every(w=>str.includes(w))
  }
  if (page==='epic') {
    // Adresleri ada göre birleştir, incelemede kullanılan özgün sürüm bağlantısını koru.
    const docs=new Map(index.map(slug=>[slug,{url:'https://dev.epicgames.com/documentation/unreal-engine/'+slug,ids:new Set()}]))
    for(const g of topics) for(const url of [g.source,...g.rows.map(r=>r[5]).filter(Boolean)]) {
      const slug=new URL(url).pathname.split('/unreal-engine/')[1]
      if(!docs.has(slug)) docs.set(slug,{url,ids:new Set()})
      docs.get(slug).ids.add(g.id)
    }
    add(root,'p',number(index.length)+' site haritası adresine katalog kaynakları eklendi. Adreslerden türetilmiş İngilizce adlarla ara. Başlık kodları belgeyi kullanan bölümleri açar. Listede eski sürümler de var. Belge sayısı özellik sayısını göstermez.','hint')
    const box=input()
    box.placeholder='İngilizce belge ara · shader, world partition, audio…'
    box.setAttribute('aria-label','Epic belgelerinde ara')
    const result=add(root,'p','','readout')
    result.setAttribute('role','status')
    const list=add(root,'div','','ue-index')
    const more=add(root,'button','Daha fazla göster')
    let matches=[],cursor=0
    function append() {
      const end=Math.min(cursor+36,matches.length)
      for(; cursor<end;cursor++){
        const [name,{url,ids}]=matches[cursor]
        const entry=add(list,'div')
        link(entry,name.replaceAll('-',' '),url)
        for(const id of ids) link(entry,id,'#sample?topic='+id)
      }
      more.hidden=cursor===matches.length
      result.textContent=number(matches.length)+' belge bulundu · '+number(cursor)+' gösteriliyor'
    }
    function lookup() {
      const test=terms(box.value)
      matches=[...docs.entries()].filter(([name])=>test(norm(name))).sort(([a],[b])=>a.localeCompare(b,'en'))
      list.replaceChildren()
      cursor=0
      append()
      storeFilters({q:box.value})
    }
    more.onclick=append
    box.oninput=lookup
    lookup()
    return
  }
  add(root,'p',date+' · Luma '+revision+' · '+topics.length+' başlık · '+sourceCount+' Epic kaynağı. Her satır belirli bir işi değerlendirir. Bu dağılım görsel kaliteyi veya Unreal’a yakınlığı ölçmez.','hint')
  const brief=add(root,'details','','ue-brief')
  add(brief,'summary','Neredeyiz?  ·  İki platformda çalışan çekirdek, açık kalan üretim araçları')
  add(brief,'p','Bu sürümde dört ürün hedefinin ikisi doğrulandı. Ortak TypeScript ve fener örneği çalışıyor. Eşleşmiş UE5 görüntüsü ile M1 MacBook ölçümü ertelendi.')
  add(brief,'p','Çam Geçidi, M3 Pro 1080p Quality · Metal 51,01 → 52,52 FPS ile H12-B’ye geçti. Chrome 51,86 → 51,24 FPS verdi, WebGPU’da H11 korundu. J05 öncesindeki bu deneyde iki hedefte de p95 yaklaşık 25 ms. 60 FPS için kare bütçesi 16,67 ms.')
  add(brief,'p','J05-B ile Kehribar bağımsız bir Rust oyun projesi olarak çalışıyor. Rust ve TypeScript aynı çiziciyi ayrı girişlerden kullanıyor. TypeScript sıcak yenileniyor, Rust değişiklikleri yeniden derleniyor. Editör ve ajan için ortak sahne kaydı hâlâ açık.')
  add(brief,'p','Q03-B’de Metal ve WebGPU’da 12 dış model denendi. 6 ilk kare beklendiği gibi, 2 modelde eksik özellik uyarısı, 2 dosyada açıklamalı hata var. Tilki ve kehribar uyarı olmadan açıldı ancak görüntüleri ek inceleme gerektiriyor. Sırada AI02, ardından J01 öneriliyor.')
  add(brief,'p','AI02-B geliştirme oturumundaki görüntüyü sahne envanteri ve son denemeyle eşliyor. Başarısız güncellemede eski kare işaretleniyor. MCP sunucusu henüz yok.')
  const links=add(brief,'div','','refs')
  link(links,'Sahne tanıları','../output/diagnostics/index.html')
  link(links,'12 dış model','../output/models/index.html')
  link(links,'Kaynak ve lisanslar','../output/models/sources.md')
  link(links,'Eğrelti otu deneyi','../output/models/wind.md')
  link(links,'H11 ölçümü','../output/reflection-cost/README.md')
  link(links,'H12-A','../output/reflection-coverage/README.md')
  link(links,'H12-B ölçümü','../output/reflection-contribution/README.md')
  link(links,'Rust oyun yolu','RUST-GAME.md')
  link(links,'Kehribar','../games/amber/src/lib.rs')
  link(links,'Dış örnekler','REFERENCES.md')
  for(const id of ['H12','Q03','AI02','J01','J05','UI03']) button(links,id,id)
  const overview=add(root,'div','','ue-families')
  const familyButtons=[]
  const pick=(item,label,value,fn)=>{
    const b=add(item,'button',label)
    b.type='button'
    b.value=value
    b.onclick=fn
    return b
  }
  let selected=families.find(f=>f.groups.some(g=>g.id===params.get('area')))
  let status=keys.includes(params.get('state'))?params.get('state'):''
  for(const f of families) {
    const rows=f.groups.flatMap(g=>g.rows)
    const b=pick(overview,f.title,f.groups[0].id,()=>{selected=selected===f?undefined:f; draw()})
    familyButtons.push(b)
    add(b,'strong',String(rows.length))
    const bar=add(b,'span','','ue-bar')
    bar.setAttribute('aria-hidden','true')
    const labels=keys.map(k=>{
      const n=rows.filter(r=>r[2]===k).length
      if(n) add(bar,'i','',k).style.flex=String(n)
      return states[k]+' '+n
    })
    b.title=labels.join(' · ')
    b.setAttribute('aria-label',f.title+' · '+b.title)
  }
  const filters=add(root,'div','','ue-filters')
  const box=input()
  if(params.has('topic')) box.value=params.get('topic')
  filters.append(box)
  box.placeholder='İş, başlık veya kod ara'
  box.setAttribute('aria-label','Karşılaştırmada ara')
  const buttons=[['','Tümü',total],...keys.map((k,i)=>[k,states[k],totals[i]])].map(([key,label,n])=>{
    const b=pick(filters,label+' '+n,key,()=>{status=status===key?'':key; draw()})
    b.className=key
    return b
  })
  const quick=add(root,'div','','ue-quick')
  add(quick,'span','Hızlı arama')
  for(const q of ['Nanite','Lumen','Gölge','LOD','MCP']) pick(quick,q,q,()=>{reset(q)})
  const clear=pick(quick,'Temizle','',()=>reset(''))
  function reset(q) {
    box.value=q
    selected=undefined
    status=''
    draw()
  }
  const readout=add(root,'div','','ue-result')
  const count=add(readout,'strong')
  count.setAttribute('role','status')
  link(readout,'Değerlendirme ve öncelikler','unreal/README.md')
  link(readout,'Tüm satırlar','unreal/catalog.md')
  const list=add(root,'div')
  function draw() {
    clear.hidden=!(selected||status||box.value)
    familyButtons.forEach((b,i)=>b.setAttribute('aria-pressed',String(families[i]===selected)))
    buttons.forEach(b=>b.setAttribute('aria-pressed',String(b.value===status)))
    list.replaceChildren()
    const test=terms(box.value)
    const code=box.value.trim().toUpperCase()
    const topic=topics.find(g=>g.id===code)
    let found=0, sections=0
    for(const g of selected?.groups||topics) {
      const rows=g.rows.filter(([n,title,key,note,,url])=>(!status||key===status) &&
        (topic ? topic===g : test(norm([g.id+n,g.title,title,note,(url||g.source).split('/').at(-1)].join(' ')))))
      if(!rows.length) continue
      found+=rows.length
      const group=add(list,'details','','ue-group')
      const summary=add(group,'summary')
      add(summary,'span',g.id)
      add(summary,'strong',g.title)
      add(summary,'small',rows.length+' iş')
      const body=add(group,'div')
      function expand() {
        if(body.childElementCount) return
        const lesson=add(body,'p',g.lesson+' ')
        link(lesson,'Epic ↗',g.source)
        for(const [n,title,key,note,file,url=g.source] of rows) {
          const line=add(body,'div','','ue-row')
          add(line,'small',g.id+n)
          add(line,'b',states[key],key)
          add(line,'strong',title)
          add(line,'span',note)
          const refs=add(line,'div')
          link(refs,'Luma','../'+file).title=file
          link(refs,'Epic ↗',url)
        }
      }
      group.ontoggle=()=>{if(group.open) expand()}
      if(sections++===0) {expand();group.open=true}
    }
    count.textContent=found ? found+' iş · '+sections+' başlık' : 'Eşleşme yok. Filtreleri temizlemeyi dene.'
    storeFilters({area:selected?.groups[0].id,state:status,q:box.value})
  }
  box.oninput=draw
  draw()
}
