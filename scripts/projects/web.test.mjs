import assert from 'node:assert/strict'
import { resolveObjectURL } from 'node:buffer'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { setImmediate } from 'node:timers/promises'
import { runInNewContext } from 'node:vm'
import { transform } from 'esbuild'

// Yalnız tarayıcı olaylarını ve dil sınırını sınar. Gerçek WebGPU deneyi ayrı.
const source = readFileSync(new URL('../../web/project/player.js', import.meta.url), 'utf8')
const {code} = await transform(source, {
  format:'cjs', supported:{'dynamic-import':false},
  define:{'import.meta.url':'"https://example.invalid/oyun/player.js"'},
})

async function start(dev) {
  const events = {}, canvas = {clientWidth:200, clientHeight:100}, status = {hidden:false}
  const addEventListener = (name, callback) => { events[name] = callback }
  const document = {
    documentElement:{hasAttribute:name => dev && name === 'data-dev'},
    body:{dataset:{}}, querySelector:name => name === 'canvas' ? canvas : status, addEventListener,
  }
  const calls = [], modules = [], paths = [], audio = [], errors = []
  const engine = {
    pick:(x,y) => x + '/' + y, enable_audio:() => audio.push('start'),
    pause_audio:hidden => audio.push(hidden), tick() {}, next_asset() {}, next_region() {}, next_sound() {},
  }
  const update = (...args) => { calls.push(args); return new Float32Array() }
  let step, script
  runInNewContext(code, {
    navigator:{gpu:{}}, document, addEventListener, devicePixelRatio:2, URL, Blob, setTimeout, clearTimeout,
    requestAnimationFrame:fn => { step = fn }, console:{error:e => errors.push(String(e))},
    fetch:url => { paths.push(url.pathname); return {ok:true,text:() => '__game.default;'} },
    engineFrame:update,
    require(name) {
      if (name.startsWith('blob:')) {
        script = resolveObjectURL(name).text()
        return () => update
      }
      modules.push(name)
      if (name === './luma.js') return {__esModule:true,default() {},create_engine:() => engine}
      if (name === './host.js' && dev) return {}
      throw Error(name)
    },
  })
  await setImmediate()
  assert.deepEqual(errors, [])
  return {canvas, events, document, calls, audio, errors, paths, modules, script:await script, frame:t => step(t)}
}

test('J01 · Üretim tek paketi alt dizinden alır ve geliştirme izleyicisini açmaz', async () => {
  const page = await start(false)
  page.frame(0)
  page.frame(500)
  assert.deepEqual(page.modules, ['./luma.js'])
  assert.deepEqual(page.paths, ['/oyun/game.js'])
  assert.equal(page.script, '__game.default;\nexport default __game.default')
  assert.equal(page.document.body.dataset.ready, 'true')
  assert.equal(page.calls[0][1], 0)
  assert.equal(page.calls[1][0], 0.1)
  assert.deepEqual(page.audio, [])
  assert.deepEqual(page.errors, [])
})

test('J01 · Geliştirme kısa tuşu ve tıklamayı bir kareye taşır, gizlenince sesi duraklatır', async () => {
  const {modules, events, canvas, document, calls, audio, frame, errors} = await start(true)
  assert.deepEqual(modules, ['./luma.js','./host.js'])
  events.keydown({code:'KeyW',preventDefault(){}})
  events.keyup({code:'KeyW'})
  const point = {isPrimary:true,button:0,pointerId:1,clientX:100,clientY:25}
  canvas.onpointerdown(point)
  canvas.onpointerup(point)
  canvas.onpointermove({...point,clientX:150})
  frame(0)
  frame(16)
  assert.deepEqual(calls[0].slice(6), [1,0.5,0.25,1,'0.5/0.25'])
  assert.deepEqual(calls[1].slice(6), [0,0.75,0.25,0,undefined])
  document.hidden = true
  events.visibilitychange()
  frame(32)
  document.hidden = false
  events.visibilitychange()
  assert.equal(calls.length, 2)
  assert.deepEqual(audio, ['start','start',true,false])
  assert.deepEqual(errors, [])
})
