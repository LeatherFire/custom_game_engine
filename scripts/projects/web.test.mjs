import assert from 'node:assert/strict'
import { resolveObjectURL } from 'node:buffer'
import test from 'node:test'
import { setImmediate } from 'node:timers/promises'
import { fileURLToPath } from 'node:url'
import { runInNewContext } from 'node:vm'
import { build } from 'esbuild'

// Yalnız tarayıcı olaylarını ve dil sınırını sınar. Gerçek WebGPU deneyi ayrı.
async function player(language, actions=null) {
  const entry = fileURLToPath(new URL('../../web/'+language+'/player.js', import.meta.url))
  const result = await build({
    entryPoints:[entry], bundle:true, write:false, external:['./game.js','./luma.js','./host.js'],
    format:'cjs', supported:{'dynamic-import':false},
    define:{__LUMA_INPUT__:JSON.stringify(actions),'import.meta.url':'"https://example.invalid/oyun/player.js"'},
  })
  return result.outputFiles[0].text
}
const ts = await player('project'), rust = await player('rust')

async function start(dev, ui={}, code=ts, store) {
  const events = {}, canvas = {clientWidth:200, clientHeight:100, hasPointerCapture:()=>false}, status = {hidden:false}
  const addEventListener = (name, callback) => { events[name] = callback }
  const document = {
    documentElement:{dataset:store?{gameId:'game-1'}:undefined,hasAttribute:name => dev && name === 'data-dev'},
    body:{dataset:{}}, querySelector:name => name === 'canvas' ? canvas : status, addEventListener,
  }
  const calls = [], modules = [], paths = [], audio = [], errors = []
  const engine = {
    pick:(x,y) => x + '/' + y, enable_audio:() => audio.push('start'),
    pause_audio:hidden => audio.push(hidden), tick() {}, next_asset() {}, next_region() {}, next_sound() {},
    character_frame() {}, take_checkpoint() {},
    ui_active:()=>false, ui_paused:()=>false, ui_modal:()=>false, ui_scale() {}, ui_events() {},
    tick_rust:(...args) => calls.push(args), ...ui,
  }
  const update = (...args) => { calls.push(args); return new Float32Array(store ? 16 : 0) }
  let step, script
  const globals = {
    navigator:{gpu:{}}, document, addEventListener, devicePixelRatio:2, URL, Blob, setTimeout, clearTimeout,
    requestAnimationFrame:fn => { step = fn }, console:{error:e => errors.push(String(e))},
    fetch:url => { paths.push(url.pathname); return {ok:true,text:() => '__game.default;'} },
    engineFrame:update, localStorage:store, TextEncoder,
    require(name) {
      if (name.startsWith('blob:')) {
        script = resolveObjectURL(name).text()
        return (_state,_slot,initial) => { if (store) store.initial=initial; return update }
      }
      modules.push(name)
      if (name === './luma.js') return Object.assign(() => {}, {create_engine:() => engine})
      if (name === './game.js') return Object.assign(() => {}, {start:() => engine})
      if (name === './host.js' && dev) return {}
      throw Error(name)
    },
  }
  runInNewContext(code, globals)
  await setImmediate()
  assert.deepEqual(errors, [])
  return {canvas, events, document, calls, audio, errors, paths, modules, script:await script, frame:t => step(t), globals}
}

test('U05 · Poz ve kayıt sonucu bir sonraki pakete gider, başarısız çizim kayıt yazmaz', async () => {
  const applied=[]
  let n=0
  const store={
    getItem:key=>key==='luma.save.v1.game-1'?'{"n":1}':null,
    setItem:(key,value)=>{ if(value==='{}') throw Error('quota'); applied.push([key,value]) },
    removeItem:key=>applied.push([key,null]),
  }
  const page=await start(false,{
    character_frame:()=>'[5,4,3,2,true]',
    take_checkpoint:()=>['{"n":2}','{}','',undefined,'{"n":3}'][n++],
    tick(){ if(n===4) throw Error('render failed') },
  },ts,store)
  for(let i=0;i<5;i++) page.frame(i*16)
  assert.equal(store.initial,'{"n":1}')
  assert.deepEqual(page.calls.map(c=>c[13]),[undefined,'ok','error','ok',undefined])
  assert(page.calls.every(c=>c[12]==='[5,4,3,2,true]'))
  assert.deepEqual(applied,[['luma.save.v1.game-1','{"n":2}'],['luma.save.v1.game-1',null]])
  assert.equal(n,4)
  assert.match(page.errors.at(-1),/render failed/)
})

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
  assert.deepEqual(calls[0].slice(6), [1,0.5,0.25,1,'0.5/0.25',undefined])
  assert.deepEqual(calls[1].slice(6), [0,0.75,0.25,0,undefined,undefined])
  document.hidden = true
  events.visibilitychange()
  frame(32)
  document.hidden = false
  events.visibilitychange()
  assert.equal(calls.length, 2)
  assert.deepEqual(audio, ['start','start',true,false])
  assert.deepEqual(errors, [])
})

const point = (x=20,y=25) => ({isPrimary:true,button:0,pointerId:1,clientX:x,clientY:y,buttons:1})
const key = (code, shiftKey=false) => ({code, shiftKey, preventDefault(){ this.handled = true }})

for (const [lang,code] of [['TS',ts],['Rust',rust]]) {
  test('UI02 · '+lang+' menüsü açıkken sekmeye dönüş süre ve giriş biriktirmez', async () => {
    let paused = true
    const timers = new Map()
    const visibility = []
    const {events, document, globals, calls, frame, errors} = await start(false, {
      ui_active:()=>true, ui_paused:()=>paused, ui_modal:()=>paused,
      ui_key:()=>false, ui_pointer:()=>false,
      pause_audio:hidden => visibility.push(hidden), suspend_audio:()=>visibility.push('askı'),
    },code)
    // Gerçek zamana bağlı kalmadan kısa ve uzun gizlenme yollarını dene.
    globals.setTimeout = (fn,ms) => { timers.set(fn,ms); return fn }
    globals.clearTimeout = id => { timers.delete(id) }
    const hide = hidden => {
      document.hidden = hidden
      events.visibilitychange()
    }
    frame(0)
    events.keydown(key('KeyW'))
    hide(true)
    frame(1000)
    assert.equal(timers.size,1)
    const [[suspend,delay]] = timers
    assert.equal(delay,200)
    timers.delete(suspend)
    suspend()
    hide(false)
    frame(8000)
    // İkinci kısa gizlenmenin zamanlayıcısı görünürlükte iptal edilir.
    hide(true)
    frame(8010)
    hide(false)
    assert.equal(timers.size,0)
    frame(8050)
    paused = false
    frame(9000)
    frame(9016)
    assert.deepEqual(visibility,[true,'askı',false,true,false])
    assert.deepEqual(calls.map(c=>c[0]),[0,0,0,0,0.016])
    if (code===ts) assert.deepEqual(calls.map(c=>c[1]),[0,0,0,0,0])
    for (const call of calls) assert.equal(call[code===ts ? 6 : 5],0)
    assert.deepEqual(errors,[])
  })

  test('UI02 · '+lang+' web oyuncusu tıklama, sürükleme ve kaydırmayı arayüze verir', async () => {
    const pointers = [], scales = [], keys = []
    let picks = 0
    const {canvas, events, calls, frame, globals, errors} = await start(false, {
      ui_active:()=>true,
      ui_scale:s => scales.push(s),
      ui_pointer:(event,x,y,delta) => { pointers.push([event,x,y,delta]); return x < 100 },
      ui_key:(code,shift) => { keys.push([code,shift]); return code==='Tab' },
      pick:()=>{ picks++ },
    },code)
    const game = () => calls.at(-1).slice(code===ts ? 2 : 1,code===ts ? 10 : 9)
    const idle = [0,0,0,0,0,-1,-1,0]
    canvas.onpointerdown(point())
    canvas.onpointerup(point())
    canvas.onwheel({...point(),deltaMode:1,deltaY:2,preventDefault(){}})
    frame(0)
    assert.deepEqual(game(),idle)
    assert.deepEqual(pointers, [['down',40,50,0],['up',40,50,0],['scroll',40,50,64]])
    canvas.onpointerdown(point())
    canvas.onpointermove(point(155))
    canvas.onpointerup(point(155))
    frame(16)
    assert.deepEqual(game(),idle)
    canvas.onpointerdown(point(155))
    canvas.onpointermove(point())
    canvas.onpointerup(point())
    frame(32)
    assert.deepEqual(game(),idle)
    const tab = key('Tab',true)
    events.keydown(tab)
    assert.ok(tab.handled)
    assert.deepEqual(keys, [['Tab',true]])
    canvas.onpointerdown(point(155))
    globals.devicePixelRatio = 1.5
    frame(48)
    canvas.onpointerup(point(155))
    canvas.onpointermove(point())
    frame(64)
    assert.deepEqual(game(),idle)
    assert.deepEqual(scales,[2,1.5])
    assert.deepEqual(pointers.at(-1),['move',30,37.5,0])
    assert.equal(picks,0)
    canvas.onpointerdown(point(150))
    canvas.onpointerup(point(150))
    frame(80)
    assert.deepEqual(game(),[0,0,0,0,0,0.75,0.25,1])
    assert.equal(picks,code===ts ? 1 : 0)
    assert.deepEqual(errors,[])
  })

  test('UI02 · '+lang+' duraklatmada girdi ve süre birikmez, Escape ve odak kaybı işlenir', async () => {
    let paused = false, pending
    const pointers = []
    const {canvas, events, calls, frame, errors} = await start(false, {
      ui_active:()=>true, ui_paused:()=>paused, ui_modal:()=>paused,
      ui_pointer:event => { pointers.push(event); return false },
      ui_key:code => {
        if (code!=='Escape') return false
        pending = '[{"id":"$escape","value":1}]'
        return true
      },
      ui_events:()=>{ const value=pending; pending=undefined; return value },
    },code)
    events.keydown(key('KeyW'))
    frame(0)
    const escape = key('Escape')
    events.keydown(escape)
    assert.ok(escape.handled)
    paused = true
    frame(16)
    if (code===ts) assert.equal(calls[1][11],'[{"id":"$escape","value":1}]')
    canvas.onpointerdown(point())
    canvas.onpointerup(point())
    events.keydown(key('KeyD'))
    frame(9000)
    if (code===ts) assert.equal(calls[2][11],undefined)
    events.blur()
    assert.ok(pointers.includes('blur'))
    paused = false
    frame(18000)
    frame(18016)
    assert.deepEqual(calls.slice(2).map(c=>c[0]),[0,0,0.016])
    if (code===ts) assert.deepEqual(calls.slice(1).map(c=>c[1]),[1/60,1/60,1/60,1/60])
    for(const call of calls.slice(1)) {
      assert.deepEqual(call.slice(code===ts ? 2 : 1,code===ts ? 10 : 9),[0,0,0,0,0,-1,-1,0])
    }
    assert.deepEqual(errors,[])
  })
}

test('U05 · web kayıtları oyun kimliğine göre ayrılır, izin ve kota hataları oyunu durdurmaz', async () => {
  const {checkpoint}=await import('../../web/project/checkpoint.js')
  const {projectPort}=await import('./run.mjs')
  const map=new Map()
  const data={getItem:k=>map.get(k)??null,setItem:(k,v)=>map.set(k,v),removeItem:k=>map.delete(k)}
  const a=checkpoint('game-a',()=>data),b=checkpoint('game-b',()=>data)
  assert.notEqual(projectPort('game-a'),projectPort('game-b'))
  assert.equal(projectPort('game-a'),projectPort('game-a'))
  assert.equal(checkpoint('../a'),undefined)
  assert.equal(a.read(),'')
  assert.equal(a.commit('{"n":4}'),'ok')
  assert.equal(a.read(),'{"n":4}')
  assert.equal(b.read(),'')
  const denied=checkpoint('game-a',()=>{throw Error('blocked')})
  assert.equal(denied.read(),undefined)
  assert.equal(denied.commit('{}'),'error')
  const full=checkpoint('game-a',()=>({...data,setItem(){throw Error('quota')}}))
  assert.equal(full.commit('{}'),'error')
  assert.equal(a.read(),'{"n":4}')
  assert.equal(a.commit(''),'ok')
  assert.equal(map.size,0)
  map.set('luma.save.v1.game-a','ğ'.repeat(8193))
  assert.equal(a.read(),'invalid')
})

test('U06 · iki web oyuncusunda tuş birleştirme, ölü bölgeye girdi ve kopan kumanda', async () => {
  const map={turn:[{source:'KeyA',scale:-1},{source:'PadLeftX',deadZone:.12}],gas:[{source:'KeyW'},{source:'PadRightTrigger'}]}
  for (const host of ['project','rust']) {
    const keys=[],pads=[]
    let reset=0,bound,sent=false
    const page=await start(false,{
      bind_input(data){bound=JSON.parse(data)},
      reset_actions(){reset++},
      action_key(code,down){keys.push([code,down]); return true},
      gamepad(values){pads.push([...values])},
      action_frame:()=>'{"gas":[1,1]}',
      binding_update(){if(!sent){sent=true;return JSON.stringify(map)}},
    },await player(host,map))
    assert.deepEqual(bound,map)
    const pad={mapping:'standard',connected:true,axes:[-.04,.2,-.3,.6],buttons:[]}
    pad.buttons[7]={value:.95}
    page.document.hasFocus=()=>true
    page.globals.navigator.getGamepads=()=>[null,{...pad,mapping:'',axes:[1]},pad]
    const key=code=>({code,preventDefault(){}})
    page.events.keydown(key('KeyW'))
    page.events.keydown(key('KeyA'))
    page.events.keydown({...key('KeyA'),repeat:true})
    page.frame(0)
    assert(Math.abs(pads[0][7]-.95)<1e-6)
    assert(Math.abs(pads[0][17]+.04)<1e-6)
    assert.equal(page.calls[0][host==='rust'?5:6],3)
    if (host==='project') {
      assert.equal(page.calls[0][14],'{"gas":[1,1]}')
      assert.deepEqual(JSON.parse(page.calls[0][15]),map)
    }
    pad.connected=false
    page.events.keyup(key('KeyA'))
    page.frame(16)
    assert(pads[1].every(n=>n===0))
    if(host==='project')assert.equal(page.calls[1][15],undefined)
    assert.equal(page.calls[1][host==='rust'?5:6],1)
    assert.deepEqual(keys,[['KeyW',true],['KeyA',true],['KeyA',false]])
    page.events.blur()
    assert.equal(reset,1)
    assert.deepEqual(page.errors,[])
  }
})

test('J01 · a compiled Rust library needs the browser entry to publish',async()=>{
  const {checkRustEntry}=await import('./build.mjs')
  // (module (func (export "start"))) and a valid module without a game export.
  const magic=[0,97,115,109,1,0,0,0]
  const fixture=Uint8Array.from([...magic,1,4,1,96,0,0,3,2,1,0,
    7,9,1,5,...Buffer.from('start'),0,0,10,4,1,2,0,11])
  checkRustEntry(fixture)
  assert.throws(()=>checkRustEntry(Uint8Array.from(magic)),/start\(canvas\)/)
  fixture[22]=120
  assert.throws(()=>checkRustEntry(fixture),/start\(canvas\)/)
})
