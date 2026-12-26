// A single plan feeds the repository view, offline tree and chat handoff.
// No network calls. Run with --check to fail on stale or ungrounded records.
import { existsSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { basename, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { groups, goals, priority, mission, updated } from '../roadmap/plan.mjs'

const root = fileURLToPath(new URL('../', import.meta.url))
const scopes = { mvp: 'MVP', support: 'Destekleyici işler', future: 'MVP sonrası', v2: 'V2 araştırma ve geliştirme' }
const labels = { done: 'Tamamlandı', active: 'Sürüyor', decision: 'Onay bekliyor', next: 'Hazır', waiting: 'Ön koşul bekliyor', blocked: 'Dış kaynak bekliyor', deferred: 'Sonraya bırakıldı', proposal: 'Öneri' }
const tasks = groups.flatMap(g => g.items)
const index = new Map(tasks.map(t => [t.id, t]))
const get = id => {
  if (!index.has(id)) throw Error('Bilinmeyen iş ' + id)
  return index.get(id)
}
function requirePlan(ok, message) {
  if (!ok) throw Error(message)
}
const ids = [...groups, ...tasks].map(t => t.id)
requirePlan(new Set(ids).size === ids.length, 'Tekrarlanan kimlik')
requirePlan(new Set(priority).size === priority.length, 'Tekrarlanan öncelik')
for (const g of groups) {
  requirePlan(Object.hasOwn(scopes, g.scope) && g.items.length, 'Grubu kontrol et ' + g.id)
}
const finished = t => t.status === 'done'
const ready = t => (t.needs || []).every(id => finished(get(id)))
const state = t => ['next', 'decision'].includes(t.status) && !ready(t) ? 'waiting' : t.status
const checked = new Set()
const nextOnly = process.argv.includes('--next') && !process.argv.includes('--check')
const missing = new Set()
function validate(t, stack = []) {
  if (checked.has(t.id)) return
  requirePlan(!stack.includes(t.id), 'Döngü ' + [...stack, t.id].join(' → '))
  requirePlan(/^[A-Z]+[0-9]+$/.test(t.id) && t.check && t.title, 'Eksik kayıt ' + t.id)
  requirePlan(Object.hasOwn(labels, t.status) && t.status !== 'waiting', 'Geçersiz durum ' + t.id)
  for (const ref of t.needs || []) validate(get(ref), [...stack, t.id])
  if (finished(t) || t.status === 'active') requirePlan(ready(t), 'Eksik ön koşul ' + t.id)
  if (t.status === 'decision') requirePlan(t.files?.length, 'Karar belgesini ekle ' + t.id)
  if (t.origin) requirePlan(finished(t) && t.id !== t.origin && get(t.origin), 'Önceki karar bulunamadı ' + t.id)
  if (t.revisit) requirePlan(t.files?.length && t.needs?.length, 'Önceki kararı ve belgeyi ekle ' + t.id)
  if (finished(t)) requirePlan(t.files?.length, 'Kanıt ekle ' + t.id)
  for (const f of t.files || []) {
    const path = resolve(root, f)
    requirePlan(path.startsWith(resolve(root) + sep), 'Geçersiz kanıt ' + f)
    if (nextOnly && !existsSync(path)) missing.add(f)
    else requirePlan(existsSync(path) && statSync(path).isFile(), 'Geçersiz kanıt ' + f)
  }
  checked.add(t.id)
}
tasks.forEach(t => validate(t))
const completed = tasks.filter(finished).length
const criteria = goals.map(g => {
  requirePlan(g.needs.length > 0, 'Ölçüt için iş tanımla ' + g.title)
  const requirements = g.needs.map(get)
  const n = requirements.filter(finished).length
  return { ...g, result: n === requirements.length ? 'Doğrulandı' : n ? 'Kısmen' : 'Doğrulanmadı' }
})
const verified = criteria.filter(g => g.result === 'Doğrulandı').length
const counts = list => list.filter(finished).length + '/' + list.length
const byScope = Object.entries(scopes).filter(([key]) => groups.some(g => g.scope === key)).map(([key,title]) => ({
  key, title, count: counts(groups.filter(g => g.scope === key).flatMap(g => g.items)),
}))
const ordered = [...new Set([...priority.map(get), ...tasks])]
const queue = ['active','next'].flatMap(s => ordered.filter(t => state(t) === s))
const decisions = ordered.filter(t => state(t) === 'decision')
const current = queue[0] || decisions[0]
const blocked = tasks.filter(t => state(t) === 'blocked')
const deferred = tasks.filter(t => state(t) === 'deferred')
const future = tasks.filter(t => t.revisit && state(t) === 'proposal')
const reminder = future.length ? ' İleride tekrar görüşülecek seçenekler ' +
  future.map(t => t.id + ' (' + t.title + ')').join(', ') + '. Bunları yeni onayla ele al.' : ''
const later = deferred.length ? ' Kullanıcı ' + new Intl.ListFormat('tr').format(deferred.map(t => t.id + ' (' + t.title + ')')) +
  ' işlerini erteledi. Yeni kanıt veya yönlendirme gelene kadar bu işleri açık tut ve sıradaki işe devam et.' : ''
const guidance = current ? (current.status === 'decision' ? 'Onay bekliyor · ' : '') + current.id + ' · ' + current.title + '. ' + current.check
  : blocked.length ? 'Açık kabul ölçütlerini kontrol et. ' +
    blocked.map(t => t.id + ' (' + (t.input || t.title) + ')').join(' ve ') +
    ' için yeni kanıt olup olmadığına bak. Eksik ölçütleri açık tut. Sonraki aşamayı önce kullanıcıyla tartış.'
    : 'Sonraki aşamanın seçeneklerini kullanıcıyla değerlendir.'
const external = current && blocked.length ? ' Dış kaynak bekleyen işler ' +
  blocked.map(t => t.id + ' (' + (t.input || t.title) + ')').join(', ') + '.' : ''
const prompt = 'Luma projesinde devam edelim. AGENTS.md ve ROADMAP.md dosyalarını oku, git durumunu ve npm run roadmap:next çıktısını kontrol et. ' +
  'Eski bir devam metniyle güncel kayıt çelişirse güncel sırayı izle. ' + (current && current.status !== 'decision' ? 'Bu kayıt hazırlanırken sıradaki iş ' : '') + guidance + external + later + reminder + ' V2 için roadmap/V2.md ve roadmap/unreal/README.md dosyalarını oku. Öneriler uygulama onayı değildir. Kaliteyi koru. Kapsam, mimari, ana kütüphane, TS API, GI veya gölge tekniği değişirse önce seçenek sun ve onayımı bekle. Test sonuçlarını ve sıradaki adımı yol haritasına işle.'
const summary = verified + '/' + goals.length + ' başarı ölçütü doğrulandı. ' + completed + '/' + tasks.length + ' iş tamamlandı.'
if (nextOnly) {
  // Bir yerel silme sıradaki işi gizlemesin. Eksik kanıtta başarı döndürme.
  if (missing.size) console.error('Yerel kanıt eksik. Aşağıdaki özet yalnız plan kaydına ait.\n'+[...missing].join('\n'))
  const plan = resolve(root,'ROADMAP.md')
  if (!existsSync(plan) || readFileSync(plan,'utf8')!==markdown()) console.warn('Yazılı plan değişmiş. npm run roadmap ile görünümleri yenile.')
  console.log(summary, '\n' + prompt)
  process.exit(missing.size ? 1 : 0)
}
function markdown() {
  const lines = [
    '# Luma yol haritası · v2', '',
    '[V2 değerlendirmesi](roadmap/V2.md) · [Ölçümler](output/v2/README.md) · [Etkileşimli iş ağacı](roadmap/index.html) · [Çalışma kararları](AGENTS.md) · [Teknik notlar](ARCHITECTURE.md)', '',
    mission, '', '**' + summary + '** ' + updated, '',
    byScope.map(s => s.title + ' **' + s.count + '**').join(' · '), '',
    'Sayılar kayıtlı sonuçları gösterir. İş yükleri farklıdır. Kapsam büyüdükçe toplam değişir. Bir test koşusu ayrı bir iş sayılmaz.', '',
    '[Unreal karşılaştırmasında ara](roadmap/index.html#sample) · [Luma nerede, ne eksik?](roadmap/unreal/README.md) · [Tüm işler ve kanıtları](roadmap/unreal/catalog.md) · [İlk 30 iş ve 5.400 kare](output/v2/README.md). Öneriler yapılacak iş sayısına dahildir. Ürün başarısı ayrı ölçülür.', '',
    '## Sıradaki iş', '', guidance, '',
    ...(queue.length ? ['Şimdi uygulanabilir işler öncelik sırasıyla ' + queue.map(t => t.id).join(', ') + '.', ''] : []),
    ...decisions.flatMap(t => ['['+t.id+' · '+t.title+']('+t.files[0]+')', '']),
    ...(blocked.length ? ['Dış kaynak bekleyen işler · ' + blocked.map(t => t.id+' '+t.title).join(' · '), ''] : []),
    ...(deferred.length ? ['**Sonraya bırakılan doğrulamalar**', '',
      ...deferred.map(t => '- ' + t.id + ' · ' + (t.input || t.title)), ''] : []),
    ...(future.length ? ['**İleride tekrar görüşülecek seçenekler**', '',
      ...future.map(t => '- [' + t.id + ' · ' + t.title + '](' + t.files[0] + ')'), ''] : []),
    '## Dört başarı ölçütü', '',
    ...criteria.map(g => '- **' + g.result + '** · ' + g.title + ' (' + g.needs.join(', ') + '). ' + g.note), '',
    '## Yeni sohbette devam', '', '> ' + prompt, '',
    'Aynı proje klasörünü aç. Bu dosya [plan.mjs](roadmap/plan.mjs) üzerinden üretilir. Düzenlemelerden sonra `npm run roadmap` ve `npm run check` çalıştır.', '',
    '## İş ağacı', '', '```mermaid', 'flowchart LR',
  ]
  for (const {key,title,count} of byScope) {
    lines.push('  Luma --> ' + key + '["' + title + ' · ' + count + '"]')
    let parent = key
    for (const g of groups.filter(g => g.scope === key)) {
      lines.push('  ' + (g.parallel ? key : parent) + ' --> ' + g.id + '["' + g.title + ' · ' + counts(g.items) + '"]')
      if (key === 'future' && !g.parallel) parent = g.id
    }
  }
  lines.push('```', '', 'MVP sonrası oklar görüşme sırasını gösterir. Teknik bağımlılıklar ilgili işte belirtilir.', '')
  for (const {key,title} of byScope) {
    lines.push('## ' + title, '')
    for (const g of groups.filter(g => g.scope === key)) {
      lines.push('### ' + g.title + ' · ' + counts(g.items), '')
      for (const t of g.items) {
        const deps = t.needs?.length ? ' Ön koşullar ' + t.needs.join(', ') + '.' : ''
        const evidence = (t.files || []).map(f => '[' + basename(f) + '](' + f + ')').join(' · ')
        lines.push('- [' + (finished(t) ? 'x' : ' ') + '] **' + t.id + ' ' + t.title + '** · ' +
          (finished(t) ? '' : labels[state(t)] + ' · ') + t.check + deps + (evidence ? ' ' + evidence : ''))
      }
      lines.push('')
    }
  }
  return lines.join('\n')
}
const record = { updated, mission, prompt, completed, verified, labels, byScope, criteria,
  decisions: decisions.map(t => t.id), queue: queue.map(t => t.id), groups: groups.map(g => ({ ...g, count: counts(g.items),
    items: g.items.map(t => ({ ...t, status: state(t) })) })) }
for (const [file, content] of [
  ['ROADMAP.md', markdown()],
  ['roadmap/snapshot.js', '// npm run roadmap ile oluşturulur.\nconst roadmap = ' + JSON.stringify(record).replaceAll('},{', '},\n{') + '\n'],
]) {
  const path = resolve(root, file)
  if (process.argv.includes('--check')) {
    requirePlan(existsSync(path) && readFileSync(path, 'utf8') === content, file + ' güncel değil. npm run roadmap çalıştır.')
  } else writeFileSync(path, content)
}
console.log(summary)
