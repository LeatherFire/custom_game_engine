import assert from 'node:assert/strict'
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { basename, dirname, join } from 'node:path'
import test from 'node:test'
import { resources } from './resources.mjs'

const common = ['NOTICE.md', 'licenses/audio/THIRD-PARTY.txt', 'licenses/physics/THIRD-PARTY.txt',
  'licenses/sky/LICENSE.md']
const license = 'licenses/Fener.md'
const asset = path => ({ path, license })
function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'Işık Evi-'))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  function write(name, data) {
    const path = join(dir, name)
    mkdirSync(dirname(path), { recursive: true })
    writeFileSync(path, data)
  }
  write('NOTICE.md', 'Bu proje için üretildi.')
  write(license, 'Fener ve tüm yan dosyaları · deneme')
  write('assets/gizli.wav', 'Seçilmedi')
  write('licenses/gizli.md', 'Seçilmedi')
  return { dir, write, select: (...assets) => resources(dir, { schema: 1, assets }) }
}

const model = {
  asset: { version: '2.0' }, scene: 1, scenes: [{ nodes: [0] }, { nodes: [1] }],
  nodes: [{ mesh: 0 }, { children: [2] }, { mesh: 1 }],
  meshes: [{ primitives: [{ material: 0 }] }, { primitives: [{ material: 1 }] }],
  materials: [
    { normalTexture: { index: 0 } },
    { pbrMetallicRoughness: { baseColorTexture: { index: 1 } }, emissiveTexture: { index: 2 } },
  ],
  textures: [{ source: 0 }, { source: 1 }, { source: 2 }],
  images: [{ uri: 'yok.png' }, { uri: './renk/Kırık%20Beyaz.png' }, { uri: 'data:image/png;base64,AA==' }],
  buffers: [{ uri: 'mat.bin' }],
}

function glb(doc) {
  const json = Buffer.from(JSON.stringify(doc))
  const size = Math.ceil(json.length / 4) * 4
  const bytes = Buffer.alloc(size + 20, 0x20)
  bytes.write('glTF')
  bytes.writeUInt32LE(2, 4)
  bytes.writeUInt32LE(bytes.length, 8)
  bytes.writeUInt32LE(size, 12)
  bytes.write('JSON', 16)
  json.copy(bytes, 20)
  return bytes
}

test('TS ve Rust için ortak liste yalnız seçilen varlıkları ve kullanılan yan dosyaları taşır', t => {
  const { write, select } = fixture(t)
  const a = 'assets/oda/lamba.gltf'
  const b = 'assets/oda/lamba.glb'
  const image = 'assets/oda/renk/Kırık Beyaz.png'
  const bin = 'assets/oda/mat.bin'
  write(a, JSON.stringify(model))
  write(b, glb(model))
  write(bin, 'tampon')
  assert.throws(() => select(asset(a)), { code: 'RESOURCE_MISSING', path: image })
  assert.throws(() => select(asset(b)), { code: 'RESOURCE_MISSING', path: image })
  write(image, 'doku')
  assert.deepEqual([...select(asset(a), asset(b)).keys()].sort(), [...common, license, a, b, image, bin].sort())
  write(b, glb(model).subarray(0, 24))
  assert.throws(() => select(asset(b)), { code: 'INVALID_GLB' })
})

test('Yayınık geçirgenlik etkinse miktar ve renk haritalarını kalınlıkla birlikte seçer', t => {
  const { write, select } = fixture(t)
  const a = 'assets/kağıt.gltf'
  const b = 'assets/kağıt.glb'
  const rgb = 'assets/renk.png'
  const alpha = 'assets/miktar.png'
  const thickness = 'assets/kalınlık.png'
  const diffuse = {
    diffuseTransmissionFactor: 0.75,
    diffuseTransmissionTexture: { index: 0 }, diffuseTransmissionColorTexture: { index: 1 },
  }
  const material = {
    emissiveTexture: { index: 3 },
    extensions: {
      KHR_materials_diffuse_transmission: diffuse,
      KHR_materials_volume: { thicknessFactor: 0.4, thicknessTexture: { index: 2 } },
    },
  }
  const doc = {
    asset: { version: '2.0' }, materials: [material],
    images: [alpha, rgb, thickness, 'emisyon.png'].map(path => ({ uri: basename(path) })),
    textures: [{ source: 0 }, { source: 1 }, { source: 2 }, { source: 3 }],
  }
  write(a, JSON.stringify(doc))
  write(b, glb(doc))
  write(thickness, 'G')
  write(alpha, 'A')
  for (const path of [a, b]) {
    assert.throws(() => select(asset(path)), { code: 'RESOURCE_MISSING', path: rgb })
  }
  write(rgb, 'sRGB')
  const files = (...extra) => [...common, license, a, b, thickness, ...extra].sort()
  const selected = () => [...select(asset(a), asset(b)).keys()].sort()
  assert.deepEqual(selected(), files(alpha, rgb))
  diffuse.diffuseTransmissionColorTexture.index = 0
  delete material.emissiveTexture
  write(a, JSON.stringify(doc))
  material.extensions.KHR_materials_clearcoat = { clearcoatFactor: 1 }
  write(b, glb(doc))
  assert.deepEqual(selected(), files(alpha))
  material.extensions.KHR_materials_clearcoat.clearcoatFactor = 0
  material.emissiveFactor = [0, 0, 1]
  write(a, JSON.stringify(doc))
  assert.deepEqual(selected(), files())
  material.extensions.KHR_materials_emissive_strength = { emissiveStrength: 0 }
  write(a, JSON.stringify(doc))
  assert.deepEqual(selected(), files(alpha))
  diffuse.diffuseTransmissionFactor = 0
  write(a, JSON.stringify(doc))
  assert.deepEqual(selected(), files())
})

test('Eski Kehribar biçimi yalnız şemasız listede NOTICE.md ile korunur', t => {
  const { dir, select } = fixture(t)
  assert.deepEqual([...select().keys()].sort(), [...common].sort())
  const path = 'assets/gizli.wav'
  assert.deepEqual([...resources(dir, { assets: [path] }).keys()].sort(), [...common, path].sort())
  assert.throws(() => select(path), { code: 'RESOURCE_PATH' })
})

test('Lisans zorunlu, boş bildirim ve hedefteki ad çakışmaları reddedilir', t => {
  const { write, select } = fixture(t)
  const path = 'assets/gizli.wav'
  for (const bad of [undefined, '', 'NOTICE.md', 'assets/gizli.wav']) {
    assert.throws(() => select({ path, license: bad }), { code: 'LICENSE_REQUIRED' })
  }
  for (const reserved of [...common.slice(1), 'licenses/Runtime.txt', 'licenses/sky']) {
    assert.throws(() => select({ path, license: reserved }), { code: 'RESOURCE_CONFLICT' })
  }
  assert.throws(() => select(asset(path), asset('assets/Gizli.wav')),
    { code: 'RESOURCE_CONFLICT' })
  write(license, Buffer.of(0xff))
  assert.throws(() => select(asset(path)), { code: 'LICENSE_TEXT' })
  write(license, '  \n')
  assert.throws(() => select(asset(path)), { code: 'LICENSE_EMPTY' })
  write('NOTICE.md', '')
  assert.throws(() => select(), { code: 'LICENSE_EMPTY' })
})

test('Varlıklar, lisanslar ve glTF yan dosyaları dizin dışına ya da bağlantıya gidemez', t => {
  const { dir, write, select } = fixture(t)
  const path = 'assets/m.gltf'
  for (const uri of ['../NOTICE.md', 'renk/../../NOTICE.md', '/etc/file', 'https://example.org/a',
    '//example.org/file', '%2e%2e/a', 'a%2Fb', 'a\\b', 'a#b', 'a?b', '']) {
    write(path, JSON.stringify({ ...model, buffers: [{ uri }] }))
    assert.throws(() => select(asset(path)), { code: 'RESOURCE_PATH' })
  }
  symlinkSync(join(dir, 'licenses'), join(dir, 'assets/x'))
  symlinkSync(join(dir, 'NOTICE.md'), join(dir, 'licenses/y.md'))
  write(path, JSON.stringify({ ...model, buffers: [{ uri: 'x/Fener.md' }] }))
  assert.throws(() => select(asset(path)), { code: 'RESOURCE_PATH' })
  assert.throws(() => select(asset('assets/x/Fener.md')), { code: 'RESOURCE_PATH' })
  assert.throws(() => select({ path, license: 'licenses/y.md' }), { code: 'RESOURCE_PATH' })
})
