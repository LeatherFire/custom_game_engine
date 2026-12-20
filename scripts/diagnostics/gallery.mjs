// AI02-B · Sabit kanıtları çevrimdışı aç. Oyun betikleri veya varlıkları çalıştırılmaz.
import assert from 'node:assert/strict'
import {readFileSync, writeFileSync} from 'node:fs'

const check=process.argv[2]==='--check'
assert.equal(process.argv.length,check?3:2,'node scripts/diagnostics/gallery.mjs [--check]')
const directory=new URL('../../output/diagnostics/',import.meta.url)
const records={}
for (const platform of ['metal','web']) {
  records[platform]=Array.from({length:5},(_,i)=>{
    const entry=JSON.parse(readFileSync(new URL(platform+'/attempt-'+(i+1)+'.json',directory),'utf8'))
    assert(entry.schema===1 && entry.kind==='scene-diagnostic' && entry.platform===platform && entry.attempt.id===i+1)
    for(const frame of [entry.displayed,entry.lastGood]) {
      assert(/^frame-[1-5]\.png$/.test(frame.png))
      assert(readFileSync(new URL(platform+'/'+frame.png,directory)).length>0)
    }
    return entry
  })
}

// Bu işlev tarayıcıda çalışır. Dosya adı ve tüm hata metinlerini düz metin olarak ekle.
function gallery() {
  const get=id=>document.getElementById(id)
  const data=JSON.parse(get('records').textContent)
  const words=['İlk açılış','Eksik doku','Tür hatası','Betik hatası','Düzeltme']
  const detail=[
    'İki fener aynı modeli kullanıyor. Zemin ve bakır renkli küreyle birlikte dört nesne kaydedildi.',
    'İki fenerin ortak renk dokusu eksik. Kalan sahne çizildi ve bu deneme kendi karesini aldı.',
    'Kürenin boyutuna metin verildi. TypeScript derlemesi durdu. Yeni bir kare üretilmedi.',
    'Yeni betik ilk güncellemede hata verdi. Yükleme reddedildi ve önceki görüntü korundu.',
    'Doku geri geldi. İki fener tekrar çizildi. Kürenin yeni rengi düzeltilen sürümü işaretliyor.'
  ]
  const titles={ok:'Eksiksiz',partial:'Kısmi görüntü',error:'Reddedildi'}
  const labels={metal:'Metal',web:'WebGPU'}
  const steps=[...get('steps').children], platforms=[...get('platforms').children]
  const number=new Intl.NumberFormat('tr-TR',{maximumFractionDigits:3})
  function add(parent,tag,text,cls='') {
    const item=document.createElement(tag)
    item.className=cls
    item.textContent=text
    parent.append(item)
    return item
  }
  function pair(parent,label,value) {
    add(parent,'dt',label)
    add(parent,'dd',value)
  }
  function summary(parent,label,value) {
    pair(parent,label,value.slice(0,12))
    parent.lastChild.title=value
  }
  let index=0,platform='metal',shown
  function choose(p,i) {
    if(i<0 || i>=steps.length) return
    location.hash=p+'-'+(i+1)
    show()
  }
  steps.forEach((b,i)=>{
    b.onclick=()=>choose(platform,i)
    add(b,'span','0'+(i+1))
    add(b,'b',words[i])
  })
  for(const b of platforms) b.onclick=()=>choose(b.dataset.platform,index)
  get('previous').onclick=()=>choose(platform,index-1)
  get('next').onclick=()=>choose(platform,index+1)
  function show() {
    if(shown===location.hash) return
    shown=location.hash
    const match=/^#(metal|web)-([1-5])$/.exec(location.hash)
    platform=match?.[1]??'metal'
    index=match?Number(match[2])-1:0
    const list=data[platform], r=list[index], {attempt:a,displayed:f,lastGood:g,timings:t}=r
    const good=list.find(row=>row.attempt.frameId===g.id).attempt.id
    const model=f.inventory.models[0]
    steps.forEach((b,i)=>{
      b.className=list[i].attempt.status
      b.setAttribute('aria-current',i===index?'step':'false')
    })
    for(const b of platforms) b.setAttribute('aria-pressed',String(b.dataset.platform===platform))
    get('previous').disabled=index===0
    get('next').disabled=index===steps.length-1
    get('json').href=platform+'/attempt-'+a.id+'.json'
    get('png').href=platform+'/'+f.png
    get('image').src=get('png').href
    get('image').alt=labels[platform]+' · '+words[f.attempt-1]+' görüntüsü'
    get('origin').textContent=(r.stale?'Eski kare':'Yeni kare')+' · Deneme '+f.attempt+' · Adım '+f.steps
    get('origin').className=r.stale?'partial':''
    get('title').textContent=words[index]
    get('status').textContent=titles[a.status]
    get('status').className=a.status
    get('note').textContent=detail[index]
    const issues=get('issues')
    issues.replaceChildren()
    for(const issue of a.issues) {
      add(issues,'b',issue.code,a.status)
      add(issues,'code',issue.file?issue.file+' · Satır '+issue.line+' · Sütun '+issue.column:issue.path+' · '+issue.pointer)
      if(issue.nodeName) add(issues,'code',issue.nodeName+' · '+issue.materialName)
      add(issues,'p',issue.message)
      if(issue.advice) add(issues,'p',issue.advice,'dim')
    }
    const revisions=get('revisions')
    revisions.replaceChildren()
    summary(revisions,'Denenen kaynak',a.sourceSha256)
    summary(revisions,'Görüntünün kaynağı',f.sourceSha256)
    summary(revisions,'Sahne sürümü',f.revision)
    get('good').href='#'+platform+'-'+good
    get('thumb').src=platform+'/'+g.png
    get('goodTitle').textContent='Deneme '+good+' · '+words[good-1]
    get('frame').textContent=f.id
    const files=get('files')
    files.replaceChildren()
    pair(files,'Canlı nesne',f.inventory.objects.length)
    const sphere=f.inventory.objects.find(o=>o.kind==='sphere')
    pair(files,'Düşen kürenin yüksekliği',number.format(sphere.position[1])+' m')
    pair(files,'Model örnekleri',model.objectIds.map(n=>'#'+n).join(' · '))
    for(const file of model.inputs) {
      if(file.sha256) summary(files,file.path,file.sha256)
      else pair(files,file.path,'Eksik')
    }
    const times=get('times')
    times.replaceChildren()
    for(const [key,label] of Object.entries({compileMs:'Derleme',requestMs:'İstek',renderMs:'Çizim ve yükleme',inventoryMs:'Envanter',pngMs:'PNG kaydı',hashMs:'Özetler'}))
      pair(times,label,Number.isFinite(t[key])?number.format(t[key])+' ms':'—')
  }
  addEventListener('hashchange',show)
  show()
}

const html=`<!doctype html>
<html lang="tr"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self' file: data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<link rel="icon" href="data:,"><title>Luma · Sahne tanıları</title>
<style>
:root{color-scheme:dark;--bg:#0f171d;--card:#162229;--line:#32444d;--ink:#f3f6f8;--dim:#a5b9c2;--mint:#89e6d3;background:var(--bg);color:var(--ink);font:15px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;font-variant-numeric:tabular-nums}
*{box-sizing:border-box}body{width:min(92%,1200px);margin:auto}h1,h2,p,dl,dd,figure{margin:0}a{color:var(--mint);text-decoration:none}a:hover{text-decoration:underline}
button{font:inherit;color:inherit;cursor:pointer;border:1px solid var(--line);background:transparent;padding:8px 13px;border-radius:7px}
button:disabled{opacity:.35;cursor:default}button:enabled:hover,#good:hover{background:#23363e}button:focus-visible,a:focus-visible{outline:3px solid var(--mint);outline-offset:2px}
header,footer,.row,nav,figcaption,#good{display:flex;align-items:center;gap:14px;flex-wrap:wrap}header,footer,.row,figcaption{justify-content:space-between}
header,footer{padding:18px 0;color:var(--dim);font-size:14px}header{border-bottom:1px solid var(--line)}header strong{font-size:20px;color:var(--ink);letter-spacing:-.8px}
svg{color:var(--mint)}h1{font-size:clamp(26px,3vw,38px);letter-spacing:-.04em}h2{font-size:20px;letter-spacing:-.02em}
.intro{margin:24px 0 18px}#platforms{display:flex;padding:3px;border:1px solid var(--line);border-radius:9px}
#platforms button{border:0;padding:6px 16px;font-weight:600;font-size:14px}#platforms button[aria-pressed=true]{background:var(--mint);color:#10252a}
#steps{display:grid;grid-template-columns:repeat(5,1fr);gap:8px;margin-bottom:20px}#steps button{display:flex;align-items:center;gap:10px;padding:13px;color:var(--ink);text-align:left}
.ok{--state:var(--mint)}.partial{--state:#ffd088}.error{--state:#ffaca0}
#steps span,#status,#issues b,figcaption span{color:var(--state,var(--mint))}#steps span{font:600 14px ui-monospace,monospace}
#steps button[aria-current=step]{background:#20323a;border-color:var(--state);box-shadow:inset 0 -2px var(--state)}
main{display:grid;grid-template-columns:minmax(0,1.62fr) minmax(355px,1fr);gap:24px}main>*{min-width:0}#image{display:block;width:100%;aspect-ratio:3/2;border-radius:10px}
figcaption{font-size:14px;padding:12px 0}#frame,code,dd{font:13px/1.55 ui-monospace,Menlo,monospace;overflow-wrap:anywhere}#frame,.dim,dt{color:var(--dim)}
aside,.panel{background:var(--card);border:1px solid var(--line);padding:21px;border-radius:11px}aside{display:flex;flex-direction:column;gap:14px}
#status,#issues b{font-size:13px}#issues:empty{display:none}#issues{padding:0 0 0 14px;border-left:2px solid var(--line);overflow-wrap:anywhere;font-size:14px}
#issues code{display:block}#issues p{margin-top:6px}dl{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:7px 12px;font-size:14px}dd{text-align:right}
#revisions{padding-top:14px;border-top:1px solid var(--line)}#good{margin-top:auto;background:var(--bg);padding:10px;border-radius:8px}
#good img{width:78px;border-radius:4px}#good b{display:block;font-size:14px}#good span:last-child{margin-left:auto}
.panel h2{font-size:17px;margin-bottom:12px}.panel p{font-size:13px;margin-top:12px}.panel{align-self:start}footer{margin-top:22px;border-top:1px solid var(--line)}
@media(max-width:910px){main{grid-template-columns:1fr;gap:14px}#steps button{flex-direction:column;gap:4px;text-align:center;padding:8px 0;font-size:13px}#frame{font-size:11px}figure{margin-bottom:4px}}
@media(max-width:540px){#steps{gap:4px}#steps b{font-size:11px;line-height:1.2}#steps button{justify-content:start}header,footer,.row,nav,figcaption{gap:8px}aside,.panel{padding:15px}#good{gap:8px}#good img{width:60px}.intro{margin:14px 0}figcaption{font-size:13px}#steps{margin-bottom:12px}}
</style></head><body>
<header><nav><svg width="25" height="27" viewBox="0 0 26 28" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M13 1 25 8v12l-12 7-12-7V8Z M1 8l12 7 12-7M13 15v12M7 5l12 7v5"/></svg><strong>Luma</strong><span>AI02 · Sahne tanıları</span></nav><nav><a href="README.md">Deney raporu</a><a id="json">JSON kaydı ↗</a></nav></header>
<div class="row intro"><h1>Hangi sürümü görüyorum?</h1><div role="group" id="platforms" aria-label="Platform"><button data-platform="metal">Metal</button><button data-platform="web">WebGPU</button></div></div>
<nav id="steps" aria-label="Denemeler"><button></button><button></button><button></button><button></button><button></button></nav>
<main>
<figure><img id="image" alt=""><figcaption><span id="origin"></span><a id="png">PNG görüntüsü ↗</a></figcaption><div id="frame"></div></figure>
<aside aria-live="polite"><div class="row"><h2 id="title"></h2><b id="status"></b></div><p id="note"></p><div id="issues"></div><dl id="revisions"></dl>
<a id="good"><img id="thumb" alt=""><span><small class="dim">Son eksiksiz görüntü</small><b id="goodTitle"></b></span><span aria-hidden="true">↗</span></a></aside>
<section class="panel"><h2>Görüntüdeki sahnenin kaydı</h2><dl id="files"></dl><p class="dim">Yüklenemeyen modeller de nesne listesinde yer alır. Özetlerde SHA-256 değerinin ilk 12 karakteri gösterilir.</p></section>
<section class="panel"><h2>Denemenin süreleri</h2><dl id="times"></dl><p class="dim">İstek diğer işlemleri içerebilir. Süreler toplanmaz. Ölçülmeyen alanlar boş bırakıldı.</p></section>
</main>
<footer><span>AI02-B · Beş deneme, iki platform</span><nav><button id="previous">← Önceki</button><button id="next">Sonraki →</button></nav></footer>
<script id="records" type="application/json">${JSON.stringify(records).replaceAll('<','\\u003c')}</script>
<script>(${gallery.toString()})()</script></body></html>
`
const output=new URL('index.html',directory)
if(check) assert.equal(readFileSync(output,'utf8'),html,'Tanı galerisi güncel değil.')
else writeFileSync(output,html)
console.log('AI02-B · Çevrimdışı galeri '+(check?'doğrulandı.':'oluşturuldu.'))
