import type { Scene, UiNode } from 'luma'

// Her rota başka bir noktadan başlar. Sonraki hedef üç durak ileridedir.
const routes = ['Poyraz', 'Gündoğusu', 'Keşişleme', 'Kıble', 'Lodos', 'Günbatısı', 'Karayel', 'Yıldız']
const stops = [
  [-0.1, 0.7], [0.8, 1.2], [1.8, 0.4], [1.6, -0.9],
  [0.4, -1.1], [-0.4, -0.4], [-1.1, -0.9], [-1.9, 0],
] as const

function button(id: string, text: string): UiNode {
  return { id, kind:'button', text }
}

function pier(scene: Scene) {
  scene.sun({ direction:[-3.2, 4, 2.4] })
  scene.camera({ position:[0.32, 4.55, 7.5], target:[0.32, 0.76, 0], fov:37 })
  scene.ground({ color:'#245866', metallic:0.16, roughness:0.33 })
  scene.box({ position:[0, 0.11, 0], size:[5.6, 0.22, 3.92], color:'#533d31' })
  for (let i = 0; i < 12; i++) {
    scene.box({ position:[0, 0.265, (i - 5.5) * 0.32], size:[5.52, 0.09, 0.308],
      color:i % 2 ? '#d6b586' : '#dec092' })
  }
  for (const x of [-2.71, 2.71]) for (const z of [-1.9, 1.9]) {
    scene.box({ position:[x, 0.25, z], size:[0.24, 0.5, 0.24], color:'#654536' })
    scene.box({ position:[x, 0.52, z], size:[0.26, 0.04, 0.26], color:'#dfae59', metallic:0.76 })
  }
  scene.model('assets/lamp.gltf', { position:[-1.85, 0.31, -1.55], size:0.074 })
}

export default function start(scene: Scene) {
  const { state, ui } = scene
  let x = Number(state.x ?? -1.5), z = Number(state.z ?? 0.7)
  let score = Number(state.score ?? 0), route = Number(state.route ?? 0)
  let speed = Number(state.speed ?? 0.5)
  let playing = !!state.playing, options = !!state.options
  const target = () => stops[(route + Math.min(score, 2) * 3) % stops.length]!
  const counter = () => 'Küpler   ' + score + ' / 3'
  const routeName = () => 'Rota  ·  ' + routes[route]
  const title = () => score === 3 ? 'Rota tamamlandı' : state.began ? 'Mola' : 'Fener Rotası'
  const playLabel = () => score === 3 ? 'Tekrar oyna' : state.began ? 'Devam et' : 'Başla'

  pier(scene)
  const ball = scene.sphere({ position:[x, 0.67, z], size:0.72 })
  const tile = scene.box({ size:[0.77, 0.035, 0.77], color:'#057f91', yaw:Math.PI / 4 })
  const cube = () => scene.box({ size:0.33, color:'#ffbb32', metallic:0.68, roughness:0.24 })
  let coin = cube()
  function place() {
    const [tx, tz] = target()
    tile.set({ position:[tx, 0.328, tz] })
    coin.set({ position:[tx, 0.67, tz], yaw:0.55 })
  }
  place()
  if (score === 3) coin.remove()

  // Aynı düğme bileşeni menüde, kaydırılan rota listesinde ve oyunda kullanılır.
  ui.theme(state.light ? 'light' : 'dark')
  ui.mount({ id:'menu', kind:'panel', width:352, gap:14, anchor:'bottomRight',
    modal:true, hidden:playing, children:[
      { id:'title', kind:'heading', text:title() },
      { id:'task', kind:'text', text:'WASD ile küreyi sür, üç altın küpü topla.' },
      { id:'routeName', kind:'text', text:routeName() },
      { id:'buttons', kind:'grid', columns:2, gap:10, children:[
        button('play', playLabel()), button('settings', 'Ayarlar'),
      ] },
    ] })
  ui.mount({ id:'hud', kind:'panel', width:212, anchor:'topRight', padding:16,
    hidden:!playing, children:[
      { id:'counter', kind:'heading', text:counter() },
      { id:'progress', kind:'progress', text:routes[route], value:score / 3 },
      button('pause', 'Duraklat'),
    ] })
  ui.mount({ id:'options', kind:'panel', width:360, padding:20, modal:true, hidden:!options, children:[
    { id:'settingsTitle', kind:'heading', text:'Ayarlar' },
    { id:'light', kind:'checkbox', text:'Açık tema', value:state.light ? 1 : 0 },
    { id:'speed', kind:'slider', text:'Küre hızı', value:speed },
    { id:'chosen', kind:'text', text:routeName() },
    { id:'routes', kind:'list', height:148, children:routes.map((name, i) => button('route' + i, name)) },
    button('back', 'Kapat'),
  ] })
  ui.pause(!playing)

  function showGame(run: boolean) {
    playing = state.playing = run
    ui.pause(!run)
    ui.set('menu', { hidden:run })
    ui.set('hud', { hidden:!run })
    ui.set('title', { text:title() })
    ui.set('play', { text:playLabel() })
  }
  function record(n: number) {
    score = state.score = n
    ui.set('counter', { text:counter() })
    ui.set('progress', { value:score / 3 })
  }
  ui.onAction(({ id, value }) => {
    if (id === 'settings' || id === 'back' || (id === '$escape' && options)) {
      options = state.options = id === 'settings'
      ui.set('options', { hidden:!options })
    } else if (id === 'light') {
      state.light = value === 1
      ui.set(id, { value })
      ui.theme(state.light ? 'light' : 'dark')
    } else if (id === 'speed') {
      speed = state.speed = value
      ui.set(id, { value })
    } else if (id.startsWith('route')) {
      route = state.route = Number(id.slice(5))
      ui.set('chosen', { text:routeName() })
      ui.set('routeName', { text:routeName() })
      ui.set('progress', { text:routes[route] })
      if (score < 3) place()
    } else if (id === 'play') {
      if (score === 3) {
        record(0)
        coin = cube()
        x = -1.5
        z = 0.7
        place()
      }
      state.began = true
      showGame(true)
    } else if (id === 'pause' || (id === '$escape' && state.began && score < 3)) {
      showGame(!playing)
    }
  })
  scene.onUpdate(({ input, dt, time }) => {
    const step = dt * (1.5 + speed * 3)
    x = state.x = Math.max(-2.33, Math.min(2.33, x + input.move.x * step))
    z = state.z = Math.max(-1.04, Math.min(1.48, z + input.move.y * step))
    ball.set({ position:[x, 0.67, z] })
    const [tx, tz] = target()
    coin.set({ yaw:time * 1.8 + 0.55 })
    if (Math.hypot(x - tx, z - tz) > 0.43) return
    record(score + 1)
    if (score < 3) place()
    else {
      coin.remove()
      showGame(false)
    }
  })
}
