// Q03-B. Yalnızca veri ve kaynak kaydı. Bu modül içe aktarıldığında ağ ya da disk işi yapmaz.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { lstatSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const khronos = '6927e3f720516e33929f0361d564a2c075f4b3d2'
const kaykit = '96d5930a8dbdb363409bbc2d3341718b00e17c9c'
const modelUrl = 'https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/' + khronos + '/Models/'
const chairUrl = 'https://raw.githubusercontent.com/KayKit-Game-Assets/KayKit-Furniture-Bits-1.0/' + kaykit + '/addons/kaykit_furniture_bits/Assets/gltf/'
const cc0 = { license:'CC0 1.0', licenseUrl:'https://creativecommons.org/publicdomain/zero/1.0/' }
const by = { license:'CC BY 4.0', licenseUrl:'https://creativecommons.org/licenses/by/4.0/' }

function files(base, list) {
  return list.map(([path,size,sha256,url]) => ({ path, size, sha256, url: url ?? base + path }))
}
function sample(id, name, author, variant, list, details={}) {
  const folder = list[0][0].split('.')[0]
  const credit = 'https://github.com/KhronosGroup/glTF-Sample-Assets/blob/' + khronos + '/Models/' + folder + '/README.md'
  return {
    id, name, author, source:credit, provider:'Khronos', credit, ...by, ...details,
    files: files(modelUrl + folder + '/' + variant + '/', list),
  }
}

export const models = [
  sample('orange', 'Mandarin Orange', 'zamdreamer © 2015, Eric Chadwick / Wayfair © 2023', 'glTF', [
    ['MandarinOrange.gltf', 3791, '148a260776eb8258f1d90c1623bad1bdca17b1bec42da597536ef09e816c2091'],
    ['MandarinOrange.bin', 1262448, '15bc58559ab4b60e6e1a94449940911e1c5ebc4c021004b7f4fac54323063cfd'],
    ['MandarinOrange_Basecolor.jpg', 720749, 'a652724500c853d1470cf2c37d97ea3741f2f1bd206322fe8e9a3b99f9cdaedd'],
    ['MandarinOrange_DiffuseTransmission.png', 351726, '6ccaa5a695cf3916d66f7a13565fd0b4a672b2d99f11327b9e36451f5ca49842'],
    ['MandarinOrange_Normal.png', 1680595, '45fe254d98974f3dadc161100b9175c7f8f3377ab3881a5b9835503e1f0a1dd5'],
    ['MandarinOrange_OcclusionRough.jpg', 128983, '08a87a3a66198992988ea98adf69c0d6d787b0b863b5a0f56921178f03152c34'],
  ], {
    provider:'Sketchfab', source:'https://sketchfab.com/3d-models/orange-774bc66d11c24855bf722e35249fddf7',
    note:'Sketchfab taramasına Wayfair tarafından PBR dokuları eklenmiş. [Özgün bağlantı](https://skfb.ly/EZNY) ve üretici adı glTF dosyasının hak kaydıyla eşleşiyor.',
  }),
  sample('amber', 'Mosquito in Amber', 'Loïc Norgeot, Geoffrey Marchal, Sketchfab © 2018–2019', 'glTF-Binary', [
    ['MosquitoInAmber.glb', 24229904, '1c0b49000650e8a8c00d69bc8d64e46d33527871a47d74e4f2278887325cc35f'],
  ], {
    provider:'Sketchfab', source:'https://sketchfab.com/3d-models/real-time-refraction-demo-mosquito-in-amber-37233d6ed84844fea1ebe88069ea58d1',
    note:'Norgeot’nun modeli, Marchal’ın böcek taraması ve Sketchfab’ın kırılma gösterimi. Yayımlanan sürüme ek PBR uzantıları işlenmiş.',
  }),
  sample('fox', 'Fox', 'PixelMannen (2014), tomkranis © 2014, @AsoboStudio ve @scurest © 2017', 'glTF-Binary', [
    ['Fox.glb', 162852, 'd97044e701822bac5a62696459b27d7b375aada5de8574ed4362edbba94771f7'],
  ], {
    provider:'Sketchfab', source:'https://sketchfab.com/models/371dea88d7e04a76af5763f2a36866bc',
    note:'[PixelMannen geometrisi](https://opengameart.org/content/fox-and-shiba) CC0 1.0. [Sketchfab kaynağı](https://sketchfab.com/3d-models/low-poly-fox-by-pixelmannen-animated-371dea88d7e04a76af5763f2a36866bc) tomkranis’in iskelet ve hareketleri. Bu katkı ve glTF dönüşümü CC BY 4.0. [Khronos’un özgün atfı](https://github.com/KhronosGroup/glTF-Sample-Models/blob/main/2.0/Fox/README.md#license-information).',
    original:cc0,
  }),
  sample('plant', 'Diffuse Transmission Plant', 'Rico Cilliers (2021), Eric Chadwick / Darmstadt Graphics Group GmbH © 2024', 'glTF-Binary', [
    ['DiffuseTransmissionPlant.glb', 5759100, '1748be8847e24bdd5cb6c5ac2bfd0afe8f11efc4f85091148550555e47c7ee83'],
  ], {
    provider:'Poly Haven', source:'https://polyhaven.com/a/potted_plant_02',
    note:'Potted Plant 02 kaynağı CC0 1.0. Düzenlenmiş geometri, malzeme ve animasyon içeren Khronos sürümü CC BY 4.0.',
    original:cc0,
  }),
  sample('scale', 'Negative Scale Test', 'Ed Mackey / Analytical Graphics, Inc. © 2023', 'glTF-Binary', [
    ['NegativeScaleTest.glb', 62568, 'ea8c41fd0630f03adcf7a5c06bf86d7b850fa510b6f07cc51eb1fccc205a50f2'],
  ]),
  sample('normal', 'Normal Tangent Mirror Test', 'Ed Mackey / Analytical Graphics, Inc. © 2018', 'glTF-Binary', [
    ['NormalTangentMirrorTest.glb', 1567084, '31ce5f3c873fc55531a17ccacf001e3d1d482a508695aa826fa79cc196e0ce78'],
  ], {
    note:'GLB içindeki bildirime göre geometri ve dokular © 2017–2018 Analytical Graphics, Inc.',
  }),
  sample('uv', 'Multi UV Test', 'Hilo 3D © 2017', 'glTF-Binary', [
    ['MultiUVTest.glb', 43004, 'f5352cced402b595ab7f1e4971852fbf33cef8d22351e45caafb072e31d5008a'],
  ], {
    note:'glTF logosu © 2017 Khronos Group. [Marka koşulları](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/6927e3f720516e33929f0361d564a2c075f4b3d2/LICENSES/LicenseRef-LegalMark-Khronos.txt) model dışında logo kullanım hakkı vermiyor.',
  }),
  sample('alpha', 'Alpha Blend Mode Test', 'Ed Mackey / Analytical Graphics, Inc. © 2018', 'glTF-Binary', [
    ['AlphaBlendModeTest.glb', 2978812, '37c3577d143071b42dd46e9d942b157837eb25c6340112171d7faecaa987b14e'],
  ]),
  sample('draco', 'Box · Draco', 'Cesium © 2017', 'glTF-Draco', [
    ['Box.gltf', 2427, '3c46acecdfa90b012ec9052d8a1dfa61358e6d56a9e333504189cc78a2de4d1b'],
    ['Box.bin', 120, '610dc6e08aba7c2720c8e4ec0578efd91cf2d88a5e638dab7811a22f0235bf2e'],
  ], {
    note:'Khronos’un Draco sıkıştırmalı örneği. Normal Box dosyasına otomatik dönüş yapılmaz.',
  }),
  sample('avocado', 'Avocado', 'Microsoft (2017)', 'glTF-Binary', [
    ['Avocado.glb', 8110040, 'ccc9c3ce56423720b09399c2351537207cd5a65f859f9e6e2f30922762f3abd4'],
  ], {
    ...cc0,
  }),
  {
    id:'chair', name:'Armchair', author:'Kay Lousberg (2023)', ...cc0,
    provider:'KayKit', source:'https://kaylousberg.itch.io/furniture-bits',
    note:'Furniture Bits 1.0 içindeki koltuk, ikili veri ve paylaşılan doku.',
    credit:'https://github.com/KayKit-Game-Assets/KayKit-Furniture-Bits-1.0/blob/' + kaykit + '/LICENSE.txt',
    files:files(chairUrl, [
      ['armchair.gltf', 3019, '5236bd9c4945fb60d5ac4d4b064c0c0c74bcded1c280b474d3899a1d84d68b25'],
      ['armchair.bin', 17312, '7e8762add696dc52fe545c3f25d6d25331e70f2fafbdf9ea79de75a75effec2b'],
      ['furniturebits_texture.png', 15605, 'de62db37a80d1801c3d9eb674890ae04b04469e0c149481a51fa250562c628dc'],
    ]),
  },
  {
    id:'stool', name:'Wooden Stool 01', author:'Kuutti Siitonen', ...cc0,
    provider:'Poly Haven', source:'https://polyhaven.com/a/wooden_stool_01',
    note:'[1K glTF dosya listesindeki](https://api.polyhaven.com/files/wooden_stool_01) harici dosya yolları korundu.',
    credit:'https://polyhaven.com/license',
    files:files('', [
      ['wooden_stool_01_1k.gltf', 2715, 'f28566454af27175839c10645a37a2a16b373e4be8aecddd0d8a3d704cfc0330',
        'https://dl.polyhaven.org/file/ph-assets/Models/gltf/1k/wooden_stool_01/wooden_stool_01_1k.gltf'],
      ['textures/wooden_stool_01_diff_1k.jpg', 233863, 'cb5c7ec2e27f5ad2ced7791da5e2cc9f1d03ab2c6ffbb63df8256dc271869206',
        'https://dl.polyhaven.org/file/ph-assets/Models/jpg/1k/wooden_stool_01/wooden_stool_01_diff_1k.jpg'],
      ['textures/wooden_stool_01_rough_1k.jpg', 203406, '23b43e05961731de864e4902a14c614b33d804fd91821c284fa90a8d2ca23fe1',
        'https://dl.polyhaven.org/file/ph-assets/Models/jpg/1k/wooden_stool_01/wooden_stool_01_rough_1k.jpg'],
      ['wooden_stool_01.bin', 290924, 'a9b21b8c75719057db549dfee5b8c1cc76edc2727367790fb9fc49963e34ae7a',
        'https://dl.polyhaven.org/file/ph-assets/Models/gltf/8k/wooden_stool_01/wooden_stool_01.bin'],
      ['textures/wooden_stool_01_nor_gl_1k.jpg', 230812, '10b587d76b74e752f15d03d2c4725cddb439b174dcddae2444e1534de61d77dc',
        'https://dl.polyhaven.org/file/ph-assets/Models/jpg/1k/wooden_stool_01/wooden_stool_01_nor_gl_1k.jpg'],
    ]),
  },
]

const root = fileURLToPath(new URL('../../', import.meta.url))
const reportPath = join(root, 'output/models/sources.md')
const filesOf = models.flatMap(model => model.files)

function validate() {
  assert.equal(models.length, 12)
  assert.equal(new Set(models.map(m => m.id)).size, 12)
  assert.equal(new Set(models.map(m => m.files[0].sha256)).size, 12)
  for (const m of models) {
    assert(/^[a-z]+$/.test(m.id) && m.author && m.name && m.license && m.source && m.credit)
    assert(/\.(gltf|glb)$/.test(m.files[0].path))
    assert.equal(new Set(m.files.map(f => f.path)).size, m.files.length)
    for (const { path, size, url, sha256 } of m.files) {
      assert(path.split('/').every(p => /^[\w-][\w.\-]*$/.test(p)), path)
      assert(/^[a-f0-9]{64}$/.test(sha256), path)
      assert(Number.isSafeInteger(size) && size > 0, path)
      assert([modelUrl,chairUrl,'https://dl.polyhaven.org/file/ph-assets/Models/'].some(prefix => url.startsWith(prefix)), url)
    }
  }
}

// Yalnız listedeki adreslerden indir. Modelin içindeki URI bir ağ isteği oluşturmaz.
function ensureFile(model, file, offline) {
  const parts = ['.tools', 'q03', 'samples', model.id, ...file.path.split('/')]
  const leaf = parts.pop()
  let dir = root
  for (const part of parts) {
    dir = join(dir,part)
    if (!offline && !lstatSync(dir,{throwIfNoEntry:false})) mkdirSync(dir)
    assert(lstatSync(dir).isDirectory(), 'Normal klasör gerekli · ' + dir)
  }
  const dest = join(dir,leaf)
  const stat = lstatSync(dest,{throwIfNoEntry:false})
  if (stat) assert(stat.isFile() && stat.size === file.size, 'Dosya türü veya boyutu farklı · ' + dest)
  else if (offline) throw Error('Eksik dosya · ' + dest)
  const data = stat ? readFileSync(dest) : execFileSync('curl',[
    '--disable','--proto','=https','--fail','--silent','--show-error',
    '--retry','2','--max-time','120','--max-filesize',String(file.size),file.url,
  ], { maxBuffer:file.size + 65536 })
  assert.equal(data.length,file.size,file.path)
  assert.equal(createHash('sha256').update(data).digest('hex'),file.sha256, 'SHA-256 değişti · ' + dest)
  if (file === model.files[0]) {
    if (leaf.endsWith('.glb')) {
      assert.equal(data.toString('ascii',0,4),'glTF',leaf)
      assert.equal(data.readUInt32LE(8),data.length,leaf)
    } else {
      const doc = JSON.parse(data.toString('utf8'))
      const used = [...(doc.buffers ?? []), ...(doc.images ?? [])].map(x=>x.uri).filter(x=>x && !x.startsWith('data:'))
      assert.deepEqual(new Set(used),new Set(model.files.slice(1).map(f=>f.path)),leaf)
    }
  }
  if (!stat) writeFileSync(dest,data,{flag:'wx'})
}

function document() {
  const licenseLink = item => '[' + item.license + '](' + item.licenseUrl + ')'
  const bytes = filesOf.reduce((sum,file)=>sum+file.size,0)
  const lines = [
    '# Q03 · Model kaynakları, hak sahipleri ve dosya özetleri', '',
    '20 Aralık 2026 · [Karar](../../roadmap/MODEL-CHECK.md) · [Kaynak kaydı ve doğrulama](../../scripts/models/corpus.mjs)', '',
    '**' + models.length + ' ayrı model, ' + filesOf.length + ' dosya, ' + bytes.toLocaleString('tr-TR') + ' bayt.** Ana dosya her grupta ilk sırada. İndirme bağlantısı için dosya adına tıkla. SHA-256 her dosyanın deneye giren özgün sürümünü tanımlar. Q03-B için yayımlanan dosyalara dokunulmadı. Deney görüntüleri Luma ile üretildi.', '',
    'Sketchfab kaynaklı portakal ve kehribar ile tilkinin iskelet ve hareketleri için Khronos’un yayımladığı glTF sürümlerini aldık. Sketchfab’da oturum açılmadı. Kaynak ve lisanslar Khronos’un model kayıtlarından denetlendi. İlk on model [Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/' + khronos + '/Models), koltuk [KayKit](https://github.com/KayKit-Game-Assets/KayKit-Furniture-Bits-1.0/tree/' + kaykit + '), tabure [Poly Haven](https://polyhaven.com/a/wooden_stool_01) dağıtımından gelir.', '',
    'Model dosyaları yalnız yerel deney klasörüne indirilir. ' + licenseLink(by) + ' için atıf, lisans bağlantısı ve varsa değişiklik bilgilerini model veya görüntüyle birlikte koru. ' + licenseLink(cc0) + ' için de üreticiyi kaydettik. Marka haklarını ayrıca kontrol et. Multi UV Test içindeki glTF logosu yalnız bu örneğin parçasıdır.', '',
    'Depo kökünde `node scripts/models/corpus.mjs` eksikleri indirip denetler. `--verify` yerel kopyaları ve bu belgeyi internetsiz doğrular. `--check` yalnız kayıt ile belgenin uyumunu denetler. Boyutu veya özeti değişen dosyanın üzerine yazılmaz.', '',
  ]
  for (const m of models) {
    lines.push('## ' + m.name + ' · ' + m.id, '',
      m.author + ' · [' + m.provider + '](' + m.source + ') · ' +
      (m.credit !== m.source ? '[Hak kaydı](' + m.credit + ') · ' : '') +
      licenseLink(m) + (m.original ? ' ve ' + licenseLink(m.original) : ''), '')
    if (m.note) lines.push(m.note, '')
    lines.push('| Dosya | Bayt | SHA-256 |','|---|---:|---|')
    for (const f of m.files) lines.push('| ['+f.path+']('+f.url+') | '+f.size+' | `'+f.sha256+'` |')
    lines.push('')
  }
  return lines.join('\n')
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [mode] = process.argv.slice(2)
  assert(process.argv.length <= 3 && [undefined,'--check','--verify'].includes(mode), 'node scripts/models/corpus.mjs [--check|--verify]')
  validate()
  if (mode !== '--check') for (const model of models) {
    for (const file of model.files) ensureFile(model,file,mode === '--verify')
  }
  if (mode) assert.equal(readFileSync(reportPath,'utf8'),document(),'Q03 kaynak raporu güncel değil')
  else {
    mkdirSync(dirname(reportPath),{recursive:true})
    writeFileSync(reportPath,document())
  }
  console.log('Q03 · ' + models.length + ' model · ' + filesOf.length + ' dosya · ' +
    (mode === '--check' ? 'kaynak listesi doğrulandı' : 'yerel SHA-256 özetleri doğrulandı'))
}
