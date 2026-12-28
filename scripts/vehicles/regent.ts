import type { Scene, Vec3, VehicleTelemetry, UiNode } from 'luma'

// Regent LX · 2001. All meshes, hinges, lamps, engine settings and mounting
// points live in main.luma.scene.json. This file owns only inputs and views.
const titles: Record<string, string> = {
  hood:'Kaput', trunk:'Bagaj', 'front-left':'Sol ön', 'front-right':'Sağ ön',
  'rear-left':'Sol arka', 'rear-right':'Sağ arka',
}
const shots = ['Alan', 'Takip', 'Kabin', 'Ön', 'Yan', 'Arka']
const limited = (x: number, low: number, high: number) => Math.max(low, Math.min(high, x))

export default function start(scene: Scene) {
  const main = scene.load('main')
  const sedan = main.vehicle('regent')
  const spec = main.node('regent').components.vehicle!
  const mount = spec.instruments?.steeringWheel?.pivot ?? [-.392,.262,-.541]
  const panels = (spec.panels ?? []).filter(p => p.angleDeg)
  const ui = scene.ui
  const buttons = (items: [string,string][], width: number): UiNode[] =>
    items.map(([id,text]) => ({ id, text, kind:'button', width }))
  const controls: UiNode[] = panels.map(p => ({
    id:'leaf-' + p.id, text:titles[p.id] ?? p.id, kind:'slider', value:0,
  }))
  ui.mount({ id:'dashboard', kind:'panel', anchor:'bottomLeft', width:280, padding:12, gap:3, children:[
    { id:'title', kind:'text', text:'REGENT LX    /    2001' },
    { id:'speed', kind:'heading', text:'0 km/sa     D1' },
    { id:'rev', kind:'progress', text:'675 rpm', value:0 },
    { id:'drive', kind:'text', text:'WASD  ·  Sol ok fren  ·  Sağ ok el freni' },
  ] })
  ui.mount({ id:'actions', kind:'panel', anchor:'bottomRight', width:305, padding:9, children:[
    { id:'toolbar', kind:'row', gap:6, children:buttons([
      ['camera','Kamera'],['panels','Paneller'],['reset','Sıfırla'],
    ],91) },
  ] })
  ui.mount({ id:'body', kind:'panel', anchor:'topRight', width:222, padding:10, gap:4, hidden:true, children:[
    { id:'head', kind:'text', text:'GÖVDE    /    AÇIKLIK' },
    ...controls,
    { id:'all', kind:'row', gap:6, children:[
      { id:'open', kind:'button', text:'Tümünü aç', width:110 },
      { id:'close', kind:'button', text:'Kapat', width:86 },
    ] },
  ] })

  let camera = 0, drawer = false, yaw = 0, rise = 0, scale = 1
  let lastShot = -1, lastSpeed = '', lastRpm = -1
  const exposureEV = main.node('camera').components.camera?.exposureEV ?? 0
  function setAll(value: number) {
    for (const panel of panels) {
      sedan.panel(panel.id, value)
      ui.set('leaf-' + panel.id,{value})
    }
  }
  function reset() {
    sedan.reset()
    setAll(0)
    camera=1
    yaw=rise=0
    scale=1
  }
  ui.onAction(({id,value}) => {
    if (id.startsWith('leaf-')) {
      sedan.panel(id.slice(5), value)
      ui.set(id, {value})
    } else if (id === 'panels') {
      drawer = !drawer
      ui.set('body', {hidden:!drawer})
    } else if (id === 'camera') {
      camera = camera % (shots.length-1) + 1
      yaw=rise=0
      scale=1
    } else if (id === 'open' || id === 'close') setAll(Number(id === 'open'))
    else if (id === 'reset') reset()
  })

  function lens(t: VehicleTelemetry, dt: number) {
    if (camera === 2) {
      const [a,b,c] = mount
      scene.camera({
        vehicle:sedan,
        position:[a,b+.302,c+.557],
        target:[a+Math.sin(yaw),b+.138-rise*.25,c+.557-Math.cos(yaw)],
        fov:limited(65*scale,41,83), look:'natural', exposureEV,
      })
      return
    }
    const lead = Math.min(dt, .1) - 1/120
    const [x,y,z] = t.position.map((p,i) => p+lead*t.velocity[i]!) as [number,number,number]
    const angle = Math.atan2(t.forward[0],-t.forward[2]) + yaw
    const chase = camera===1
    const orbit = angle + (camera===3 ? 2.51 : camera===4 ? Math.PI/2 : camera===5 ? -.42 : 0)
    const distance = (chase ? 7.37 : 8.64)*scale
    const position: Vec3 = [x-distance*Math.sin(orbit),y+(chase?1.97:1.18)+rise,z+distance*Math.cos(orbit)]
    const target: Vec3 = [x+(chase?2.14*t.forward[0]:0),y+(chase?.38:.19),z+(chase?2.14*t.forward[2]:0)]
    const fov = chase ? 41+Math.min(9,Math.abs(t.speed)*.25) : 24
    scene.camera({position, target, fov, controls:'manual', look:'natural', exposureEV})
  }

  scene.onUpdate(({input,dt}) => {
    const {x,y}=input.move
    const braking=input.axis<0
    sedan.drive({throttle:braking?0:-y, steer:x, brake:Number(braking), handbrake:input.axis>0})
    if (!camera && (x||y||input.dragging||input.zoom)) camera = x||y ? 1 : 3
    yaw+=input.orbitX
    rise=limited(rise+input.orbitY*3,-.84,4.2)
    scale=limited(scale+input.zoom*.14,.53,1.6)
    const t=sedan.telemetry
    if (!t) return
    if (t.position[1]<-8) { reset(); return }
    if (camera) lens(t,dt)
    const gear=t.gear<0?'R':t.gear?'D'+t.gear:'N'
    const kmh=Math.round(Math.abs(t.speed)*3.6)+' km/sa     '+gear
    const rev=10*Math.round(t.rpm/10)
    if (camera!==lastShot) {
      ui.set('title',{text:'REGENT LX    /    '+shots[camera]})
      lastShot=camera
    }
    if (kmh!==lastSpeed) {
      ui.set('speed',{text:kmh})
      lastSpeed=kmh
    }
    if (rev!==lastRpm) {
      ui.set('rev',{text:rev+' rpm',value:Math.min(1,rev/(spec.engine?.maxRpm ?? 5750))})
      lastRpm=rev
    }
  })
}
