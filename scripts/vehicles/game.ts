import type { Scene, VehicleTelemetry } from 'luma'
import { hints } from './hints'

// The document owns the geometry, physics and spawn transforms.
export default function start(scene: Scene) {
  const level = scene.load('main')
  const cars = [level.vehicle('coupe'), level.vehicle('kora')] as const
  const names = ['Vela GT', 'Kora 4×4'] as const
  const specs = ['coupe','kora'].map(id => level.node(id).components.vehicle!)
  const limits = specs.map(v => v.transmission?.automatic === false ? (v.transmission.ratios?.length ?? 6) : 0)
  const gears = [1, 1]
  let pick: 0 | 1 = 0
  let parking: 0 | 1 | undefined
  const views = ['Grid', 'Takip', 'Kaput', 'Yukarıdan', 'Teker', 'Dış çekim']
  let camera = 0, previousView = ''
  const lens = level.node('camera').components.camera
  const optics = { controls:'manual', style:lens?.style, exposureEV:lens?.exposureEV ?? 0,
    look:lens?.natural ? 'natural' : undefined } as const
  let yaw = 0, height = 1.86, distance = 6.85, last = '', lastRpm = -1, lastTemp = -1
  const ui = scene.ui
  ui.mount({id:'dash',kind:'panel',anchor:'bottomLeft',width:280,gap:3,padding:11,children:[
    {id:'name',kind:'text',text:names[pick]},
    {id:'speed',kind:'heading',text:'0 km/h    D1'},
    {id:'tach',kind:'progress',text:'970 rpm',value:0},
    {id:'road',kind:'text',text:''},
  ]})
  ui.mount({id:'actions',kind:'panel',anchor:'bottomRight',width:338,padding:9,children:[
    {id:'buttons',kind:'row',gap:6,children:[
      {id:'change',kind:'button',width:102,text:'Araç'},
      {id:'camera',kind:'button',width:102,text:'Kamera'},
      {id:'reset',kind:'button',width:102,text:'Sıfırla'},
    ]},
  ]})
  ui.mount({id:'manual',kind:'panel',anchor:'topRight',width:222,padding:9,hidden:!limits[pick],children:[
    {id:'shifts',kind:'row',gap:6,children:[
      {id:'down',kind:'button',width:96,text:'-  Vites'},
      {id:'up',kind:'button',width:96,text:'+  Vites'},
    ]},
  ]})
  ui.onAction(({id})=>perform(id))
  function cut(view:number) {
    camera = view
    yaw = 0
    height = 1.86
    distance = 6.85
  }
  function perform(id:string) {
    if(id==='up'||id==='down') {
      gears[pick] = Math.max(-1, Math.min(limits[pick]!, gears[pick]!+(id==='up'?1:-1)))
    }
    if(id==='change') {
      parking=pick
      cars[pick].drive({brake:1,handbrake:true})
      pick = pick === 0 ? 1 : 0
      lastRpm=-1
      ui.set('manual',{hidden:!limits[pick]})
      cut(1)
    }
    if(id==='reset') { cars[pick].reset(); gears[pick]=1; cut(1) }
    if(id==='camera') cut(camera % 5 + 1)
  }
  function view(t: VehicleTelemetry) {
    if(camera===2) {
      const [,bodyHeight,length] = specs[pick]!.size ?? [1.84,.86,4.32]
      const b=.78*bodyHeight, c=-.24*length
      scene.camera({vehicle:cars[pick], position:[0,b,c], target:[22*Math.sin(yaw),b-22*(.06+(height-1.86)*.25),c-22*Math.cos(yaw)],
        ...optics, fov:Math.min(83,Math.max(41,65*distance/6.85))})
      return
    }
    if(camera===4) {
      // Use the mount on the body so suspension travel stays visible.
      const w=specs[pick]!.wheels?.at(-1)
      const [a,b,c]=w?.center ?? [.825,-.25,1.32]
      const radius=w?.radius ?? .35, open=(w?.drop ?? .14)>radius*.4
      const side=a<0?-1:1, end=c<0?-1:1
      const azimuth=yaw+(open?.118:1.104), range=distance/6.85*radius*4.51
      scene.camera({vehicle:cars[pick],
        position:[a+side*range*Math.sin(azimuth), b+radius*(.37+(height-1.86)*.85), c+end*range*Math.cos(azimuth)],
        target:[a-(open?side*.76*radius:0),b+.31*radius,c], ...optics, fov:38})
      return
    }
    // Exterior cameras follow the car with a level horizon.
    const angle = yaw + (camera===5 ? 2.46 : 0)
    const dx = Math.sin(angle), dz = -Math.cos(angle)
    if(camera===5) {
      const d=distance*(specs[pick]!.size?.[2] ?? 4.32)/3.83
      scene.camera({vehicle:cars[pick],horizon:true,position:[-d*dx,height-.64,-d*dz],target:[0,.05,0], ...optics,fov:23.5})
      return
    }
    const d = camera===3 ? 10.3*distance/6.85 : distance
    const h = camera===3 ? 13.7+3*(height-1.86) : height
    scene.camera({vehicle:cars[pick],horizon:true,position:[-d*dx,h,-d*dz], target:[2.35*dx,.42,2.35*dz],
      ...optics, fov:camera===3 ? 48 : 42+Math.min(10,Math.abs(t.speed)*.237)})
  }
  const hotkeys=['change','up','down','reset','camera']
  let showHints = true
  scene.onUpdate(({input})=>{
    if (showHints) {
      hints(input, ui, true)
      showHints = false
    }
    for(const key of hotkeys) if(input.pressed(key)) perform(key)
    if(parking!==undefined && parking!==pick && Math.abs(cars[parking].speed)<.1) {
      cars[parking].drive({handbrake:true,gear:0})
      parking=undefined
    }
    const car=cars[pick], x=input.value('steer'), y=-input.value('throttle')
    const manual=!!limits[pick]
    const brake=Math.max(input.value('brake'),manual?y:0)
    car.drive({throttle:brake?0:-y,steer:x,brake,handbrake:input.held('handbrake'),
      ...(manual ? {gear:gears[pick]!} : {})})
    if(x||y) camera ||= 1
    if(camera) {
      yaw+=input.orbitX/320
      height=Math.max(1,Math.min(6,height+input.orbitY*3/320))
      distance=Math.max(4.15,Math.min(14,distance*Math.exp(input.zoom*.001)))
    }
    const t=car.telemetry
    if(!t)return
    if(t.position[1]<-8){car.reset();cut(1);return}
    if(camera)view(t)
    const label=names[pick]+'    /    '+views[camera]
    if(label!==previousView){ ui.set('name',{text:label}); previousView=label }
    const gear=t.gear<0?'R':t.gear?(manual?'M':'D')+t.gear:'N'
    const status=t.damage?.hits?'%'+Math.round(t.damage.amount*100):t.wheels.some(w=>w.abs)?'ABS':t.wheels.some(w=>w.tractionControl)?'TC':t.wheels.every(w=>!w.contact)?'HAVA':''
    const next=t.damage?.disabled?'Motor durdu · Sıfırla':Math.round(Math.abs(t.speed)*3.6)+' km/h    '+gear+'   '+status
    const rpm=Math.round(t.rpm/10)*10
    const thermal=t.damage?.systems
    const temp=thermal?Math.floor(thermal.temperatureC):0
    if (rpm!==lastRpm || temp!==lastTemp) {
      const heat=temp?'   ·   '+(temp>=108?'Hararet ':'')+temp+' °C':''
      lastTemp=temp
      ui.set('tach',{text:rpm+' rpm'+heat,value:Math.min(1,rpm/(specs[pick]!.engine?.maxRpm ?? 7400))})
      lastRpm=rpm
    }
    if(next!==last){
      ui.set('speed',{text:next})
      last=next
    }
  })
}
