// Independent J01 project. Same document, course, assets and physics for
// the two supported game languages. Changing a part needs no engine rebuild.
import {readFileSync} from 'node:fs'
import {parseArgs} from 'node:util'
import {project,camera,aim} from '../scenes/create.mjs'
import {span} from './checker.mjs'

export function regent() {
  const spec=JSON.parse(readFileSync(new URL('./regent.json',import.meta.url),'utf8'))
  const base='assets/vehicles/'
  spec.audio={idle:base+'regent/idle.wav',throttle:base+'regent/load.wav',throttleRpm:2520,
    skid:base+'audio/slip.wav',impact:base+'audio/landing.wav',volume:.92}
  // Closed bounds of the moving GLBs in metres, including the upper sash.
  spec.damage={mechanics:{},origin:[0,.42,-1.54],panels:[
    {id:'hood',center:[0,.317,-1.774],size:[1.555,.275,1.359]},
    {id:'trunk',center:[0,.204,1.98],size:[1.301,.571,.973]},
    ...[-1,1].flatMap(s=>[
      {id:s<0?'front-left':'front-right',center:[s*.9,.274,-.415],size:[.421,1.19,1.318]},
      {id:s<0?'rear-left':'rear-right',center:[s*.838,.274,.679],size:[.3,1.191,.97]},
    ]),
  ]}
  return spec
}

export function track(){
  const lens=camera([-8.98,1.76,-2.96],[-2.33,.77,3.85],20.5)
  Object.assign(lens.camera,{natural:true,exposureEV:-.14})
  return {schema:1,fog:false,nodes:[
    {id:'regent',name:'Regent LX   /   2001',transform:{position:[-2.33,.626,4.10]},vehicle:regent()},
    lens,
    {id:'sun',name:'Güneş   /   Sun',transform:{rotation:aim([2.8,-5.5,2.4])},sun:{intensity:1.15}},
    {id:'grid',name:'Damalı zemin   /   Grid',mesh:{model:'assets/vehicles/checker.glb'},
      transform:{position:[0,-.125,0]},body:{boxSize:[span,.25,span],grip:1}},
  ]}
}

const guide=`**Regent LX · 2001**

Proje Merkezi → **Sahneyi düzenle** → **main**. Her dama 2 × 2 m. Alanın kenarı
merkezden 4.096 m uzakta. Güneş → **Sahne sisi** başlangıçta kapalı.
Araç seçiliyken **Stüdyo** içinde
**Tam gövde**, **Kesit** ve **Çıplak şasi** arasında geç. Altı kaydırıcıyla
kaputu, bagajı ve kapıları aç. **Açık fon** ile rengi kontrol et. **Durdur**
düzenlemeye döner. Ayrıntılar → Gövde panelleri → grille içinden honeycomb.glb
ile petek ızgaraya geçebilirsin. Oyun kalıcı kimliklerle çalışır.

**Oynat** ile sür. **Sürücü** görünümünde **Gövde panelleri** bölümünden kaputu
yarım aç ve kadranları izle. Bağımsız oyunda WASD,
sol ok fren, sağ ok el freni. **Kamera** takip, sürücü, ön, yan ve
arka çekim arasında geçer. **Paneller** ile her parçayı ayrı kullan.
Kadran mil/saat, ekrandaki hız km/saat gösterir. R, N ve D işareti takılı vitese göre değişir.
Araç gövdesi tek çarpıştırıcıdır. Açılan parçalar görseldir.

In the editor choose **Edit scene** → **main**. Each square is 2 × 2 m. The
surface extends 4,096 m from the origin in each direction. **Sun → Scene fog**
starts off. Select the car and open **Studio**. Select **Body**,
**Section** or **Rolling chassis**. Inspect either grille using the model
picker on the grille panel. Stop returns to the original scene. Use Play,
Driver and Body panels to adjust the hood during a test drive. In the
standalone sample use WASD, left arrow to brake and right for the handbrake.
**Kamera** changes cameras, **Paneller** opens individual panel controls and
**Sıfırla** resets the car. Moving panels do not have individual colliders.`

import {impact,guide as crashGuide} from './impact.mjs'
import {driving,withHints} from './bindings.mjs'
export function createRegent(dir,language='ts',title='Regent LX 2001',id){
  const main=track()
  const v=main.nodes[0].vehicle
  const files=new Set([
    ...main.nodes.flatMap(n=>n.mesh?.model?[n.mesh.model]:[]),
    v.chassis,v.instruments.steeringWheel.model,v.instruments.speedometer.model,v.instruments.selector.model,
    ...v.panels.flatMap(p=>[p.model,p.upperModel].filter(Boolean)),
    ...v.wheels.flatMap(w=>[w.model,w.upright,...w.links.map(l=>l.model)]),
    ...Object.values(v.audio).filter(path=>typeof path==='string'),
    'assets/vehicles/regent/honeycomb.glb',
  ])
  return withHints(project(dir,language,title,{main,impact:impact(main)},[...files].map(path=>[path,'licenses/vehicles.md']),
    [['assets/vehicles/LICENSE.md','licenses/vehicles.md']],'scripts/vehicles/regent',id,guide+'\n'+crashGuide+'\n\nGame.json → input · R / Reset · C / Camera',driving()),language)
}

if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{lang:{type:'string',default:'ts'}}})
  if(positionals.length!==1)throw Error('npm run sedan:demo -- DİZİN [--lang ts|rust]')
  console.log(createRegent(positionals[0],values.lang))
}
