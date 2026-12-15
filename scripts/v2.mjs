// V2 başlangıç ölçümü. Süreler 3 × 180 ham örnekten, yüzdelikler en yakın üst sıradan.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync, statSync } from 'node:fs'
import { areas } from '../roadmap/v2-sample.mjs'

const dir = 'output/v2/'
const read = file => readFileSync(dir + file, 'utf8')
const meta = JSON.parse(read('run.json'))
const samples = read('frames.tsv').trimEnd().split('\n').slice(1).map(line => line.split('\t'))
const names = { main:'Küp ve küre', lantern:'Fener', car:'Otomobil', physics:'Fizik Atölyesi', valley:'Dağ Vadisi',
  lake:'Orman Gölü', flight:'Turna Göleti', river:'Orman Nehri', sea:'Ege Koyu', ocean:'Açık Okyanus' }
assert.deepEqual(meta.scenes, Object.keys(names))
assert.equal(samples.length, meta.scenes.length * 540)
const budget = 1000/60
const mean = values => values.reduce((a,b) => a+b, 0)/values.length
const stats = meta.scenes.map((scene, i) => {
  const records = samples.filter(r => r[2] === scene)
  assert.equal(records.length, 540)
  const times = records.map(([round, order, , frame, ns], j) => {
    const tour = Math.floor(j/180)
    assert.equal(+round, 1 + tour)
    assert.equal(+order, 1 + (i - 3 * tour + meta.scenes.length) % meta.scenes.length)
    assert.equal(+frame, j%180)
    assert.ok(Number.isSafeInteger(+ns) && ns > 0)
    return ns / 1e6
  })
  const avg = mean(times)
  const sorted = times.toSorted((a,b) => a-b)
  const p95 = sorted[Math.ceil(.95 * times.length)-1]
  return { scene, name:names[scene], mean:avg, fps:1000/avg, p95, p99:sorted[Math.ceil(.99*times.length)-1],
    within:times.filter(t => t <= budget).length, cut:Math.max(0, 100*(1-budget/p95)),
    tours:[0,180,360].map(n => mean(times.slice(n,n+180))) }
})
const rows = areas.flatMap(a => a.rows)
const states = ['Var','Kısmi','Eksik']
assert.equal(new Set(rows.map(r => r.task)).size, 30)
for (const area of areas) {
  assert.equal(area.rows.length, 5)
  for (const row of area.rows) {
    assert.ok(states.includes(row.status) && row.note && statSync(row.proof).isFile())
    assert.equal(new URL(row.url).hostname,'dev.epicgames.com')
  }
}
const totals = states.map(s => rows.filter(r => r.status === s).length)
const fmt = (n,d=2) => n.toFixed(d).replace('.',',')
const md = [
  '# V2 başlangıç ölçümleri · 15 Aralık 2026', '',
  '[Yol haritası](../../ROADMAP.md) · [Yorum ve deneyler](../../roadmap/V2.md) · [Etkileşimli görünüm](../../roadmap/index.html#evidence)', '',
  '## Performans', '',
  meta.chip+' · Metal · 1920 × 1080 · Quality · sürüm `'+meta.commit.slice(0,7)+'`. [Ortam ve SHA-256](run.json) · [5.400 kare](frames.tsv) · [Ölçüm kodu](../../scripts/mac/baseline.mjs).', '',
  'Her sahnede üç ayrı başlangıç, her turda 32 ısınma ve 180 ölçüm karesi var. Sahne sırası tur başına üç kaydırıldı. Turna kendi rotasını izler. Diğer sahnelerde kamera döner. Panel, GPU profili ve görüntü okuma kapalı. Her karede CPU, GPU bitişini bekledi. Bu, pencerede sunulan canlı FPS veya tam ses çıkışı testi değildir.', '',
  '| Sahne | Ort. ms | FPS eşdeğeri | p95 ms | p99 ms | Bütçede / 540 | Gereken p95 düşüşü | Üç tur ort. ms |',
  '|---|---:|---:|---:|---:|---:|---:|---|',
  ...stats.map(s => '| '+[s.name,fmt(s.mean),fmt(s.fps,1),fmt(s.p95),fmt(s.p99),s.within,s.cut ? '%'+fmt(s.cut,1) : '—',s.tours.map(n => fmt(n)).join(' / ')].join(' | ')+' |'), '',
  'FPS eşdeğeri 1000 / ortalama ms. p95, 540 sıralı sürenin 513’üncüsüdür. Bütçe tam 1000/60 ms. Ortalama süreyle '+stats.filter(s=>s.mean<=budget).length+' sahne, p95 ile '+stats.filter(s=>s.p95<=budget).length+' sahne bütçede. Gereken düşüş, p95 süresinin bütçeyi aşan kısmının kendi süresine oranı. Bu ölçümler UE5 hızını veya M1 performansını göstermez.', '',
  'Yerel release oyuncusunu ve oyun paketini hazırladıktan sonra yeni dizine `node scripts/mac/baseline.mjs .tools/yeni-tur` ile tekrar ölç. Aynı sette olayları, ısınmayı ve kamerayı koru. Süre karşılaştırması için sürümü ve güç durumunu birlikte kaydet.', '',
  '## UE5 örneklemi', '',
  'Altı alanda eşit sayıda seçilmiş 30 sonuca bakıldı. Var '+totals[0]+', kısmi '+totals[1]+', eksik '+totals[2]+'. Var, o satırdaki dar sonucu gösterir. Kısmi, bileşen mevcut olsa da hedeflenen akışın bitmediğini belirtir. Eksik, incelenen sürümde doğrulanmış bir yol bulunamadığı anlamına gelir. Kısmiye puan verilmedi. Bu seçki Epic’in resmi puanlaması değildir. Satırların ekonomik değeri ve geliştirme maliyeti farklıdır.', '',
  'Epic bağlantıları karşılaştırılan işlevi tanımlar. UE5 çalıştırılmadı. Kapsam tüm UE5 platformları ve araçları için genel bir yüzde vermez. Üretim araçları, özel eklentiler ve içerik ekosisteminin yalnız küçük bir bölümü burada.', '',
]
for (const {name, rows} of areas) {
  md.push('### '+name, '', '| İş | Luma | Sınır ve dayanak | Karşılık |','|---|---|---|---|',
    ...rows.map(r => '| '+r.task+' | '+r.status+' | ['+r.note+'](../../'+r.proof+') | [Epic]('+r.url+') |'), '')
}
md.push('## Ajan pilotu','',
  '[Aynı görev tanımı](istem.txt) · [İlk yanıt 1](pilot1.ts) · [İlk yanıt 2](pilot2.ts) · [İlk yanıt 3](pilot3.ts) · [Paket doğrulaması](../../scripts/pilot.test.mjs)', '',
  'Üç temiz Codex oturumunda aynı model ailesi, aynı ayrıntılı istem ve aynı TS sözleşmesi kullanıldı. Derleme ve düzeltme hakkı olmadan ilk dosyalar alındı. Beş desteklenen görevde 15/15 cevap tip ve komut kontrolünü geçti. Alt parça boyama üç oturumda da çözülemedi. Üçü de sınırlamayı yorumda doğru bildirdi. Aynı görevlerin tekrarı 15 farklı görev sayılmaz. Görüntünün doğruluğu, süre, insan kullanımı, MCP ve diğer motorlarla hız farkı ölçülmedi.', '',
  'Denetimi tekrarlamak için `node --test scripts/pilot.test.mjs` çalıştır. Bu işlem saklanan çıktıları denetler. Yeni bir ajan deneyi için boş oturumlar gerekir.', '')
function emit(name, content) {
  if (process.argv.includes('--check')) {
    if (read(name) !== content) throw Error('V2 verisini yenilemek için npm run roadmap çalıştır. '+name)
  } else writeFileSync(dir+name, content)
}
emit('README.md', md.join('\n'))
emit('report.js', '// npm run roadmap ile üretilir.\nglobalThis.lumaV2 = '+JSON.stringify({ areas, stats, totals, states },null,2)+'\n')
console.log('V2 · '+samples.length+' kare · '+totals.map((n,i) => n+' '+states[i]).join(' / '))
