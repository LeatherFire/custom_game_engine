import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import { transform } from 'esbuild'

async function load(path) {
  const { code } = await transform(await readFile(path, 'utf8'), { loader:'ts', format:'esm' })
  return import('data:text/javascript,' + encodeURIComponent(code + '\n//# sourceURL=' + path))
}
const { createScene } = await load('ts/engine.ts')

// UI başlıkları sahne ve hassas konum komutlarının arasında da çözülebilmeli.
function unpack(data) {
  assert(data instanceof Float32Array)
  const out = []
  for (let i = 0; i < data.length;) {
    const code = data[i], op = code & ~16
    const start = i + 16 + ((code & 16) ? op === 6 ? 6 : 3 : 0)
    const end = start + data[i + 15]
    assert(end <= data.length)
    if (op === 32) {
      assert.equal(code, 32)
      assert(data.subarray(i + 1, i + 15).every(n => n === 0))
      const bytes = Uint8Array.from(data.subarray(start, end))
      assert(bytes.every((b, j) => b === data[start + j]))
      out.push(JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes)))
    } else out.push(code)
    i = end
  }
  return out
}

const click = (id, value = 1) => ({ id, value })
const tick = (frame, ...events) => unpack(frame(1 / 60, 0, 0, 0, 0, 0, 0, -1, -1, 0,
  undefined, JSON.stringify(events)))

test('UI02 · Türkçe iç içe öğeler, model yolu ve uzak konum tek paketi paylaşır', () => {
  const root = { id:'ağaç', kind:'panel', modal:true, anchor:'topRight', children:[
    { id:'ızgara', kind:'grid', columns:2, children:[
      { id:'düğme', kind:'button', text:'İğde 🍊' },
      { id:'ses', kind:'slider', value:0.3 },
    ] },
  ] }
  const snapshot = structuredClone(root)
  let ui
  const frame = createScene(scene => {
    ui = scene.ui
    scene.box({ position:[100_000, 0, 0] })
    ui.mount(root)
    scene.model('assets/ada.gltf')
    ui.theme('light')
    ui.pause(true)
  }, '{}')
  root.children[0].children[0].text = 'Değişti'
  root.children.length = 0
  assert.deepEqual(tick(frame), [0, 17, { op:'mount', node:snapshot }, 5,
    { op:'theme', theme:'light' }, { op:'pause', paused:true }])
  assert.equal(ui.paused, true)
  ui.theme('light')
  ui.pause(true)
  ui.set('düğme', { text:'İğde 🍊', hidden:false, disabled:false })
  ui.set('ses', { value:0.3 })
  assert.equal(frame(0).length, 0)
  ui.set('ses', { value:0.75, disabled:false, text:'Ölçü' })
  ui.set('ses', { value:0.75 })
  assert.deepEqual(tick(frame), [{ op:'set', id:'ses', patch:{ text:'Ölçü', value:0.75 } }])
})

test('UI02 · Duraklatmada yalnız eylemler çalışır, güncelleme ve karakter sürüşü bekler', () => {
  const seen = []
  const frame = createScene(scene => {
    const ui = scene.ui
    scene.character()
    ui.mount({ id:'ayarlar', kind:'column', children:[
      { id:'müzik', kind:'checkbox' }, { id:'oyna', kind:'button' },
    ] })
    ui.pause(true)
    ui.onAction(({ id, value }) => {
      seen.push(id)
      if (id === 'müzik') ui.set(id, { value })
      if (id === 'oyna' || id === '$escape') ui.pause(!ui.paused)
    })
    scene.onUpdate(() => seen.push('oyun'))
  }, '{}')
  // Daha önceki bir ekrandan gelen eylem yeni oyun kurulumuna sızmaz.
  assert(!tick(frame, click('oyna')).includes(15))
  assert.deepEqual(unpack(frame(1 / 60, 0, 0, 0, 0, 0, 8)), [])
  assert.deepEqual(seen, [])
  assert.deepEqual(tick(frame, click('müzik'), click('oyna')), [
    { op:'set', id:'müzik', patch:{ value:1 } }, { op:'pause', paused:false },
  ])
  assert.deepEqual(seen, ['müzik', 'oyna', 'oyun'])
  assert.deepEqual(unpack(frame(1 / 60, 0, 0, 0, 0, 0, 8)), [15])
  assert.deepEqual(tick(frame, click('$escape')), [{ op:'pause', paused:true }])
  assert.equal(seen.at(-1), '$escape')
  assert.deepEqual(tick(frame, click('oyna')), [{ op:'pause', paused:false }, 15])
})

test('UI02 · Silinen, kapatılan veya yeniden kullanılan kimlikler eski eylemi alamaz', () => {
  const seen = []
  let ui
  const frame = createScene(scene => {
    ui = scene.ui
    ui.mount({ id:'liste', kind:'list', children:[
      { id:'sil', kind:'button' }, { id:'ses', kind:'slider' },
      { id:'pasif', kind:'row', disabled:true, children:[{ id:'göl', kind:'button' }] },
    ] })
    ui.onAction(({ id }) => {
      seen.push(id)
      if (id === 'sil') {
        ui.remove('ses')
        ui.mount({ id:'ses', kind:'button' })
      }
    })
  }, '{}')
  tick(frame)
  tick(frame, click('göl'), click('sil'), click('ses'))
  assert.deepEqual(seen, ['sil'])
  ui.set('liste', { hidden:true })
  tick(frame, click('sil'), click('ses'))
  assert.deepEqual(seen, ['sil', 'ses'])
  ui.remove('liste')
  assert.throws(() => ui.set('göl', { hidden:false }))
  assert.doesNotThrow(() => ui.set('ses', { hidden:true }))
})

test('UI02 · Modal veya duraklama değişince eski hedefler ve Escape yeni ekrana geçmez', () => {
  const seen = []
  const frame = createScene(({ ui }) => {
    ui.mount({ id:'menü', kind:'panel', modal:true, children:[
      { id:'ayarlar', kind:'button' }, { id:'oyna', kind:'button' },
    ] })
    ui.mount({ id:'pencere', kind:'panel', modal:true, hidden:true, children:[
      { id:'kapat', kind:'button' }, { id:'ses', kind:'slider' },
    ] })
    ui.onAction(({ id }) => {
      seen.push(id)
      if (id === 'ayarlar') ui.set('pencere', { hidden:false })
      if (id === 'kapat') ui.set('pencere', { hidden:true })
      if (id === 'oyna') ui.pause(true)
    })
  }, '{}')
  tick(frame)
  tick(frame, click('ayarlar'), click('oyna'), click('$escape'))
  tick(frame, click('oyna'), click('ses'), click('kapat'), click('$escape'))
  tick(frame, click('oyna'), click('$escape'))
  assert.deepEqual(seen, ['ayarlar', 'ses', 'kapat', 'oyna'])
})

test('UI02 · Reddedilen karede kaldırılan pencere eski sırasına döner', () => {
  const seen = []
  const frame = createScene(({ ui }) => {
    ui.mount({ id:'alt', kind:'button', modal:true })
    ui.mount({ id:'üst', kind:'button', modal:true })
    ui.onAction(({ id }) => {
      if (id === '$escape') {
        ui.remove('alt')
        throw Error('İptal')
      }
      seen.push(id)
    })
  }, '{}')
  tick(frame)
  assert.throws(() => tick(frame, click('$escape')), /İptal/)
  tick(frame, click('alt'), click('üst'))
  assert.deepEqual(seen, ['üst'])
})

test('UI02 · Atılan paketin önbelleği sonraki karede değişiklikleri engellemez', () => {
  let fail = true, ui
  const frame = createScene(scene => {
    ui = scene.ui
    ui.mount({ id:'a', kind:'row', children:[{ id:'b', kind:'button' }] })
    ui.onAction(() => {
      ui.set('b', { text:'Yeni' })
      ui.remove('b')
      ui.mount({ id:'b', kind:'text' })
      ui.theme('light')
      ui.pause(true)
      if (fail) throw Error('Reddedildi')
    })
  }, '{}')
  tick(frame)
  assert.throws(() => tick(frame, click('b')), /Reddedildi/)
  assert.equal(ui.paused, false)
  fail = false
  assert.deepEqual(tick(frame, click('b')).map(c => c.op), ['set', 'remove', 'mount', 'theme', 'pause'])
})

test('UI02 · Bozuk ağaç, kimlik ve yama paket veya yarım kayıt bırakmaz', () => {
  let ui
  const frame = createScene(scene => { ui = scene.ui }, '{}')
  tick(frame)
  const label = { id:'a', kind:'text' }
  for (const id of ['', '  ad', 'a\nb', '$escape', 'Ö'.repeat(65), '\ud800', 7, null]) {
    assert.throws(() => ui.mount({ ...label, id }))
  }
  for (const fields of [
    { kind:'bilinmeyen' }, { hidden:'true' }, { disabled:1 }, { value:NaN }, { value:-1 },
    { text:'🌊'.repeat(2049) }, { children:[label] }, { height:0 }, { width:16385 }, { grow:101 },
    { columns:1.5 }, { columns:33 }, { gap:Infinity }, { padding:-1 }, { anchor:'east' }, { color:'red' },
  ]) assert.throws(() => ui.mount({ ...label, ...fields }))
  const list = { id:'liste', kind:'list' }
  assert.throws(() => ui.mount({ ...list, children:[label, label] }))
  assert.throws(() => ui.mount({ ...list, children:[{ ...label, modal:true }] }))
  assert.throws(() => ui.mount({ ...list, children:Array.from({ length:4096 }, (_, i) =>
    ({ ...label, id:String(i) })) }))
  assert.throws(() => ui.mount({ ...list, children:Array.from({ length:22 }, (_, i) =>
    ({ ...label, id:String(i), text:'\0'.repeat(8192) })) }))
  let root = label
  for (let i = 0; i < 32; i++) root = { ...list, id:String(i), children:[root] }
  assert.throws(() => ui.mount(root))
  assert.equal(frame(0).length, 0)
  ui.mount({ ...list, children:[label] })
  tick(frame)
  assert.throws(() => ui.mount(label))
  assert.throws(() => ui.pause(1))
  assert.throws(() => ui.theme('gri'))
  for (const patch of [null, [], { id:'b' }, { value:2 }, { hidden:0 }, { text:'x'.repeat(8193) }]) {
    assert.throws(() => ui.set('a', patch))
  }
  assert.equal(frame(0).length, 0)
})

test('UI02 · Fener Rotası ayarları, sıcak yenileme, üç hedef ve yeni oyun', async () => {
  const { default:start } = await load('scripts/ui/demo.ts')
  let frame = createScene(start, '{}')
  const state = () => JSON.parse(frame())
  const commands = tick(frame)
  const roots = commands.filter(c => c.op === 'mount').map(c => c.node)
  assert.deepEqual(roots.map(n => n.id), ['menu', 'hud', 'options'])
  assert(roots[1].children.some(n => n.kind === 'progress'))
  assert.equal(frame(1 / 60).length, 0)
  tick(frame, click('settings'))
  tick(frame, click('light'), click('speed', 0.75), click('route7'))
  assert.equal(state().route, 7)
  assert.equal(state().light, true)
  assert.equal(state().speed, 0.75)
  tick(frame, click('$escape'))
  assert.equal(state().options, false)
  tick(frame, click('settings'))
  tick(frame, click('route0'), click('back'))
  tick(frame, click('play'))
  for (const [tx, tz] of [[-0.1, 0.7], [1.6, -0.9], [-1.1, -0.9]]) {
    const score = state().score ?? 0
    for (let i = 0; i < 160 && (state().score ?? 0) === score; i++) {
      const { x, z } = state()
      const keys = (Math.abs(tx - x) < 0.04 ? 0 : tx > x ? 8 : 2) |
        (Math.abs(tz - z) < 0.04 ? 0 : tz > z ? 4 : 1)
      frame(1 / 60, i / 60, 0, 0, 0, 0, keys)
    }
    assert.equal(state().score, score + 1)
    if (!score) {
      tick(frame, click('pause'))
      const saved = frame()
      frame = createScene(start, saved)
      tick(frame)
      assert.equal(frame(), saved)
      assert.equal(frame(1 / 60, 0, 0, 0, 0, 0, 8).length, 0)
      tick(frame, click('play'))
    }
  }
  assert.equal(state().playing, false)
  assert.equal(frame(1 / 60).length, 0)
  tick(frame, click('play'))
  assert.equal(state().playing, true)
  assert.equal(state().score, 0)
  assert.equal(state().x, -1.5)
})
