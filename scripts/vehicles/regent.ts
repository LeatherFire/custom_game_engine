import type { Scene, Vec3, VehicleTelemetry, UiNode } from 'luma'
import { hints } from './hints'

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
    { id:'drive', kind:'text', text:'' },
  ] })
  ui.mount({ id:'actions', kind:'panel', anchor:'bottomRight', width:338, padding:9, children:[
    { id:'toolbar', kind:'row', gap:6, children:buttons([
      ['camera','Kamera'],['panels','Paneller'],['reset','Sıfırla'],
    ],102) },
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
  let lastShot = -1, lastSpeed = '', lastRpm = -1, lastTemp = -1
  const style = main.node('camera').components.camera?.style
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
  ui.onAction(({id,value})=>perform(id,value))
  function perform(id:string,value=0) {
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
  }

  function lens(t: VehicleTelemetry) {
    if (camera === 2) {
      const [a,b,c] = mount
      scene.camera({
        vehicle:sedan,
        position:[a,b+.302,c+.557],
        target:[a+Math.sin(yaw),b+.138-rise*.25,c+.557-Math.cos(yaw)],
        fov:limited(65*scale,41,83), look:'natural', style, exposureEV,
      })
      return
    }
    const chase = camera===1
    const orbit = yaw + (camera===3 ? 2.51 : camera===4 ? Math.PI/2 : camera===5 ? -.42 : 0)
    const distance = (chase ? 7.37 : 8.64)*scale
    const position: Vec3 = [-distance*Math.sin(orbit),(chase?1.97:1.18)+rise,distance*Math.cos(orbit)]
    const target: Vec3 = chase ? [2.14*Math.sin(orbit),.38,-2.14*Math.cos(orbit)] : [0,.19,0]
    const fov = chase ? 41+Math.min(9,Math.abs(t.speed)*.25) : 24
    scene.camera({vehicle:sedan, horizon:true, position, target, fov, look:'natural', style, exposureEV})
  }

  const hotkeys=['reset','camera']
  let showHints = true
  scene.onUpdate(({input})=>{
    if (showHints) {
      hints(input, ui, false)
      showHints = false
    }
    for(const key of hotkeys) if(input.pressed(key)) perform(key)
    const x=input.value('steer'), y=-input.value('throttle')
    const brake=input.value('brake')
    sedan.drive({throttle:brake?0:-y,steer:x,brake,handbrake:input.held('handbrake')})
    // Let the document's own orbit handle the opening shot until driving.
    if (!camera && (x||y)) camera = 1
    if (camera) {
      yaw+=input.orbitX/320
      rise=limited(rise+input.orbitY*3/320,-.84,4.2)
      scale=limited(scale*Math.exp(input.zoom*.001),.53,1.6)
    }
    const t=sedan.telemetry
    if (!t) return
    if (t.position[1]<-8) { reset(); return }
    if (camera) lens(t)
    const gear=t.gear<0?'R':t.gear?'D'+t.gear:'N'
    const loss=t.damage?.hits?'   %'+Math.round(t.damage.amount*100):''
    const kmh=t.damage?.disabled?'Motor durdu · Sıfırla':Math.round(Math.abs(t.speed)*3.6)+' km/sa     '+gear+loss
    const rev=10*Math.round(t.rpm/10)
    if (camera!==lastShot) {
      ui.set('title',{text:'REGENT LX    /    '+shots[camera]})
      lastShot=camera
    }
    if (kmh!==lastSpeed) {
      ui.set('speed',{text:kmh})
      lastSpeed=kmh
    }
    const thermal=t.damage?.systems
    const temp=thermal?Math.floor(thermal.temperatureC):0
    if (rev!==lastRpm || temp!==lastTemp) {
      const heat=temp?'   ·   '+(temp>=108?'Hararet ':'')+temp+' °C':''
      lastTemp=temp
      ui.set('rev',{text:rev+' rpm'+heat,value:Math.min(1,rev/(spec.engine?.maxRpm ?? 5750))})
      lastRpm=rev
    }
  })
}
