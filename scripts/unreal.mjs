// Belge dizini ve incelenen kullanıcı işleri farklı evrenler. Hiçbiri plan durumu üretmez.
import { readFileSync, statSync, writeFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
import { fileURLToPath } from 'node:url'
import { resolve } from 'node:path'
import graphics from '../roadmap/unreal/graphics.mjs'
import world from '../roadmap/unreal/world.mjs'
import game from '../roadmap/unreal/game.mjs'
import production from '../roadmap/unreal/production.mjs'

const root = fileURLToPath(new URL('../', import.meta.url))
const dir = resolve(root, 'roadmap/unreal')
const meta = { date:'2026-12-28', revision:'76b6f54 + UI07 + R03', version:'5.9' }
const states = {var:'Var', kismi:'Kısmi', eksik:'Eksik', belirsiz:'Belirsiz'}
const families = [
  {title:'Grafik ve film', groups:graphics},
  {title:'Dünya ve editör', groups:world},
  {title:'Oyun ve ses', groups:game},
  {title:'Üretim ve araçlar', groups:production},
]
const ids = new Set(), titles = new Set(), sources = new Set()
const index = readFileSync(resolve(dir,'epic.txt'),'utf8').trim().split('\n')
assert.deepEqual(index,[...new Set(index)].sort())
assert(index.length && index.every(s=>/^[\w.-]+$/.test(s)), 'Epic dizininde geçersiz yol')
function count(rows) {
  return Object.keys(states).map(key=>rows.filter(row=>row[2]===key).length)
}
function checkUrl(url) {
  assert.match(url,/^https:\/\/dev\.epicgames\.com\/documentation\/(?:en-us\/)?unreal-engine\/[^\s]+$/i)
  const { pathname, searchParams } = new URL(url)
  // Dil ve sayfa içi bağlantılar kaynak sayısını artırmaz. Sürüm farkı korunur.
  sources.add(pathname.split('/unreal-engine/')[1]+'@'+(searchParams.get('application_version')||''))
}
const summary = [], details = []
for (const {title, groups} of families) {
  details.push('## '+title,'')
  const rows = groups.flatMap(g=>g.rows)
  summary.push('| '+[title,groups.length,...count(rows),rows.length].join(' | ')+' |')
  for (const g of groups) {
    assert.match(g.id,/^[A-Z]+$/)
    assert(g.rows.length && g.lesson && g.title && !ids.has(g.id),g.id)
    ids.add(g.id)
    checkUrl(g.source)
    details.push('### '+g.id+' · '+g.title,'',g.lesson+' [Epic ↗]('+g.source+')','',
      '| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |','|---|---|---|---|---|')
    for(const row of g.rows) {
      const [n,task,status,note,proof,url=g.source] = row
      const id = g.id+n
      assert.match(n,/^\d{2}$/)
      assert(row.length>=5 && row.length<=6 && row.every(s=>typeof s==='string' && s.trim() && !/[\n|]/.test(s)), id)
      assert(!ids.has(id) && !titles.has(task) && Object.hasOwn(states,status),id+' · '+task)
      ids.add(id)
      titles.add(task)
      checkUrl(url)
      assert(!proof.includes('..') && !/[\s?#]/.test(proof) && resolve(root,proof).startsWith(root) &&
        statSync(resolve(root,proof)).isFile(),id+' · '+proof)
      details.push('| '+[id, task, states[status], note,'[Luma](../../'+proof+') · [Epic]('+url+')'].join(' | ')+' |')
    }
    details.push('')
  }
}
const groups = families.flatMap(f=>f.groups)
const rows = groups.flatMap(g=>g.rows)
const totals = count(rows)
const line = groups.length+' başlık · '+rows.length+' iş · '+sources.size+' Epic kaynağı · '+index.length+' dizin adresi'
const catalog = [
  '# Luma ve Unreal Engine '+meta.version+' · '+meta.date,
  '','[Kısa değerlendirme ve öncelikler](README.md) · [Arama ve filtreler](../index.html#sample) · [Yol haritası](../../ROADMAP.md)','',
  line+' · Luma '+meta.revision,'',
  '| Alan | Başlık | '+Object.values(states).join(' | ')+' | Toplam |','|---|---:|---:|---:|---:|---:|---:|',
  ...summary,'| **Toplam** | '+[groups.length,...totals,rows.length].join(' | ')+' |','',
  'Var, dar kapsamda çalışan bir örnek veya kod yolu anlamına gelir. Kısmi, işin bir bölümünü karşılar. Eksik, incelenen arayüzde veya hatta destek bulamadığımızı gösterir. Belirsiz için kanıt yetersiz. Luma bağlantısı mevcut kanıta veya eksikliği incelediğimiz yere gider. Epic bağlantısı karşılaştırılan konuyu açar. Kabul deneylerine Luma’ya özgü koşullar da ekledik. Tüm satırlar iki motorda çalıştırılmış testler değildir.','',
  'Bu dağılım, UE kapsamını, görsel benzerliği veya kalan emeği yüzde olarak ölçmez. [Belge dizini](epic.txt) ayrı, eksik ve kimi kaynaklarla örtüşen bir arama listesidir. Sayıları toplamayın.','',
  ...details,
].join('\n')
const data = { ...meta, states, families, totals, index, sourceCount:sources.size }
// Kısa değerlendirmede de aynı satırlardan türeyen sayıları kullan.
const brief = readFileSync(resolve(dir,'README.md'),'utf8')
const pattern = /\[\d+ başlık ve \d+ iş\]\(catalog\.md\) içinde \*\*[^*]+\*\*/
assert.match(brief,pattern)
const counts = totals.map((n,i)=>n+' '+Object.values(states)[i].toLocaleLowerCase('tr-TR')).join(', ')
const refreshed = brief.replace(pattern,'['+groups.length+' başlık ve '+rows.length+' iş](catalog.md) içinde **'+counts+'**')
for (const [name,content] of [
  ['README.md',refreshed],['catalog.md',catalog],['data.js','// npm run roadmap\nglobalThis.lumaUnreal = '+JSON.stringify(data,null,1)+'\n'],
]) {
  const file = resolve(dir,name)
  if (process.argv.includes('--check')) {
    assert(readFileSync(file,'utf8')===content, name+' güncel değil. npm run roadmap çalıştır.')
  } else writeFileSync(file,content)
}
console.log(line, totals.join(' / '))
