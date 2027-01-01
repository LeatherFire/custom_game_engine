import {parseArgs} from 'node:util'
import kora from './kora.json' with {type:'json'}
import {project,camera,aim} from '../scenes/create.mjs'
import {chord,arc,segments,radius} from './circuit.mjs'
import {bodywork,bodyAssets} from './breakaway.mjs'
const asset=name=>'assets/vehicles/'+name+'.glb'
export function vehicle(offroad=false){
  const wheels=[]
  for(const axle of [0,1])for(const side of [-1,1]){
    const front=axle===0
    const rolling=offroad?structuredClone(kora[wheels.length]):{
      center:[side*(front?.976:.982),-.23624,front?-1.485:1.314],axle,
      flip:side===1,radius:.384,width:.28,
      upright:asset(front===(side<0)?'coupe-brake':'coupe-brake-alt'),
      links:[{model:asset('kora-cv'),chassis:[side*.324,-.23624,front?-1.485:1.314],
        hub:[-side*.06,0,0],steer:true,length:.64}]}
    wheels.push({...rolling,mass:offroad?38:22,
      driven:true,steer:front?1:0,grip:offroad?.97:1.16,contact:'sphere',
      brakeTorque:offroad?(front?2860:2110):(front?2360:1540),handbrakeTorque:front?0:3800,
      raise:offroad?.189:.058,drop:offroad?.264:.118,spring:offroad?37900:50400,
      compressionDamping:offroad?3990:3500,reboundDamping:offroad?6120:5160,
      slipPeak:offroad?.16:.108,cornerPeakDeg:offroad?10:7})
  }
  const name=offroad?'kora':'coupe'
  const audio='assets/vehicles/audio/'
  const engine=audio+(offroad?'kora':'vela')
  return {chassis:asset(name),wheelModel:asset(name+'-wheel'),
    damage:{mechanics:{},origin:offroad?[0,.55,1.23]:[0,.48,1.17],destroyMps:offroad?26:23},
    audio:{idle:engine+'-idle.wav',throttle:engine+'-load.wav',throttleRpm:offroad?3000:3840,
      skid:audio+'slip.wav',impact:audio+'landing.wav',volume:.94},
    lamps:{brake:{materials:offroad?['tail']:['Brakelight','tail','redline'],on:28,off:.65},
      reverse:{materials:['reverse'],on:16,off:0}},
    size:offroad?[1.844,1.014,4.126]:[2.089,.995,4.51],
    mass:offroad?2160:1530,centerOfMass:offroad?[0,-.144,-.069]:[0,-.166,-.046],
    steering:'ackermann',maxSteerDeg:offroad?39:35,steerRate:offroad?2.64:3.15,
    speedSensitivity:offroad?.0043:.0035,dragArea:offroad?1.32:.649,downforceArea:offroad?.15:.59,
    rolling:offroad?.023:.013,antiRoll:offroad?12500:17000,abs:true,tractionControl:true,
    engine:offroad?{idleRpm:840,maxRpm:5700,inertia:.43,braking:120,torqueCurve:[[0,281],[900,365],
      [1800,542],[2720,587],[4650,482],[5700,381]]}:{idleRpm:970,maxRpm:7800,inertia:.285,braking:76,
        torqueCurve:[[0,155],[1000,274],[2500,410],[4300,477],[6570,475],[7300,420],[7800,357]]},
    transmission:offroad?{automatic:true,ratios:[4.12,2.64,1.76,1.24,1,.823],reverse:4.12,finalDrive:4.1,
      upRpm:5100,downRpm:2120,clutchTorque:870,shiftTime:.229,differential:'locked',frontSplit:.5}:
      {automatic:true,ratios:[3.63,2.37,1.73,1.31,1.037,.876,.72],finalDrive:3.91,reverse:3.46,
        upRpm:7240,downRpm:3020,shiftTime:.124,clutchTorque:835,differential:'limitedSlip',frontSplit:.27,bias:.52},
    wheels}
}
export function racer(offroad,panels=true){
  const spec=vehicle(offroad)
  if(panels){
    const {chassis,panels:parts,breakaway}=bodywork(offroad?'kora':'coupe')
    spec.chassis=chassis
    spec.panels=parts
    spec.damage.panels=breakaway
  }
  return spec
}
export function circuit(panels=true){
  const view=camera([3.05,1.47,-5.59],[.012,1.47,5.26],36)
  view.camera.natural=false
  view.camera.exposureEV=-.22
  const nodes=[
    {id:'coupe',parent:'fleet',name:'01   /   Vela GT',transform:{position:[-2.33,.62024,4.1]},vehicle:racer(false,panels)},
    {id:'kora',parent:'fleet',name:'02   /   Kora 4×4',transform:{position:[2.33,.812,5.64]},vehicle:racer(true,panels)},
    {id:'fleet',name:'Araçlar   /   Vehicles'},view,
    {id:'sun',transform:{rotation:aim([-4.1,-3.65,2.99])},sun:{intensity:1.1}},
    ...Object.entries({start:'Servis alanı   /   Pit lane',straight:'Ana düzlük   /   Straight',
      corner:'Virajlar   /   Bends',grip:'Tutuş   /   Grip',test:'Engeller   /   Obstacles',
      return:'Slalom',braking:'Fren alanı   /   Braking',border:'Bariyerler   /   Barriers',
      stands:'Tribünler   /   Stands',landscape:'Çevre   /   Landscape'}).map(([id,name])=>({id,name})),
  ]
  const put=(parent,id,model,position,boxSize,grip=1,rotation=[0,0,0])=>{
    const n={id,parent,mesh:{model:asset(model)},transform:{position,rotation}}
    if(boxSize)n.body={boxSize,grip}
    nodes.push(n)
  }
  put('landscape','infield','field',[38,-.155,-90],[560,.22,720],.545)
  put('landscape','highlands','hills',[38,0,-90])
  put('start','paddock','workshop',[-18.1,3.18,1],[10.98,6.396,39.98])
  for(const [i,z] of [16,-8,-32,-56].entries()){
    put('stands','grandstand-'+i,'tribune',[19.2,2.28,z],[8.99,4.65,23.98])
  }
  put('stands','race-control','tower',[-17.47,3.976,-110],[6.833,8.042,11.912],1,[0,Math.PI,0])
  put('stands','timekeeping','tower',[58.11,3.976,-110],[6.833,8.042,11.912],1,[0,Math.PI,0])
  for(const [i,z] of [-140,-164,-188].entries()){
    put('stands','jump-stand-'+i,'tribune',[-21,2.28,z],[8.99,4.65,23.98],1,[0,Math.PI,0])
  }
  for(let i=0;i<5;i++){
    put('stands','charging-'+i,'banner',[-12.815,1.399,-32.058-i*15.017])
    put('stands','sponsor-'+i,'banner',[89.41,1.399,-38.31-i*37])
  }
  put('start','bridge','gantry',[0,0,23.8])
  put('start','grid','grid',[0,.009,10.36])
  put('start','pits','sign-pit',[-9.76,0,-14])
  for(let i=0;i<12;i++){
    const z=20-i*20
    for(const x of [-4,4,72,80]){
      const surface=x===4 && (i===4||i===5)?'wet':x===80 && i>=3 && i<=9?'gravel':'asphalt'
      const section=surface!=='asphalt'?'grip':x>38?'return':i>=9?'braking':'straight'
      put(section,surface+'-'+(x+4)+'-'+i,surface,[x,-.1,z],[8,.2,20],surface==='wet'?.41:surface==='gravel'?.64:1)
    }
    for(const x of [-10,10,66,86])if(x!==-10||z< -10)
      put('border','rail-'+(x+10)+'-'+i,'rail',[x,.454,z],[.246,.654,19.99],.5)
  }
  for(let side=0;side<2;side++)for(let i=0;i<segments;i++){
    const a=side*Math.PI+arc*(i+.5),z=side?30:-210
    put('corner','curve-'+side+'-'+i,'bend',[38-radius*Math.cos(a),-.1,z-radius*Math.sin(a)],
      [16,.2,7.27],1,[0,-a,0])
    const edge=48*Math.cos(arc/2)
    put('border','barrier-'+side+'-'+i,'barrier',[38-edge*Math.cos(a),.574,z-edge*Math.sin(a)],
      [.51,1.24,chord+.032],.5,[0,-a,0])
    if(i%2===0)put('corner','marker-'+side+'-'+i,'marker',[38-47*Math.cos(a),0,z-47*Math.sin(a)],
      null,1,[0,-a+1.312,0])
  }
  for(let i=0;i<12;i++){
    const z=20-i*20
    put('border','fence-'+i,'fence',[10.97,0,z])
    if(i%2===0){
      put('border','mast-'+i,'mast',[11.714,0,z+1])
      put('border','lamp-'+i,'mast',[87,0,z-12])
    }
    if(i<7)put('start','flag-'+i,'flag',[10.45,0,25-i*5.56],null,1,[0,-.41,0])
  }
  put('grip','water-warning','sign-wet',[8.424,0,-43])
  for(let i=0;i<8;i++)put('test','rumble-'+i,'bump',[4,.043,-101-i*3.42],[6.63,.098,.356],.88)
  const a=.192
  put('test','approach','sign-jump',[8.42,0,-133])
  put('test','launch','ramp',[4,4.5*Math.sin(a)-.14*Math.cos(a),-150],[6.32,.28,9],.96,[a,0,0])
  for(const m of [50,100]){
    put('braking','brake-'+m,'brake-'+m,[-8.61,0,-210+m])
    put('braking','return-'+m,'brake-'+m,[67.5,0,30-m],null,1,[0,Math.PI,0])
  }
  for(let i=0;i<12;i++){
    put('return','gate-'+i,'cone',[i%2?70.4:73.6,0,-187+i*16])
    if(i<8)put('start','pit-cone-'+i,'cone',[-8.55,0,15-i*3])
  }
  return {schema:1,nodes}
}

import {impact,grid,guide} from './impact.mjs'
import {driving,withHints} from './bindings.mjs'
export function createCircuit(dir,language='ts',title='Luma Circuit',id){
  const main=circuit()
  const paths=new Set(main.nodes.flatMap(n=>n.vehicle?[n.vehicle.chassis,n.vehicle.wheelModel,
    ...n.vehicle.panels.map(p=>p.model),
    ...Object.values(n.vehicle.audio??{}).filter(v=>typeof v==='string'),...n.vehicle.wheels.flatMap(w=>[w.model,w.upright,...(w.links??[]).map(l=>l.model)]).filter(Boolean)]:n.mesh?[n.mesh.model]:[]))
  paths.add(grid)
  return withHints(project(dir,language,title,{main,impact:impact(main)},[...paths].map(p=>[p,'licenses/vehicles.md']),
    [['assets/vehicles/LICENSE.md','licenses/vehicles.md']],'scripts/vehicles/game',id,
    '**Oynat** ile başla. W gaz, A/D direksiyon, S fren ve otomatikte geri vites, ← fren, → el freni. **Araç** ile Kora’ya geç. '+
    'Sağ şeritte ıslak yüzey, tümsekler ve rampa var. Editörde **Takip → Teker** seçip 01–04 ile süspansiyona bak. '+
    'Aracı yakından incelemek için düzenleme sırasında üstteki **Stüdyo** düğmesini kullan. '+
    'Arka görünümde **Fren** ve **Geri vites** ile lambaları kontrol et. Sürüşte motor ve lastik sesleri aracı izler. '+
    'Oyunda **Kamera** beş görünüm arasında geçer. **Durdur** ile düzenlemeye dön.\n\n'+
    'Press **Play**. W accelerates, A/D steer, S brakes and reverses in automatic, ← brakes and → applies the handbrake. '+
    'Switch to Kora for the wet strip, bumps and jump in the right lane. Use the wheel camera and 01–04 to inspect the suspension in the editor. '+
    'In Studio, choose Rear and use Brake and Reverse to inspect the lamps. Engine and tyre sounds follow the car while driving. '+
    'Cycle through five views in the game. Stop the preview to resume editing. Select **Studio** to inspect a vehicle with neutral lighting.\n\nGame.json → input · R / Reset · C / Camera · V / Vehicle · Q, E / Gears\n\n'+guide,driving(true),bodyAssets()),language)
}
if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{lang:{type:'string',default:'ts'}}})
  if(positionals.length!==1)throw Error('npm run vehicle:demo -- DİZİN [--lang ts|rust]')
  console.log(createCircuit(positionals[0],values.lang))
}
