// Q03-B. Yerel dosyadan açılır. Metinler ve yollar modelden gelebileceği için
// rapor içeriği HTML'e çevrilmez. Dış bağlantıları yalnız kullanıcı açabilir.
import assert from 'node:assert/strict'
import { existsSync, readFileSync, writeFileSync } from 'node:fs'

const check = process.argv[2] === '--check'
assert.equal(process.argv.length, check ? 3 : 2, 'node scripts/models/gallery.mjs [--check]')
const dir = new URL('../../output/models/', import.meta.url)
const results = JSON.parse(readFileSync(new URL('results.json', dir), 'utf8'))
assert.equal(results.schema, 1)
const { rows } = results
assert(Array.isArray(rows) && rows.length, 'Model kaydı bulunamadı.')
assert.equal(new Set(rows.map(r => r.id)).size, rows.length, 'Yinelenen kayıt kimliği.')
for (const row of rows) {
  assert(typeof row.id === 'string' && /^[a-z0-9][a-z0-9_.-]*$/i.test(row.id), 'Geçersiz kayıt kimliği.')
  assert(['model','fixture','wind'].includes(row.kind) && ['clear','diagnosed','silent','unchecked'].includes(row.outcome), row.id)
  row.frames = {}
  for (const key of ['metal','web']) {
    const status = row[key]?.report?.status
    assert(['ok','warning','error'].includes(status), row.id+' · '+key)
    const path = 'frames/'+row.id+'-'+key+'.png'
    if (status !== 'error' && existsSync(new URL(path,dir))) row.frames[key] = path
    else assert(status === 'error' || row.kind === 'fixture', 'İlk kare eksik · '+path)
  }
}

// Bu işlev çıktı sayfasında çalışır. file:// üzerinden fetch gerekmez.
function gallery(rows) {
  const get = id => document.getElementById(id)
  function add(root, tag, text, css) {
    const node = document.createElement(tag)
    if (text != null) node.textContent = text
    if (css) node.className = css
    root.append(node)
    return node
  }
  function link(root, label, path, external=false) {
    // Bir modelin içindeki URI buradan bir dosya veya komut açamamalı.
    if (external && !(typeof path === 'string' && /^https?:\/\//i.test(path))) {
      if (label && label !== 'Kaynak') add(root,'span',label)
      return
    }
    const a = add(root,'a',label)
    a.href = path
    a.target = '_blank'
    a.rel = 'noopener noreferrer'
  }
  const outcomes = {clear:'Sorun gözlenmedi', diagnosed:'Tanı var', silent:'Uyarısız görsel risk', unchecked:'İncelenmedi'}
  const targets = {metal:'Metal',web:'WebGPU'}
  const status = {ok:'Açıldı',warning:'Uyarı',error:'Açılamadı'}
  const models = rows.filter(r=>r.kind==='model')
  const fmt = new Intl.NumberFormat('tr-TR',{maximumFractionDigits:2})
  const count = n => Number.isFinite(n) ? fmt.format(n) : '—'
  const size = n => !Number.isFinite(n) ? '—' : n<1024 ? count(n)+' B'
    : n<1048576 ? count(n/1024)+' KiB' : count(n/1048576)+' MiB'
  const series = a => Array.isArray(a) ? a.join(', ') || 'Yok' : '—'
  const list = get('list')
  const items = new Map()
  const groups = {model:'Dış modeller',wind:'Rüzgâr deneyi',fixture:'Hata denetimleri'}
  const ordered = []
  for (const [key,group] of Object.entries(groups)) {
    const set = rows.filter(r=>r.kind===key)
    if (!set.length) continue
    add(list,'h2',group+' ('+set.length+')')
    for (const row of set) {
      ordered.push(row)
      const button = add(list,'button')
      const thumb = row.frames.metal || row.frames.web
      if (thumb) {
        const image = add(button,'img')
        image.src = thumb
        image.alt = ''
      } else add(button,'span','∅','empty')
      const name = add(button,'span',row.name)
      add(name,'small',outcomes[row.outcome],row.outcome)
      items.set(row.id,button)
      button.onclick = () => open(row)
    }
  }
  get('counts').textContent = models.length+' dış modelde '+Object.keys(outcomes).map(k=>[k,models.filter(r=>r.outcome===k).length])
    .filter(([,n])=>n).map(([k,n])=>n+' '+({clear:'temiz sonuç',diagnosed:'tanı konan model',silent:'uyarısız görsel risk',unchecked:'bekleyen inceleme'})[k]).join(', ')+'.'
  function metrics(row) {
    const body = get('metrics')
    body.replaceChildren()
    const line = (title,read) => {
      const tr = add(body,'tr')
      add(tr,'th',title).scope = 'row'
      for (const k of Object.keys(targets)) {
        const x = row[k]
        add(tr,'td',read(x, x.report.gpu ?? {}, x.report.features ?? {}))
      }
    }
    line('Yükleyici',x=>status[x.report.status])
    line('İlk kare',x=>Number.isFinite(x.ms) && x.report.status!=='error' ? count(x.ms)+' ms' : '—')
    line('Üçgen',(_,g)=>count(g.triangles))
    line('Geometri',(_,g)=>size(g.geometryBytes))
    line('Dokular',(_,g)=>size(g.textureBytes))
    line('Rüzgâr',(_,g)=>g.wind===true?'Açık':g.wind===false||g.wind==='off'?'Kapalı':g.wind??'—')
    const spec = get('spec')
    spec.replaceChildren()
    const f = row.metal.report.features ?? row.web.report.features ?? {}
    const field = (key,value) => {
      add(spec,'dt',key)
      add(spec,'dd',value)
    }
    field('Alfa',series(f.alphaModes))
    field('UV kümeleri',series(f.uvSets))
    field('sRGB doku indisleri',series(f.srgbTextures))
    field('Doğrusal doku indisleri',series(f.linearTextures))
    field('Normal dokusu',count(f.normalMaps))
    field('Normalli parçalar',count(f.normalPrimitives))
    field('Ölçekli düğümler',count(f.scaledNodes))
    field('Aynalı düğümler',count(f.mirroredNodes))
    field('Sıkıştırma',series(f.compression))
    field('Zorunlu uzantılar',series(f.extensionsRequired))
    const v = row.validation
    if (Number.isFinite(v?.errors)) field('Khronos',count(v.errors)+' hata, '+count(v.warnings)+' uyarı')
    else field('Khronos','Ölçüm yok')
  }
  function diagnoses(row) {
    const container = get('issues')
    container.replaceChildren()
    const groups = new Map()
    for (const [key,target] of Object.entries(targets)) {
      for (const issue of row[key].report.issues ?? []) {
        const type = JSON.stringify(issue)
        if (!groups.has(type)) groups.set(type, {issue,platforms:new Set()})
        groups.get(type).platforms.add(target)
      }
    }
    if (!groups.size) {
      add(container,'p','Yükleyici bu dosyada sorun bildirmedi.','muted')
      return
    }
    for (const {issue:i,platforms} of groups.values()) {
      const box = add(container,'section',null,'issue '+(i.severity==='error'?'error':'warning'))
      add(box,'h3',(i.severity==='error'?'Hata':'Uyarı')+' · '+[...platforms].join(' ve '))
      add(box,'p',i.message)
      if (i.advice) add(box,'p',i.advice,'advice')
      const where = [i.code,i.pointer,i.usagePointer].filter(Boolean)
      if (i.node!=null) where.push('Düğüm '+i.node+' '+(i.nodeName||''))
      if (i.material!=null) where.push('Malzeme '+i.material+' '+(i.materialName||''))
      add(box,'code',where.filter(Boolean).join(' · '))
    }
  }
  const stage = get('stage'), rail = get('rail')
  const tabs = [...document.querySelectorAll('[data-view]')]
  let current, preferred = 'split'
  function view(option) {
    const frames = current.frames
    const both = frames.metal && frames.web
    const active = both ? option : frames.metal ? 'metal' : frames.web ? 'web' : 'none'
    stage.dataset.mode = active
    stage.hidden = active === 'none'
    get('views').hidden = !both
    for (const b of tabs) b.setAttribute('aria-pressed',String(b.dataset.view===active))
    rail.disabled = active !== 'split'
    const available = get('originals')
    available.replaceChildren()
    for (const [k,target] of Object.entries(targets)) {
      if (frames[k]) link(available,target+' PNG',frames[k])
      else add(available,'span',target+' karesi yok')
      if (current.kind==='wind' && frames[k]) link(available,target+' · 32. kare',frames[k].replace('.png','-31.png'))
    }
  }
  for (const tab of tabs) tab.onclick = () => view(preferred = tab.dataset.view)
  rail.oninput = () => {
    stage.style.setProperty('--cut',rail.value+'%')
    rail.setAttribute('aria-valuetext','Solda Metal yüzde '+rail.value+', sağda WebGPU yüzde '+(100-rail.value))
  }
  rail.oninput()
  function open(row,remember=true) {
    if (current===row) return
    current = row
    if (remember) {
      try { history.replaceState(null,'','#'+row.id) }
      catch { location.hash = row.id }
    }
    for (const [id,button] of items) button.setAttribute('aria-current', String(id===row.id))
    const selected = items.get(row.id)
    const pos = selected.getBoundingClientRect(), bounds = list.getBoundingClientRect()
    if (pos.top<bounds.top || pos.bottom>bounds.bottom) list.scrollTop += pos.top-bounds.top-(bounds.height-pos.height)/2
    if (pos.left<bounds.left || pos.right>bounds.right) list.scrollLeft += pos.left-bounds.left-(bounds.width-pos.width)/2
    get('name').textContent = row.name
    get('result').textContent = outcomes[row.outcome]
    get('result').className = row.outcome
    get('review').textContent = row.review || 'Görsel değerlendirme bekleniyor.'
    get('path').textContent = row.path
    get('sha').textContent = row.sha256 || '—'
    const credits = get('credits')
    credits.replaceChildren()
    if (row.author) add(credits,'span',row.author)
    link(credits,'Kaynak',row.source,true)
    if (row.license) link(credits,row.license,row.licenseUrl,true)
    for (const [key,label] of Object.entries(targets)) {
      const image = get(key)
      image.alt = row.name+' · '+label+' ilk kare'
      if (row.frames[key]) image.src = row.frames[key]
      else image.removeAttribute('src')
    }
    view(preferred)
    metrics(row)
    diagnoses(row)
  }
  const move = d => open(ordered[(ordered.indexOf(current)+d+ordered.length)%ordered.length])
  get('back').onclick = () => move(-1)
  get('forward').onclick = () => move(1)
  list.onkeydown = e => {
    if (!['ArrowRight','ArrowLeft','ArrowUp','ArrowDown'].includes(e.key)) return
    e.preventDefault()
    move(['ArrowRight','ArrowDown'].includes(e.key)?1:-1)
    items.get(current.id).focus({preventScroll:true})
  }
  const show = () => open(rows.find(r=>r.id===location.hash.slice(1))
    ?? models.find(r=>r.frames.metal && r.frames.web) ?? rows[0],false)
  addEventListener('hashchange',show)
  show()
}


// '<' dahil tüm etiket başlangıçlarını JS dizisinde kodla.
const data = JSON.stringify(rows).replaceAll('<','\\u003c')
const html = `<!doctype html>
<html lang="tr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="color-scheme" content="dark">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self' file: data:; script-src 'unsafe-inline'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<link rel="icon" href="data:,">
<title>Model incelemesi · Luma</title>
<style>
:root {
  --bg:#101a20; --panel:#1a2b34; --line:#334953; --ink:#f1f6f6; --dim:#acbfc7; --aqua:#88e0d0;
  color:var(--ink); background:var(--bg); font:15px/1.55 -apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;
  font-variant-numeric:tabular-nums; overflow-wrap:anywhere
}
* { box-sizing:border-box }
[hidden] { display:none!important }
body,figure,p,h1,h2,h3,dl,dd { margin:0 }
body { width:min(1460px,94%); margin:auto }
header,nav,footer,.brand,.bar,.flex,.controls,#originals,#credits { display:flex; gap:14px; align-items:center; flex-wrap:wrap }
header,.bar,footer { justify-content:space-between }
header,footer { padding:16px 0; color:var(--dim); font-size:13px }
header { border-bottom:1px solid var(--line) }
footer { margin-top:32px; border-top:1px solid var(--line) }
.brand { color:var(--ink); font-size:21px; font-weight:690; letter-spacing:-.04em; gap:8px }
.brand svg { color:var(--aqua) }
a { text-decoration:none; color:var(--aqua) }
a:hover { text-decoration:underline }
h1,h2,h3 { line-height:1.16 }
h1 { font-size:clamp(23px,2.4vw,34px); letter-spacing:-.035em; font-weight:630 }
h2 { font-size:17px; font-weight:580 }
h3 { font-size:14px; font-weight:600 }
button { font:inherit; color:inherit; padding:0; background:none; border:0; cursor:pointer }
button:hover { background:var(--panel) }
button:focus-visible,summary:focus-visible,a:focus-visible { outline:2px solid var(--aqua); outline-offset:1px }
small,code,summary,.muted,#originals,#credits { color:var(--dim); font-size:13px }
code { font-size:12px }
.silent,.error h3 { color:#ffad98 }
.clear { color:var(--aqua) }
.diagnosed,.warning h3 { color:#ffd194 }
.unchecked { color:var(--dim) }
.layout { display:grid; grid-template-columns:clamp(226px,21vw,288px) minmax(0,1fr); gap:clamp(18px,2.6vw,46px); margin-top:24px }
aside { align-self:start; position:sticky; top:12px; min-width:0 }
#list { overflow:auto; scrollbar-width:thin; scrollbar-color:var(--line) transparent; max-height:calc(100dvh - 128px); padding:3px 6px 3px 3px }
#list h2 { font-size:14px; margin:18px 7px 12px }
#list h2:first-child { margin-top:0 }
#list button { display:grid; width:100%; grid-template-columns:30% 1fr; align-items:center; text-align:left; padding:9px; gap:12px; font-size:14px; line-height:1.3; font-weight:540; border-radius:7px }
#list small { display:block; font-size:12px; font-weight:430; margin-top:4px }
#list img,.empty { width:100%; aspect-ratio:1.45; border-radius:4px; object-fit:cover; background:#0b1419 }
.empty { display:grid; place-items:center; color:var(--dim); font-size:20px }
#list button[aria-current=true] { background:#25444b; box-shadow:inset 3px 0 var(--aqua) }
article { min-width:0 }
.bar { margin-bottom:16px }
.flex { flex:1 1 200px; flex-wrap:nowrap; gap:10px }
.controls { background:#0a1319; padding:3px; gap:1px; border-radius:9px }
.controls button { padding:7px 12px; font-size:13px; border-radius:6px }
.controls [aria-pressed=true] { background:var(--aqua); color:#102329; font-weight:600 }
.arrows { display:flex }
.arrows button { padding:0 10px; font-size:25px; border-radius:6px }
#stage { --cut:50%; isolation:isolate; display:grid; place-items:center; position:relative; overflow:hidden; background:#071117; border-radius:8px }
#stage img { grid-area:1 / 1; width:100%; display:block }
#stage[data-mode=metal] :is(#web,.right), #stage[data-mode=web] :is(#metal,.left), #stage:not([data-mode=split]) :is(input,.line) { display:none }
#stage[data-mode=split] #metal { clip-path:inset(0 calc(100% - var(--cut)) 0 0) }
.tag { position:absolute; bottom:14px; font-size:13px; font-weight:600; background:rgb(7 17 23/.82); padding:4px 10px; border-radius:5px; pointer-events:none }
.left { left:14px }
.right { right:14px }
#rail { margin:0; position:absolute; inset:0; width:100%; height:100%; opacity:0; z-index:3; cursor:ew-resize; touch-action:pan-y }
.line { position:absolute; left:var(--cut); top:0; bottom:0; width:2px; background:white; box-shadow:0 0 3px #071117; pointer-events:none }
.line svg { position:absolute; top:50%; left:1px; transform:translate(-50%,-50%); background:#102329; border-radius:50%; border:2px solid white; padding:6px }
#rail:focus-visible + .line svg { outline:4px solid var(--aqua) }
#originals { margin:8px 0 22px; gap:14px; font-size:12px }
#originals a { color:inherit; text-decoration:underline; text-underline-offset:3px }
.details { display:grid; gap:clamp(20px,3vw,52px); grid-template-columns:minmax(0,1fr) minmax(295px,38%) }
#result { margin-bottom:9px }
#review { max-width:69ch }
#issues { margin-top:16px }
.issue { border-left:2px solid var(--line); padding:0 0 0 14px; font-size:14px; margin-top:18px }
.issue h3 { margin-bottom:6px }
.issue code { display:block; margin-top:7px }
.advice { color:#c4d3d9 }
table { width:100%; border-collapse:collapse; font-size:13px }
th,td { padding:6px 0 6px 6px; text-align:right; border-bottom:1px solid var(--line); font-weight:450 }
th:first-child { color:var(--dim); text-align:left; padding-left:0 }
thead th { padding-top:0; font-weight:600 }
details { margin-top:12px }
summary { padding:6px 0; cursor:pointer; color:var(--aqua) }
dl { margin-top:6px; display:grid; grid-template-columns:42% minmax(0,1fr); gap:6px; font-size:13px }
dt { color:var(--dim) }
dd { text-align:right }
.notes { padding-top:10px; font-size:12px; color:var(--dim) }
.source { margin-top:24px; border-top:1px solid var(--line); padding-top:14px }
#credits { margin-top:8px; gap:6px 16px }
@media(max-width:1000px) {
  .details { grid-template-columns:1fr }
  aside { position:static }
  .layout { display:block; margin-top:12px }
  #list { display:flex; gap:4px; scrollbar-width:thin; margin-bottom:14px; padding-right:3px; scroll-padding-inline:4px }
  #list h2,#list h2:first-child { margin:0; padding:0 6px; flex:0 0 86px; align-self:center; font-size:13px; color:var(--dim) }
  #list button { flex:0 0 180px; gap:8px; font-size:12px; padding:6px }
  #list button[aria-current=true] { box-shadow:inset 0 -2px var(--aqua) }
  #list small { font-size:11px }
  th,td { padding-block:8px }
}
@media(max-width:610px) {
  body { width:calc(100% - 28px) }
  .bar { gap:10px; margin-bottom:10px }
  .flex { flex-basis:100% }
  header { gap:6px; padding:10px 0 }
  header nav { width:100%; justify-content:space-between; gap:8px }
  .tag { font-size:11px; bottom:7px; padding:2px 6px }
  .left { left:7px }
  .right { right:7px }
  #views { width:100%; flex-wrap:nowrap }
  #views button { flex:1; min-height:36px; padding:6px }
  #originals { margin-bottom:15px }
}
</style>
</head>
<body>
<header>
  <nav aria-label="Proje"><a class="brand" href="../../roadmap/index.html">
    <svg viewBox="0 0 32 32" width="27" height="27" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M16 2 29 9.5V23L16 30 3 23V9.5ZM3 9.5 16 17l13-7.5M16 17v13"/><path d="M9 13v6l7 4 7-4v-6"/></svg>Luma</a>
    <span>Q03 · Model incelemesi</span>
  </nav>
  <nav aria-label="Deney"><a href="README.md">Yöntem</a><a href="sources.md">Model kaynakları</a><a href="results.json">JSON raporu</a></nav>
</header>
<noscript>Görüntü karşılaştırması için JavaScript’i açın veya JSON raporunu inceleyin.</noscript>
<main class="layout">
  <aside><div id="list" role="group" aria-label="Model seçimi"></div></aside>
  <article>
    <div class="bar">
      <div class="flex">
        <div class="arrows">
          <button id="back" aria-label="Önceki kayıt">‹</button>
          <button id="forward" aria-label="Sonraki kayıt">›</button>
        </div>
        <h1 id="name" aria-live="polite"></h1>
      </div>
      <div class="controls" id="views" role="group" aria-label="İlk kare görünümü">
        <button data-view="metal">Metal</button>
        <button data-view="split">Karşılaştır</button>
        <button data-view="web">WebGPU</button>
      </div>
    </div>
    <figure>
      <div id="stage" hidden>
        <img id="web" alt=""><img id="metal" alt="">
        <span class="tag left">Metal</span><span class="tag right">WebGPU</span>
        <input id="rail" type="range" min="0" max="100" value="50" aria-label="İki ilk kareyi karşılaştırmak için ayırıcıyı sürükle">
        <span class="line"><svg width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2.3" aria-hidden="true"><path d="m8 6-6 6 6 6m8-12 6 6-6 6"/></svg></span>
      </div>
      <figcaption id="originals"></figcaption>
    </figure>
    <div class="details">
      <section>
        <h2 id="result"></h2>
        <p id="review"></p>
        <div id="issues"></div>
      </section>
      <section>
        <table aria-label="Platform ölçümleri">
          <thead><tr><th scope="col">Ölçüm</th><th scope="col">Metal</th><th scope="col">WebGPU</th></tr></thead>
          <tbody id="metrics"></tbody>
        </table>
        <p class="notes">Süre ilk görünür kareye aittir. Canlı oyun hızı ayrıca ölçülür.</p>
        <details><summary>glTF özellikleri ve doğrulama</summary><dl id="spec"></dl></details>
      </section>
    </div>
    <section class="source">
      <code id="path"></code>
      <div id="credits"></div>
      <details><summary>Dosya özeti · SHA-256</summary><code id="sha"></code></details>
    </section>
  </article>
</main>
<footer><span id="counts"></span><a href="wind.md">Rüzgâr ve dosya adı deneyi</a></footer>
<script>
(${gallery.toString()})(${data})
</script>
</body>
</html>
`

const output = new URL('index.html',dir)
if (check) assert.equal(readFileSync(output,'utf8')===html,true,'Model galerisi güncel değil. node scripts/models/gallery.mjs çalıştırın.')
else writeFileSync(output,html)
console.log('Q03 · '+rows.length+' kayıtlı galeri '+(check?'doğrulandı.':'oluşturuldu.'))
