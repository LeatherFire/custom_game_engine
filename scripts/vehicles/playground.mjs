// R12. All tests are ordinary editable D1 documents. Only the fixed fixtures
// and painted lanes are batched meshes. The payloads are native dynamic shapes.
import {parseArgs} from 'node:util'
import {project,camera,aim} from '../scenes/create.mjs'
import {rx,ry,rz} from '../interiors/geometry.mjs'
import {model} from './materials.mjs'
import {racer} from './create.mjs'
import {regent} from './regent.mjs'
import {bodyAssets} from './breakaway.mjs'
import {grid} from './impact.mjs'
import {span} from './checker.mjs'
import {driving,withHints} from './bindings.mjs'

const vehicles = [
  ['regent','Regent LX',.626,regent],
  ['coupe','Vela GT',.62024,()=>racer(false)],
  ['kora','Kora 4×4',.812,()=>racer(true)],
]
const stations = {
  main:'01   Ön ve arka   /   Front and rear',
  left:'03   Sol sürtme   /   Left scrape',
  right:'04   Sağ sürtme   /   Right scrape',
  side:'06   Yan darbe   /   Side impact',
  roof:'07   Tavan yükü   /   Roof load',
  glass:'08   Ön cam   /   Windscreen',
}
const asset=name=>'assets/vehicles/lab/'+name+'.glb'
const origin=[0,0,0]
const half=Math.PI/2
const sides=[-1,1]
const railSize=[.23,.32,10]
const wallSize=[6,1.86,1.36]
const postSize=[.58,1.86,.58]
const railYaw=5*Math.PI/180
const fixtures=[
  ['front',84,'01','IMPACT','cone'],
  ['rear',31,'02','BACK','line'],
  ['left',35,'03','L','line'],
  ['right',35,'04','R','line'],
  ['post',45,'05','POST','blue'],
]

function lane({box,text,group},length,number,word,paint) {
  // The origin is the vehicle's starting point. Keep the first three metres
  // clear so a second lane can also point back along +Z from that point.
  const run=length-4
  for(const s of sides) {
    const x=2.56*s
    box('white',[x,.004,-3-run/2],[.074,.008,run])
    box(paint,[x-s*.15,.004,-3-run/2],[.144,.008,run])
    for(let i=10;i<length-1;i+=5){
      const w=i%10===0?.64:.32
      box('white',[x-s*(.255+w/2),.004,-i],[w,.008,.106])
    }
  }
  text('white',[0,.012,-4.4],number+' / '+word,.61,rx(-half),.87,0)
  for(let i=8;i<length-2;i+=9)for(const s of sides){
    group([s*.44,0,-i],ry(-s*.49),()=>box(paint,origin,[.95,.017,.175]))
  }
}

function wall({box,text,group},number,paint) {
  box('steel',origin,[6,1.86,1.284],.04)
  box('fascia',[0,.118,.659],[5.968,1.1,.038])
  box(paint,[0,.791,.656],[5.966,.112,.041])
  box('white',[0,-.655,.656],[5.966,.052,.041])
  for(const s of sides) {
    for(let i=0;i<4;i++){
      group([s*(1.15+.43*i),.118,.679],rz(-s*.43),()=>box(paint,origin,[.23,.896,.012]))
    }
  }
  text('white',[0,.118,.69],number,.71,undefined,1.06,0)
}

function rail({box,group}) {
  box('steel',origin,[.222,.32,10],.021)
  for(const s of sides){
    box('line',[s*.112,0,0],[.005,.205,9.91])
    for(let i=0;i<24;i++){
      group([s*.115,0,(i-11.5)*.4],rx(-.55),()=>box('fascia',origin,[.003,.2,.119]))
    }
  }
}

function pad({box,text},number) {
  for(const s of sides){
    box('white',[s*1.7,.004,0],[.104,.008,6.35])
    box('line',[0,.004,s*3.22],[3.512,.008,.082])
    for(const t of sides){
      box('line',[s*1.907,.004,t*2.74],[.153,.008,.958])
      box('line',[s*1.36,.004,t*3.42],[1.247,.008,.153])
    }
  }
  text('white',[0,.012,-4.5],'LUMA / '+number,.57,rx(-half),1,0)
  text('white',[0,.012,4.5],number,.78,rx(-half),1,0)
}

export function labAssets(){
  const files=new Map()
  const add=(id,draw)=>files.set(asset(id),model('Luma Lab / '+id,draw))
  for(const [id,length,number,word,paint] of fixtures){
    add(id+'-lane',g=>lane(g,length,number,word,paint))
    if(id==='front'||id==='rear')add(id+'-wall',g=>wall(g,number,paint))
  }
  add('rail',rail)
  add('post',({box})=>{
    box('fascia',origin,postSize,.036)
    for(const y of [-.58,-.34,.34,.58])box('white',[0,y,0],[.586,.11,.586],.014)
    box('blue',origin,[.586,.455,.586],.014)
  })
  for(const id of ['side','roof','glass'])add(id+'-pad',g=>pad(g,stations[id].slice(0,2)))
  return files
}

function station([id,label,height,spec],test) {
  const view=test==='side'?camera([-5,4.25,14.3],[-3.65,3.3,0],35)
    :test==='roof'||test==='glass'?camera([-8.1,3.72,-5.9],[0,2.87,0],40)
    :camera([7.1,4.6,8.36],[0,.45,-3.13],36)
  Object.assign(view.camera,{natural:true,exposureEV:-.14})
  const vehicle=spec()
  const nodes=[
    {id,name:label,vehicle,transform:{position:[0,height,0]}},
    view,
    {id:'sun',name:'Güneş   /   Sun',transform:{rotation:aim([2.8,-5.5,2.4])},sun:{intensity:1.15}},
    {id:'grid',name:'Damalı zemin   /   Grid',mesh:{model:grid},
      transform:{position:[0,-.125,0]},body:{boxSize:[span,.25,span],grip:1}},
  ]
  function group(id,name,x=0,yaw=0){
    nodes.push({id,name,transform:{position:[x,0,0],rotation:[0,yaw,0]}})
  }
  function fixture(parent,part,model,position,boxSize,yaw=0){
    nodes.push({id:parent+'-'+part,parent,mesh:{model:asset(model)},
      transform:{position,rotation:[0,yaw,0]},...(boxSize?{body:{boxSize}}:{})})
  }
  function scrape(key,x,s) {
    group(key,stations[key],x)
    fixture(key,'lane',key+'-lane',origin)
    // At the midpoint the rail's inner face is 9 cm outside the body.
    // Approaching at -Z, the last 4 m of the rail converge into the flank.
    const center=vehicle.size[0]/2+.09+railSize[0]/2
    // Align the working edge with each car's sill, including tall off-road rigs.
    const railY=height+vehicle.size[1]*.21
    fixture(key,'rail','rail',[s*center,railY,-26],railSize,s*railYaw)
    for(let i=0;i<3;i++) {
      const dz=(i-1)*4.35
      nodes.push({id:key+'-foot-'+i,parent:key,mesh:'box',
        transform:{position:[s*(center+.19+dz*Math.tan(railYaw)),railY/2,-26+dz],
          rotation:[0,s*railYaw,0],scale:[.15,railY,.25]},
        material:{color:'#424b55',metallic:.54},body:{}})
    }
  }
  if(test==='main'){
    for(const [key,length] of fixtures){
      if(key==='left'||key==='right'){
        const s=key==='left'?-1:1
        scrape(key,s*9,s)
      }else{
        const post=key==='post'
        const name=post?'05   Direk   /   Post':key==='rear'?'02   Arka   /   Rear':'01   Ön   /   Front'
        group(key,name,post?16:0,key==='rear'?Math.PI:0)
        fixture(key,'lane',key+'-lane',origin)
        fixture(key,'stop',post?'post':key+'-wall',[0,.93,-length],post?postSize:wallSize)
      }
    }
  }else if(test==='left'||test==='right'){
    scrape(test,0,test==='left'?-1:1)
  }else{
    group(test,stations[test])
    fixture(test,'paint',test+'-pad',origin)
    const side=test==='side',roof=test==='roof'
    if(side){
      // Top surface runs from [-9.6, 5.2125] to [-2.65, 0]. A ball released
      // above it turns a vertical fall into a lateral strike without triggers.
      nodes.push({id:'ramp',parent:test,name:'Eğim   /   Ramp',mesh:'box',
        transform:{position:[-6.215,2.48625,-.35],rotation:[0,0,-Math.atan(.75)],scale:[8.6875,.3,2.12]},
        body:{},material:{color:'#324659',metallic:.39,roughness:.53}})
    }
    nodes.push({id:side?'ball':'weight',parent:test,name:side?'Çarpma küresi   /   Striker':'Yük   /   Load',
      mesh:roof?'box':'sphere',body:{dynamic:true},material:{color:'#ff692d',metallic:.37,roughness:.34},
      transform:{position:side?[-8.5,6.5,-.35]:roof?[0,4.7,.15]:[0,5.5,-.91],
        scale:side?[1.5,1.5,1.5]:roof?[1.4,1.05,1.45]:[1.25,1.25,1.25]}})
  }
  return {schema:1,fog:false,nodes}
}

export function playground(){
  const documents={}
  for(const car of vehicles)for(const key of Object.keys(stations)){
    const prefix=car[0]==='regent'?'':car[0]==='coupe'?'vela':'kora'
    const name=prefix?(key==='main'?prefix:prefix+'-'+key):key
    documents[name]=station(car,key)
  }
  return documents
}

const guide=`## Hasar alanı / Damage lab

**Sahneyi düzenle** içinde bir belge seçip **Oynat**. Her belge tek araç yükler.
**Durdur → Oynat** düşen yükü de başa alır. **Aracı sıfırla** aracı onarır.
⌘O ile deneyi değiştir. **Gövde izleri** altında bir ize tıklayıp yakınlaş.
Yük görüşü kapatırsa **Hareketli yükleri gizle** seç. Temas devam eder.
Sol tuşla sürükleyip çarpan tarafa bak, tekerlekle yaklaş. Seçili sahnede yükün
yüksekliğini veya ray açısını düzenleyip aynı deneyi tekrarla.

Choose a document in **Edit scene** and press **Play**. Each loads just one car.
**Stop → Play** resets the whole experiment, including dropped objects.
Use ⌘O to switch tests. Select a mark under **Body marks** to inspect it.
**Hide dynamic props** hides the load in this view while contacts continue.
**Reset car** repairs the vehicle. Drag to orbit and scroll to zoom. Adjust the
release height or rail angle in the editor before repeating the test.

| Regent LX | Vela GT | Kora 4×4 | Deney / Test |
| --- | --- | --- | --- |
| main | vela | kora | W ile 01 ön, S ile 02 arka / W for front, S for rear |
| left | vela-left | kora-left | W ile 03 sol ray / Hold W to scrape the left rail |
| right | vela-right | kora-right | W ile 04 sağ ray / Hold W to scrape the right rail |
| side | vela-side | kora-side | 06 yandan küre / Automatic side strike |
| roof | vela-roof | kora-roof | 07 düşen blok / Automatic roof load |
| glass | vela-glass | kora-glass | 08 ön cam / Automatic windscreen test |

İlk satırdaki serbest alanlarda 03 ve 04 dış şeritler, 05 mavi direk. A/D ile yönel.
Otomatik deneylerde gaza basma. Yükler oyun içinde hacme ve hıza göre etki eder.
Kora'da yük yüksek kabin ve arazi lastikleriyle birlikte sınanır.

In the free areas on row one, 03 and 04 are the outer lanes, 05 is a blue post.
Use A/D to steer. Leave the controls alone for automatic tests. Payload effects
depend on volume and speed. Kora tests the same loads with a tall cab and off-road tires.

**Kod → Çalıştır / Code → Run** opens the independent Regent LX **main** drive.
Regent için başka bir deneyi çalıştırmak üzere kodda scene.load içindeki main adını değiştir.
To start another Regent station, change main in the scene.load call.
Game.json → input · R / Reset · C / Camera.`

// Collect the two sample families' nested panel, suspension, instrument and
// audio paths once, including the GLBs produced in memory for this project.
export function labFiles(scenes){
  const files=new Set()
  function visit(value){
    if(typeof value==='string'&&value.startsWith('assets/'))files.add(value)
    if(value && typeof value==='object')for(const child of Object.values(value))visit(child)
  }
  visit(scenes)
  return [...files]
}

export function createPlayground(dir,language='ts',title='Luma Hasar Alanı',id){
  const scenes=playground()
  const assets=labFiles(scenes).map(path=>[path,'licenses/vehicles.md'])
  const generated=new Map([...bodyAssets(),...labAssets()])
  return withHints(project(dir,language,title,scenes,assets,[['assets/vehicles/LICENSE.md','licenses/vehicles.md']],
    'scripts/vehicles/regent',id,guide,driving(),generated),language)
}

if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{lang:{type:'string',default:'ts'}}})
  if(positionals.length!==1)throw Error('node scripts/vehicles/playground.mjs HEDEF [--lang ts|rust]')
  console.log(createPlayground(positionals[0],values.lang))
}
