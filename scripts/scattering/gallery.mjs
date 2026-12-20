// M06-C · Dosyadan açılabilen karşılaştırma. Sunucu veya dış betik gerektirmez.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync} from 'node:fs'
import {models} from '../models/corpus.mjs'
import {lights,samples} from './plates.mjs'

const root=new URL('../../output/scattering/',import.meta.url)
const read=name=>readFileSync(new URL(name,root))
const {runs,metrics}=JSON.parse(read('measurements.json'))
const names={plant:'Saksı bitkisi',orange:'Mandalina',thin:'İnce levha',wedge:'Kalınlık rampası',zero:'Sıfır geçirgenlik',plain:'Düz levha'}
const frames={}
assert.deepEqual(Object.keys(names).sort(),samples('after').sort())
for(const phase of ['before','after','scatter']) {
  for(const item of samples(phase)) for(const side of lights) for(const gpu of ['metal','web']) {
    const id=item+'-'+side, key=phase+'-'+id+'-'+gpu
    const png=read('frames/'+key+'.png')
    assert.equal(createHash('sha256').update(png).digest('hex'),runs[phase].rows[id].png[gpu],key)
    assert.equal(png.readUInt32BE(16),768)
    assert.equal(png.readUInt32BE(20),512)
    if(phase!=='before') {
      const {mae,peak}=metrics.versions[key]
      assert(Number.isFinite(mae) && Number.isInteger(peak))
      frames[key]=[mae,peak]
    }
  }
}
assert.equal(Object.keys(frames).length,32)
const sources=read('../models/sources.md').toString()
function credit(id) {
  const {name,author,provider,source,credit,licenseUrl,license}=models.find(m=>m.id===id)
  for(const value of [name,author,source,credit,licenseUrl]) assert(sources.includes(value),value)
  return `<p><strong>${name}</strong> · ${author} · <a href="${source}">${provider}</a> · <a href="${credit}">Hak kaydı</a> · <a href="${licenseUrl}">${license}</a></p>`
}

function gallery(frames) {
  const el=id=>document.getElementById(id)
  const model=el('model'), test=el('test'), split=el('split')
  function slide() {
    el('view').style.setProperty('--split',split.value+'%')
    split.setAttribute('aria-valuetext','Sol görüntü yüzde '+split.value)
  }
  function display() {
    const experiment=test.checked
    const suffix='-'+model.value+'-'+el('light').value+'-'+el('target').value
    const right=(experiment?'scatter':'after')+suffix
    const left=(experiment?'after':'before')+suffix
    const caption=model.selectedOptions[0].text+' · '+el('light').selectedOptions[0].text+' · '+el('target').selectedOptions[0].text
    function show(which,key,title) {
      const link=el(which+'Link'), image=el(which)
      link.href=image.src='frames/'+key+'.png'
      link.textContent=title+' ↗'
      image.alt=caption+' · '+title
    }
    show('left',left,experiment?'Dağıtım':'Önce')
    show('right',right,experiment?'Deney':'Sonra')
    const [mae,peak]=frames[right]
    el('mae').textContent=mae.toLocaleString('tr-TR',{maximumFractionDigits:4})
    el('peak').textContent=peak
    el('note').textContent=experiment
      ? model.value==='thin'?'Kontrol levhasının kalınlığı sıfır. Deney açıkken de görünümü korunmalı.':'Kalınlık soldan sağa 2 cm’den 40 cm’ye çıkar. Deneyde saçılma oranı 0,8 kabul edildi. Bu değer glTF’den gelmiyor.'
      : {plant:'Yapraklardaki renk ve ışık geçişini saksıyla karşılaştırın.',orange:'Mandalina kabuğundaki ışık geçişini önden ve arkadan inceleyin.',thin:'Soldan sağa üç geçirgenlik düzeyi. Alt sırada ışığın rengi de değişir.',wedge:'Kalınlık soldan sağa 2 cm’den 40 cm’ye çıkar. Işık her renk kanalında farklı miktarda sönümlenir.',zero:'Geçirgenlik sıfır. Haritaların varlığı görüntüyü değiştirmemeli.',plain:'Geçirgenlik uzantısı olmayan karşılaştırma yüzeyi.'}[model.value]
  }
  test.onchange=()=>{
    for(const option of model.options) option.disabled=test.checked && !['thin','wedge'].includes(option.value)
    if(test.checked) model.value='wedge'
    display()
  }
  for(const input of [model,el('light'),el('target')]) input.onchange=display
  split.oninput=slide
  slide()
  display()
}

const html=`<!doctype html>
<html lang="tr"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<link rel="icon" href="data:,"><title>Luma · Işık geçirgenliği</title>
<style>
*{box-sizing:border-box}
body{margin:0;background:#101417;color:#eef3f2;font:15px/1.5 system-ui,sans-serif;color-scheme:dark}
main{width:min(1096px,94%);margin:clamp(18px,5vh,60px) auto}
header,nav,.switch,dl{display:flex;justify-content:space-between;align-items:center;gap:10px}
header{border-bottom:1px solid #364141;padding-bottom:14px}
b{letter-spacing:.16em;font-size:13px;color:#8ae4cc}
h1{font-size:clamp(25px,4vw,38px);letter-spacing:-.04em;margin:18px 0}
section{display:grid;grid-template-columns:minmax(0,768px) 1fr;gap:26px}
figure,dd{margin:0}
#view{position:relative;aspect-ratio:3/2;overflow:hidden;border-radius:9px;background:#20292e;--split:50%}
img,#split{position:absolute;inset:0;width:100%;height:100%;margin:0}
#left{clip-path:inset(0 calc(100% - var(--split)) 0 0)}
#split{opacity:0;cursor:ew-resize}
#view:focus-within,select:focus-visible{outline:3px solid #8ae4cc;outline-offset:4px}
i{position:absolute;top:0;bottom:0;left:var(--split);width:2px;background:white;box-shadow:0 0 4px #0007;transform:translateX(-50%)}
i:after{content:'‹  ›';white-space:pre;position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);background:#121b20df;border:2px solid white;border-radius:50%;width:40px;text-align:center;font:600 20px/40px system-ui}
a{color:#8ae4cc;text-underline-offset:4px}
nav{margin:12px 0;font-size:14px}
span,p,footer,dt{color:#b4c2c6}
aside{min-width:260px}
label,select{display:block;width:100%}
select{background:#1e272d;color:inherit;border:1px solid #435056;padding:10px;margin:5px 0 14px;border-radius:6px;font:inherit}
.switch{justify-content:start;cursor:pointer}
#test{margin:0;width:18px;height:18px;accent-color:#8ae4cc}
dl{border-top:1px solid #364141;padding-top:14px;margin:16px 0 0}
dt,small,footer{font-size:13px}
dd{font-size:24px;font-variant-numeric:tabular-nums}
footer{border-top:1px solid #364141;margin-top:20px;padding-top:12px}
footer p{margin:6px 0}
@media(max-width:870px){main{max-width:768px}section{grid-template-columns:1fr;gap:12px}aside{display:grid;grid-template-columns:1fr 1fr;gap:0 12px}aside label{min-width:0}aside p,aside>div{grid-column:1/-1}nav span{font-size:12px;text-align:center}nav a{white-space:nowrap}}
</style>
<main>
<header><b>LUMA &nbsp; / &nbsp; M06-C</b><a href="measurements.json">Ölçümler ↗</a></header>
<h1>Işık geçirgenliği</h1>
<section>
<figure>
<div id="view">
<img id="right" alt=""><img id="left" alt=""><i aria-hidden="true"></i>
<input id="split" type="range" min="0" max="100" value="50" aria-label="Sol görüntünün payı" aria-describedby="hint">
</div>
<nav><a id="leftLink"></a><span id="hint">Sürükleyin veya ← → tuşlarını kullanın</span><a id="rightLink"></a></nav>
</figure>
<aside>
<label>Model<select id="model">${Object.entries(names).map(([id,title])=>`<option value="${id}">${title}</option>`).join('')}</select></label>
<label>Güneş<select id="light"><option value="back">Arkadan</option><option value="front">Önden</option></select></label>
<label>Hedef<select id="target"><option value="metal">Metal</option><option value="web">WebGPU</option></select></label>
<label class="switch"><input type="checkbox" id="test" autocomplete="off">Hacim deneyi</label>
<div aria-live="polite"><dl><div><dt>Ortalama fark</dt><dd id="mae"></dd></div><div><dt>En yüksek fark</dt><dd id="peak"></dd></div></dl>
<small>768 × 512 · Mutlak RGB farkı, 0–255</small></div>
<p id="note"></p>
</aside>
</section>
<footer>
<a href="../models/sources.md">Model kaynakları ve lisanslar</a> · Görüntüler Luma ile özgün modeller değiştirilmeden üretildi. Levhalar bu deney için oluşturuldu.
${credit('plant')}${credit('orange')}
</footer>
</main>
<script>(${gallery.toString()})(${JSON.stringify(frames)})</script>
</html>
`
const check=process.argv[2]==='--check'
assert.equal(process.argv.length,check?3:2)
if(check) assert.equal(read('index.html').toString(),html,'M06-C galerisi güncel değil')
else writeFileSync(new URL('index.html',root),html)
console.log('M06-C · 56 PNG ve iki modelin kaynak kaydı doğrulandı.')
