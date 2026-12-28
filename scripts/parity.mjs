// U01 · Rapor oyun veya editör paketine girmez. Katalog satırları yol haritası işi değildir.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import { basename, resolve } from 'node:path'
import { build } from 'esbuild'
import { REVISION } from 'three'
import { studio } from './scenes/create.mjs'
import ts from 'typescript'
import { scenarios, extra, groups } from '../roadmap/parity/catalog.mjs'

const dir = 'output/capabilities/'
const read = file => readFileSync(dir + file, 'utf8')
const labels = { ready: 'Hazır', limited: 'Kısmi', missing: 'Eksik' }
const cases = [
  ['product', 'Ürün görüntüleyici', 'car', 'Otomobilde bir parçayı seçip boyayabiliyoruz. Adıyla parça bulma ve otomatik kadraj henüz yok.'],
  ['character', 'Oynanabilir karakter', 'flight', 'scene.character() sahneye tek bir yerleşik karakter ve takip kamerası ekler. Sabit engeller için fizik gövdesi gerekir. Koşma, adım sesi ve özel iskeletlerde otomatik klip seçimi eksik.'],
  ['nature', 'Doğa gezintisi', 'lake', 'Su, rüzgâr ve sis birlikte çalışıyor. Serbest yürüyüş ve aynı sahnede gölle nehri birleştirme eksik.'],
  ['all', 'Özellik kataloğu', 'main', 'Yedi başlıkta üç senaryonun adımları ve ek özellikler var. Her satır bir kez sayılıyor.'],
].map(([key, title, scene, note]) => ({ key, title, scene, note, ids: scenarios[key]?.map(r => r.id) ?? groups.flatMap(g => g.ids) }))

const rows = [...Object.values(scenarios).flat(), ...extra]
const byId = new Map(rows.map(r => [r.id, r]))
assert.equal(rows.length, byId.size, 'Tekrarlanan kimlik')
assert.deepEqual([...cases.at(-1).ids].sort(), [...byId.keys()].sort(), 'Katalogda eksik veya yinelenen kayıt')
const symbols = new Set(['src', 'examples/jsm'].flatMap(root =>
  readdirSync('node_modules/three/' + root, { recursive: true }).map(file => basename(file, '.js'))))
for (const row of rows) {
  assert.match(row.id, /^[PKGF]\d\d$/)
  assert.ok(Object.hasOwn(labels, row.scope) && row.title && row.test && row.three[0], row.id)
  for (const [note, path] of [row.mac, row.web]) {
    assert.ok(note && statSync(path).isFile(), row.id + ' ' + path)
  }
  assert.match(row.three[1], /^https:\/\/threejs\.org\/docs\/pages\/\w+\.html$/)
  assert.ok(symbols.has(basename(row.three[1], '.html')), row.three[1])
  if (row.scope === 'missing') assert.equal(row.ts, '')
}

// Her örneği bağımsız bir sahne kurucusu olarak denetle. Dosyaya geçici TS yazma.
const probes = rows.filter(r => r.ts)
const source = `import { type Scene, createScene } from './engine'
const documents = ${JSON.stringify({main:JSON.stringify(studio())})}
${probes.map(r => `export function ${r.id}() {
  return createScene((scene: Scene) => {
    ${r.ts}
  }, '{}', undefined, documents)(1 / 60, 0)
}`).join('\n')}`
const virtual = resolve('ts/u01-examples.ts')
const options = { strict: true, noEmit: true, skipLibCheck: true, types: [], target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler }
const host = ts.createCompilerHost(options)
const getSourceFile = host.getSourceFile
host.getSourceFile = (name, ...rest) => name === virtual
  ? ts.createSourceFile(name, source, options.target)
  : getSourceFile(name, ...rest)
const program = ts.createProgram([virtual], options, host)
const errors = ts.getPreEmitDiagnostics(program)
if (errors.length) throw Error(ts.formatDiagnostics(errors, host))
const bundle = await build({ stdin: { contents: source, resolveDir: resolve('ts'), loader: 'ts' },
  write: false, bundle: true, format: 'esm', platform: 'neutral' })
const examples = await import('data:text/javascript;base64,' + Buffer.from(bundle.outputFiles[0].contents).toString('base64'))
for (const { id } of probes) {
  const packet = examples[id]()
  assert.ok(packet instanceof Float32Array && packet[0] === 0 && packet.every(Number.isFinite), id)
}

assert.ok(read('build.txt').split('\n').some(line => /^[a-f0-9]{64}  dist\/game\.js$/.test(line)))
const product = JSON.parse(read('product.json'))
assert.equal(product.revision, REVISION)
assert.equal(product.hit, 'BodyHood')
assert.equal(product.control, 'BodyDoorLColor1')
assert.ok(product.shared_before && product.initial === product.control_after && product.selected_after === '005fb8' && product.selected_after !== product.initial)
const names = { car: 'Otomobil', flight: 'Turna Göleti', lake: 'Orman Gölü', physics: 'Fizik Atölyesi', valley: 'Dağ Vadisi', main: 'Küp ve küre' }
const frames = read('frames.tsv').trim().split('\n').slice(1).map(line => {
  const [scene, frame, mae, peak, gt3, gt10, gt32, ...hashes] = line.split('\t')
  assert.ok(names[scene] && frame === '31' && +mae >= 0 && +mae <= +peak && +peak <= 255)
  assert.ok(+gt3 >= +gt10 && +gt10 >= +gt32 && +gt32 >= 0)
  for (const [i, platform] of ['metal', 'web'].entries()) {
    const file = dir + scene + '-' + platform + '.png'
    const png = readFileSync(file)
    // Bir LFS işaretçisiyle de kayıt denetlenebilir. --images gerçek PNG ister.
    if (png.length < 256 && !process.argv.includes('--images')) {
      assert.ok(png.toString().includes('oid sha256:' + hashes[i]), file)
    } else {
      assert.equal(createHash('sha256').update(png).digest('hex'), hashes[i], file)
      assert.equal(png.readUInt32BE(16), 1920)
      assert.equal(png.readUInt32BE(20), 1080)
    }
  }
  return { scene, name: names[scene], mae: +mae, peak: +peak, gt32: +gt32 }
})
assert.deepEqual(frames.map(f => f.scene), Object.keys(names))

const count = ids => Object.keys(labels).map(s => ids.filter(id => byId.get(id).scope === s).length)
const data = { cases, groups, rows, labels, frames, product }
const md = [
  '# U01 · Luma ve Three.js r' + REVISION, '',
  '[Etkileşimli rapor](index.html) · [Karar ve deneyleri tekrarlama](../../roadmap/PARITY.md) · [Yol haritası](../../ROADMAP.md)', '',
  'Hazır, belirtilen işin mevcut sınırlar içinde yapılabildiğini gösterir. Kısmi, bir bileşenin veya elle kurulan bir örneğin çalıştığını gösterir. Eksik, oyun kodunun henüz o işlemi sunmadığı anlamına gelir. Kaynak incelemesiyle deney sonuçlarını her satırda ayrı okuyun.', '',
  '| Kullanım | Hazır | Kısmi | Eksik | Toplam | Sınır |', '|---|---:|---:|---:|---:|---|',
  ...cases.map(c => `| ${c.title} | ${count(c.ids).join(' | ')} | ${c.ids.length} | ${c.note} |`), '',
  'Katalog ilk üç satırı içerir. Toplamlar yol haritası işi veya tüm Three.js özelliklerinin tamamlanma oranı değildir. '+probes.length+' kod örneği ayrı ayrı tip kontrolünden ve ilk TS komut paketinin üretiminden geçti. Örnekler yalnızca ilgili çağrıyı gösterir. Her biri tam sahne çizimi anlamına gelmez.', '',
  '## Luma’da aynı kameradan iki görüntü', '',
  'Apple M3 Pro, 1920 × 1080, 32. kare. Ortalama mutlak RGB kanal farkı ve en büyük kanal farkı 0–255 ölçeğindedir. Son sütun herhangi bir kanalda 32’yi aşan piksel sayısıdır. Bu tablo FPS, hareket veya motorlar arası görsel kalite ölçmez.', '',
  '| Sahne | Mac | Chrome | Ortalama | En büyük | 32 üstü |', '|---|---|---|---:|---:|---:|',
  ...frames.map(f => `| ${f.name} | [Metal](${f.scene}-metal.png) | [WebGPU](${f.scene}-web.png) | ${String(f.mae).replace('.',',')} | ${f.peak} | ${f.gt32} |`), '',
  '[İlk tur](frames.tsv) · [İkinci tur](frames-repeat.tsv) · [Aynı platformda iki tur arasındaki fark](repeat.tsv) · [Derleme özetleri](build.txt) · [Three.js parça seçimi ve renk deneyi](product.json) · [Luma ile iki otomobilde seçim ve boya](../picking/README.md)', '',
  '[Çam Geçidi oyun kodu](../../game/walk.ts) · [Karakter ve kamera ölçümleri](../character/README.md) · [Tarayıcıda klavye ve fare](../character/input.json) · [Yürüyüş](../character/motion.tsv) · [Sütun çevresinde takip kamerası](../character/orbit.tsv)', '',
  'Car Concept · Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH. Luma boya, malzeme ve UV düzenini uyarladı, dokuları yeniden paketledi ve logoları kaldırdı. [Kaynak ve değişiklikler](../../assets/car/LICENSE.md) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [Diğer varlıklar](../../assets/LICENSE.md)', '',
  '## Katalog', '',
  'P ürün görüntüleyiciyi, K karakteri, G gezintiyi, F ek taramayı gösterir. Deney önerileri henüz tamamlanmış testler değildir.', '',
]
for (const { name, ids } of groups) {
  md.push('### ' + name, '')
  for (const id of ids) {
    const { title, scope, ts, mac, web, three, test } = byId.get(id)
    md.push(`#### U01/${id} · ${title} — ${labels[scope]}`, '',
      `- [Mac](../../${mac[1]}) — ${mac[0]}`, `- [Web](../../${web[1]}) — ${web[0]}`,
      `- [Three.js](${three[1]}) — ${three[0]}`, '- Önerilen deney — ' + test, '')
    if (ts) md.push('```ts', ts, '```', '')
  }
}
function emit(file, text) {
  if (process.argv.includes('--check')) {
    if (read(file) !== text) throw Error('U01 raporunu yenilemek için npm run parity çalıştır. ' + file)
  } else writeFileSync(dir + file, text)
}
emit('report.js', '// npm run parity ile üretilir.\nglobalThis.lumaParity = ' + JSON.stringify(data, null, 2) + '\n')
emit('README.md', md.join('\n'))
const [ready, limited, missing] = count(cases.at(-1).ids)
const brief = '../../roadmap/PARITY.md'
const summary = /\*\*\d+ hazır, \d+ kısmi, \d+ eksik\.\*\*/
const doc = read(brief)
assert.match(doc, summary)
emit(brief, doc.replace(summary, `**${ready} hazır, ${limited} kısmi, ${missing} eksik.**`))
console.log(`U01 · ${rows.length} kayıt · ${ready} hazır, ${limited} kısmi, ${missing} eksik · ${probes.length} TS örneği · ${frames.length} görüntü çifti`)
