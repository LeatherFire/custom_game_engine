import type { Scene, Vec3, Light, Model } from '../ts/engine'
import {cameraRig} from './night-camera'

export type Action = 'visit' | 'desk' | 'fan' | 'turn' | 'lights' | 'radio' | 'pass' | 'door' | 'window' | 'map' | 'chair'
export type Notice = Action | 'locked' | 'clearance' | 'free' | 'inside'
const tau=2*Math.PI
const smooth=(t:number)=>t*t*(3-2*t)

export function build(scene: Scene, view = 0, notify:(key:Notice,on:boolean)=>void=()=>{}) {
  const {state}=scene
  let lit=state.dark!==true, running=state.still!==true, online=state.hold!==true
  let card=!!state.card, opened=card&&!!state.opened, moving=false
  let clock=0, radioTime=0, turn=0, slide=opened?1:0
  const pendants: Array<[Light,number]>=[]
  const use=new Map<number,Action>()
  function bind(model:Model,key:Action){
    use.set(model.id,key)
    return model
  }
  function replace(model:Model,next:Model,key:Action){
    use.delete(model.id)
    model.remove()
    return bind(next,key)
  }
  const sound=(id:string,follow?:Model)=>scene.sound('assets/night/'+id+'.wav',follow?{follow}:{})
  const rig=cameraRig(scene,view,right=>sound(right?'heel':'sole'))
  function put(id: string, position: Vec3 = [0,0,0], yaw = 0, size: number | Vec3 = 1) {
    return scene.model('assets/night/'+id+'.glb',{position,yaw,size})
  }
  function point(position: Vec3, color: `#${string}`, intensity: number, range: number) {
    return scene.pointLight({position,color,intensity,range})
  }
  function beam(position: Vec3, target: Vec3, color: `#${string}`, intensity: number,
    range: number, angle: number, penumbra = .65, shadow = true) {
    return scene.spotLight({position,target,color,intensity,range,angle,penumbra,shadow})
  }
  scene.sun({direction:[-.25,-.397,-1],intensity:0})
  put('shell')
  let tubes=bind(put(lit?'strips':'unlit'),'lights')
  const gate=[6.785,0,2.768] as const
  const panel:Vec3=[6.535,1.315,3.948]
  const hatch=bind(put('hatch',[gate[0],0,gate[2]+1.36*slide]),'door')
  let reader=bind(put(card?'ready':'locked',panel),'door')
  const sensor=point([6.47,1.275,3.95],card?'#45ffff':'#ff604a',.04,.54)
  point([7.567,2.179,2.764],'#ffdcba',3.144,2.83)
  const port: Vec3 = [-.94,1.633,-3.43]
  bind(put('bulkhead',port),'visit')
  const glass=bind(put('pane',port),'visit')
  const berth: Vec3 = [1.455,0,-2.093]
  bind(put('bed',berth),'lights')
  bind(put('capsule',berth),'fan')
  // Six wheels share one mesh. The mechanical clock starts at the
  // same local time on both targets and stops when the game is paused.
  const reading=(seconds:number)=>String(Math.floor(seconds/3600)).padStart(2,'0')
    +String(Math.floor(seconds/60)%60).padStart(2,'0')+String(seconds%60).padStart(2,'0')
  const start=23*3600+48*60+52
  const roll=(digit:string)=>-Math.PI/2-tau*Number(digit)/10
  let showing=reading(start)
  const wheels=[-.092,-.058,-.017,.017,.058,.092].map((offset,i)=>
    bind(put('digit',[.859,2.031,-1.6+offset],roll(showing[i]!)),'fan'))
  bind(put('grille',[.953,2.777,-2.566],-Math.PI/2),'fan')
  const rotor=bind(scene.model('assets/night/rotor.glb',{
    position:[.851,2.777,-2.566],yaw:-Math.PI/2,animation:{clip:running?'Spin':'Stop'}
  }),'fan')
  scene.sound('assets/night/vent.wav',{follow:rotor,clip:'Spin'})
  for(let i=0;i<2;i++) {
    put('case',[.307,.286*i,-3.173],-.016*i)
    put('case',[.058,0,-2.505+i*.887],Math.PI/2)
  }
  const desk: Vec3 = [2.636,0,.174]
  bind(put('dock'),'lights')
  const terminal=bind(put('console',desk,-Math.PI/2),'desk')
  bind(put('board',[desk[0],-.085,desk[2]],-Math.PI/2),'map')
  let screens=bind(put(online?'online':'hold',desk,-Math.PI/2),'desk')
  const line=(t:number):Vec3=>{
    const v=-.127*Math.sin(t*2.1)
    return [desk[0]-.203-.031*Math.cos(.132)-v*Math.sin(.132),
      1.414+v*Math.cos(.132)-.031*Math.sin(.132),desk[2]+.146]
  }
  const cursor=bind(put('cursor',line(0),-Math.PI/2),'desk')
  put('forms',[1.502,0,1.579],.473,1.168)
  bind(put('operator',[1.356,0,-.172],1.623,1.05),'desk')
  const pedestal:Vec3=[2.571,0,1.596]
  bind(put('pedestal',pedestal,0,.964),'turn')
  const guard=bind(put('sentinel',pedestal,-.356,.964),'turn')
  bind(put('sofa',[-2.685,0,1.22],Math.PI/2),'window')
  bind(put('cushion',[-2.633,.462,1.329],1.41,.949),'window')
  put('boots',[-1.953,-.04,4.1],3.272,1.036)
  put('locker',[-2.682,0,-2.973],.334)
  bind(put('chart',[-3.147,1.793,-.733],Math.PI/2,1.348),'map')
  put('plant',[2.987,-.065,2.189],-.378,1.055)
  const chair=bind(put('chair',[-.822,0,-1.59],.493,.893),'chair')
  put('table',[-1.46,0,1.338],0,[1.083,1,1.163])
  bind(put('manuals',[-1.289,.477,1.941],.109,1.105),'pass')
  put('cup',[-1.492,.477,.987],-.412,1.161)
  put('shots',[-1.161,.477,1.178],.197,1.114)
  bind(put('logbook',[-1.651,.477,1.351],-.451,.83),'map')
  put('bottle',[-1.301,.477,.71])
  bind(put('remote',[-1.669,.477,2.007],-.579,1.203),'lights')
  const pass=card?undefined:bind(put('pass',[-1.399,.477,1.414],-.132),'pass')
  const radio=bind(put('radio',[-1.692,.477,.637],.19,.914),'radio')
  put('district')
  const rain=[put('rain'),put('rain'),put('rain')]
  const trickles=Array.from({length:4},()=>bind(put('trickle'),'visit'))
  const cabs=[put('cab'),put('cab',[0,0,0],Math.PI)]
  const beacon=point([2.332,1.258,2.003],'#f8b86c',0,1.921)
  const tuning=point([-1.677,.598,.782],'#4fffe7',0,.437)
  scene.sound('assets/night/room.wav',{loop:true})
  scene.sound('assets/night/storm.wav',{loop:true, follow:glass})
  // Fixed diffuse sources use the charts. These lights supply direct
  // highlights, shadowed moving objects and the switched work lights.
  beam([-1.418,5.976,-10.437],[-.722,.12,-.666],'#afcaff',938,18.73,11.8,.425)
  beam([-.582,2.462,-2.117],[-1.182,1.15,-3.728],'#ffb144',1.482,3.529,71,.78,false)
  for(const [z,y,x] of [[-2,2.753,-.801],[.892,2.851,-.602]] as const) {
    for(const s of [-1,1]) {
      const p: Vec3 = [x+.766*s,y-.082,z]
      pendants.push([beam(p,[p[0],0,z],'#fff6f4',lit?1.942:0,5.201,57,.552),1.942])
    }
  }
  beam([-1.982,2.477,3.904],[-3.172,1.127,2.997],'#e7c7ad',.713,2.451,63,.857,false)
  beam([-1.799,1.631,3.379],[-2.143,.331,4.138],'#dbebff',1.382,2.617,43,.64,false)
  beam([-2.063,2.219,4.063],[-2.157,.446,4.216],'#ffe0c3',1.409,2.964,34,.723)
  point([-.386,2.61,2.924],'#e7edff',.597,4.948)
  beam([1.727,1.619,-2.282],[1.271,.586,-1.934],'#e5cfff',2.476,2.22,71)
  const glow=point([2.127,1.214,.16],online?'#5ac4ff':'#ff8542',.286,1.892)
  beam([1.681,2.728,.179],[2.61,1.793,.064],'#93e2ff',1.259,2.74,58,.62,false)
  point([2.062,2.923,-.938],'#91dcff',.36,2.115)
  beam([1.961,2.682,2.383],[2.605,1.533,1.775],'#fff0d3',2.366,3.483,39)
  beam([4.118,2.589,2.841],[3.079,.409,2.411],'#c9efff',7.944,4.451,55)
  point([6.052,1.793,2.786],'#70ecff',2.349,3.513)
  beam([2.539,2.757,2.571],[2.871,.769,2.29],'#faffd7',5.844,2.96,27,.739,false)
  beam([2.083,2.404,2.712],[3.031,.991,2.265],'#fcf2ce',1.09,2.829,24,.78,false)
  point([2.643,1.854,2.595],'#c8dfff',.42,2.934)
  point([1.724,.834,1.553],'#ffe7e1',.256,2.249)
  pendants.push([beam([-.529,2.731,.758],[-1.455,.472,.952],'#f1edff',lit?3.557:0,4.683,35,.63),3.557])
  pendants.push([beam([-1.332,2.726,-1.482],[-.633,.44,-1.65],'#ddeaff',lit?1.77:0,4.293,36),1.77])
  beam([-2.593,2.367,1.422],[-3.167,1.973,1.401],'#ffdfba',.163,1.439,54,.952,false)
  beam([-2.181,2.712,.577],[-2.929,1.203,-1.835],'#efebff',1.45,4.67,58,.6,false)
  point([.562,1.684,-2.213],'#e5e1ff',.473,1.96)
  point([2.126,1.43,-2.85],'#dccfff',1.142,2.26)
  point([2.415,1.403,-1.691],'#e9daff',.974,2.15)
  point([-1.702,2.567,-2.744],'#b5d5ff',.785,3.48)
  put('towel',[-1.951,0,-2.205],-.429,.928)
  // Two continuous fall vectors. The sheets meet at a translated copy of
  // their own edge. A third length covers oblique looks from the sill.
  // Grazing service beacon mounted on the nearer transit pod. It reaches
  // the room through the actual six apertures, occluded by the metal ribs.
  const sweep=beam([0,0,-13.453],[0,2,-3.5],'#99daff',0,21.66,9.18,.75)
  let crossing=false
  function weather(t:number,dt:number) {
    const fall=t*5.38%4.4
    for(let i=0;i<rain.length;i++) {
      const dy=(i-1)*4.4-fall
      rain[i]!.set({position:[-.94-.095*dy,dy,-3.47]})
    }
    for(let i=0;i<trickles.length;i++) {
      const fast=i>=2
      const fall=fast?.413*t+.041*Math.sin(4.607*t)+.772:.146*t+.021*Math.sin(5.27*t)
      const dy=.201+(i%2)*2.87-fall%2.87
      const wander=fast?.003*Math.sin(11*fall+.645):.0014*Math.sin(18*fall)
      trickles[i]!.set({position:[(fast?-.611:-1.134)+wander,dy,fast?-3.542:-3.546]})
    }
    // Headlights travel with their body. The turn-around is offscreen.
    for(let i=0;i<cabs.length;i++) {
      const period=i?13.3:8.6, speed=i?4.71:5.11
      const age=(t+(i?9.18:5.927))%period
      const x=(age-.5*period)*speed
      const car=cabs[i]!
      car.set({position:i?[-x,-2.828,-23.822]:[x,-.694,-13.453]})
      if(!i){
        const intensity=411*smooth(Math.max(0,Math.min(1,(6.31-Math.abs(x+1.49))*.249)))
        if(intensity>0||crossing) {
          sweep.set({position:[x-.084,-.243,-13.21],target:[-.94+(x+1.11)*.508,1.68,-3.478],intensity})
          crossing=intensity>0
        }
      }
      if(age>=period*.5-1.22&&age-dt<period*.5-1.22)sound('glide',car)
    }
  }
  weather(0,0)
  // A tour demonstrates the switches without writing a visitor's state.
  // Undo only unmatched cues if the player interrupts a shot.
  const flipped=new Set<Action>()
  function restore() {
    rig.stop()
    for(const key of flipped)apply(key,true)
    flipped.clear()
  }
  function select(index:number) {
    restore()
    rig.select(index)
  }
  function act(key:Action) {
    const filming=rig.time>=0
    if(filming)restore()
    if(key==='visit'){
      if(!filming)rig.select(4)
      notify('visit',!filming)
    } else apply(key,false)
  }
  function apply(key:Action,preview:boolean) {
    switch(key) {
      case 'desk':
        online=!online
        if(!preview)state.hold=!online
        screens=replace(screens,put(online?'online':'hold',desk,-Math.PI/2),key)
        glow.set({color:online?'#5ac4ff':'#ff8542'})
        sound('relay',terminal)
        if(!preview)notify(key,online)
        break
      case 'fan':
        running=!running
        state.still=!running
        rotor.play(running?'Spin':'Stop',{fade:.18})
        sound('relay',rotor)
        notify(key,running)
        break
      case 'turn':
        moving=!moving
        beacon.set({intensity:moving?.437:0})
        sound('door',guard)
        if(!preview)notify(key,moving)
        break
      case 'lights':
        lit=!lit
        if(!preview)state.dark=!lit
        tubes=replace(tubes,put(lit?'strips':'unlit'),key)
        for (const [lamp,power] of pendants)lamp.set({intensity:lit?power:0})
        sound('relay')
        if(!preview)notify(key,lit)
        break
      case 'radio':
        if(radioTime>0)break
        sound('radio',radio)
        radioTime=1.603
        if(!preview)notify(key,true)
        break
      case 'pass':
        if(!card&&pass) {
          sound('relay')
          use.delete(pass.id)
          pass.remove()
          state.card=card=true
          reader=replace(reader,put('ready',panel),'door')
          sensor.set({color:'#45ffff'})
        }
        notify(key,true)
        break
      case 'door':
        if(!card) {
          sound('relay',reader)
          notify('locked',false)
        } else if(opened&&rig.x>6.264) {
          notify('clearance',false)
        } else if(slide===0||slide===1) {
          state.opened=opened=!opened
          sound('door',hatch)
          notify(key,opened)
        }
        break
      case 'chair':
        sound('relay',chair)
        notify(key,rig.sit())
        break
      case 'map':rig.select(3);notify(key,true);break
      case 'window':rig.select(2);notify(key,true);break
    }
  }
  const cues:[number,Action][]=[[10.44,'radio'],[18.07,'desk'],[19.692,'desk'],[21.615,'turn'],
    [24.17,'turn'],[32.79,'lights'],[39.3,'lights']]
  function approach(x:number,up:boolean,step:number){
    return up?Math.min(1,x+step):Math.max(0,x-step)
  }
  let inside=false, usedClick=false
  scene.onUpdate(frame=>{
    const choice=scene.pick()
    const action=choice&&use.get(choice.model.id)
    usedClick=!!action||frame.input.clicked&&rig.time>=0
    if(frame.input.clicked&&rig.time>=0)act('visit')
    else if(action)act(action)
    const before=rig.time
    rig.update(frame,slide===1&&opened)
    if(before>=0) {
      if(rig.time<0){
        restore()
        notify('free',true)
      } else for(const [at,key] of cues) if(before<at&&rig.time>=at) {
        if(key!=='radio'&&!flipped.delete(key))flipped.add(key)
        apply(key,true)
      }
    }
    const dt=frame.dt
    if(dt<=0)return
    const second=Math.floor(clock)
    clock+=dt
    if(Math.floor(clock)!==second){
      const next=reading((start+Math.floor(clock))%86400)
      wheels.forEach((wheel,i)=>{if(showing[i]!==next[i])wheel.set({yaw:roll(next[i]!)})})
      showing=next
    }
    weather(clock,dt)
    cursor.set({position:line(online?clock:0)})
    if(radioTime>0) {
      radioTime=Math.max(0,radioTime-dt)
      tuning.set({intensity:radioTime>0?.016+.013*Math.sin(clock*39):0})
    }
    const panelTravel=approach(slide,opened,dt/.79)
    if(panelTravel!==slide) {
      slide=panelTravel
      hatch.set({position:[gate[0],0,gate[2]+1.36*smooth(slide)]})
    }
    const tilt=approach(turn,moving,dt/.94)
    if(turn!==tilt) {
      turn=tilt
      guard.set({yaw:-.356-smooth(turn)*.849})
    }
    if(!inside&&rig.x>7.06) {
      inside=true
      notify('inside',true)
    }
  })
  return {act,select,get usedClick(){return usedClick},get filming(){return rig.time>=0},get hasCard(){return card}}
}

export const night = (s: Scene) => build(s)
export const nightDesk = (s: Scene) => build(s,1)
export const nightWindow = (s: Scene) => build(s,2)
export const nightPlan = (s: Scene) => build(s,3)
export const nightTour = (s: Scene) => build(s,4)
