// Only the listed examples go in the public editor. Never enumerate a
// developer's own project directory or start a game to generate a thumbnail.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,statSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {sidecars} from './projects/resources.mjs'
import {models} from './interiors/models.mjs'
import {views} from '../game/interiors.ts'
import {views as shift} from '../game/night-camera.ts'

const previews='src/editor/previews'
const examples=[
  ['sample','Lantern','Fener'],
  ['car/concept','Concept car','Konsept otomobil'],
  ['architecture/arcade','Arcade','Revak'],
  ['atelier/still-life','Glass workshop','Cam atölyesi'],
  ['nature/fern','Fern','Eğrelti'],
  ['nature/flower','Celandine','Kırlangıç otu'],
  ['nature/grass','Meadow grass','Çayır otu'],
  ['nature/pine','Pine','Çam'],
  ['nature/shrub','Shrub','Çalı'],
  ['nature/stone','Mossy rocks','Yosunlu taşlar'],
  ['nature/stump','Stump','Ağaç kütüğü'],
]
// Enclosed spaces have an authored point of view. Showing the outside
// of the ceiling would hide the walls and floor that the artist is looking for.
const interiorViews={'garden-room':views.loft,'listening-room':views.listening}
const pieces=Object.entries(models).map(([id,[en,,tr]])=>['interiors/'+id,en,tr,interiorViews[id]])
// Rigid props that make sense as independent placements. Variants of
// displays, weather, clock digits and the animated rotor stay in the game.
// A long trailing cable or the edge of a sliding door can hide the prop
// in a whole-mesh fit. Keep the real bounds, frame the part the artist handles.
const detail=(position,target,fov=30)=>({position,target,fov,detail:true})
const night=[
  ['shell','Unit 16','16 numaralı oda',shift[0]],
  ['bulkhead','Pressure window frame','Basınç penceresi çerçevesi'],
  ['hatch','Lift door','Asansör kapısı',detail([-4.9,2.2,1.71],[0,1.132,0])],
  ['locker','Crew lockers','Personel dolapları'],
  ['capsule','Sleeping pod','Uyku kapsülü'],
  ['grille','Fan grille','Fan ızgarası'],
  ['bed','Unmade bed','Dağınık yatak'],
  ['case','Equipment case','Ekipman sandığı'],
  ['sofa','Night shift sofa','Vardiya kanepesi'],
  ['chair','Lounge chair','Dinlenme koltuğu'],
  ['cushion','Throw pillows','Kırlentler'],
  ['operator','Operator chair','Operatör koltuğu'],
  ['table','Low table','Metal sehpa'],
  ['manuals','Field manuals','Saha kılavuzları'],
  ['cup','Coffee mug','Kahve kupası'],
  ['shots','Tea tin','Çay kutusu'],
  ['bottle','Water bottle','Su şişesi'],
  ['radio','Transceiver','Telsiz'],
  ['pass','Transit pass','Geçiş kartı'],
  ['logbook','Open notebook','Açık defter'],
  ['remote','Survey controller','El kumandası'],
  ['towel','Towel','Havlu'],
  ['boots','Rain boots','Yağmur çizmeleri'],
  ['forms','Clearance forms','İzin belgeleri'],
  ['board','Dispatch board','Duyuru panosu'],
  ['console','Relay console','Aktarım konsolu',detail([1.69,1.77,3.63],[0,.773,.34],33)],
  ['chart','Lower city map','Alt şehir haritası'],
  ['dock','Charging bench','Şarj tezgâhı',detail([.397,1.484,1.857],[1.619,.477,4.04],33)],
  ['sentinel','Samurai armour','Samuray zırhı'],
  ['pedestal','Display plinth','Sergi kaidesi'],
  ['plant','Indoor plant','Salon bitkisi'],
  ['cab','Transit pod','Ulaşım kapsülü'],
].map(([id,...rest])=>['night/'+id,...rest])
const list=[...pieces,...examples,...night].map(([id,en,tr,view])=>({path:'assets/'+id+'.glb',en,tr,view}))
// A moving part or a sound can have a useful name without a standalone
// thumbnail. Keep this lookup separate from the preview sheet and its tiles.
const labels=[
  ['cursor.glb','Scope trace','Tarama çizgisi'],
  ['digit.glb','Clock wheel','Saat tamburu'],
  ['district.glb','Night skyline','Gece silüeti'],
  ['hold.glb','Screens · Standby','Ekranlar · Beklemede'],
  ['locked.glb','Reader · Locked','Okuyucu · Kilitli'],
  ['online.glb','Screens · Live','Ekranlar · Aktif'],
  ['pane.glb','Wet glass','Islak cam'],
  ['rain.glb','Rain streaks','Yağmur çizgileri'],
  ['ready.glb','Reader · Ready','Okuyucu · Hazır'],
  ['rotor.glb','Fan blades','Fan kanatları'],
  ['strips.glb','Tubes · On','Lambalar · Açık'],
  ['trickle.glb','Running droplets','Süzülen damlalar'],
  ['unlit.glb','Tubes · Off','Lambalar · Kapalı'],
  ['door.wav','Servo motor','Servo motoru'],
  ['glide.wav','Passing pod','Kapsül geçişi'],
  ['heel.wav','Right footstep','Sağ adım'],
  ['radio.wav','Radio signal','Telsiz sinyali'],
  ['relay.wav','Relay click','Röle sesi'],
  ['room.wav','Room tone','Oda uğultusu'],
  ['sole.wav','Left footstep','Sol adım'],
  ['storm.wav','Rain on glass','Camda yağmur'],
  ['vent.wav','Extractor hum','Fan uğultusu'],
].map(([id,en,tr])=>['assets/night/'+id,{en,tr}])
function names(){
  const result=Object.fromEntries(labels.map(([path,label])=>[path,{...label,bytes:statSync(path).size}]))
  assert.equal(Object.keys(result).length,labels.length)
  assert(list.every(({path})=>!Object.hasOwn(result,path)))
  return result
}
const hash=p=>createHash('sha256').update(readFileSync(p)).digest('hex')
const target=join(previews,'models.json')
function textures(){
  const paths=list.flatMap(({path})=>sidecars(path,path))
  return Object.fromEntries([...new Set(paths)].sort().map(path=>[path,hash(path)]))
}
function verify(dir) {
  const data=JSON.parse(readFileSync(join(dir,'models.json')))
  assert.equal(data.sha256,hash(join(dir,'models.jpg')))
  assert.equal(data.items.length,list.length)
  assert.deepEqual(data.labels,names())
  assert.deepEqual(data.textures,textures())
  for(const [i,item] of data.items.entries()){
    for(const key of ['path','en','tr'])assert.equal(item[key],list[i][key])
    assert.deepEqual(item.view,list[i].view)
    assert.equal(item.bytes,statSync(item.path).size)
    assert.equal(item.sha256,hash(item.path),item.path)
    assert.equal(item.size.length,3)
    assert(item.size.every(v=>Number.isFinite(v)&&v>=0))
    assert(item.triangles>0)
  }
  console.log('Metal · '+data.items.length+' model cards verified')
}
if(process.argv.includes('--check')) verify(previews)
else {
  mkdirSync('.tools/interiors',{recursive:true})
  const out=mkdtempSync(resolve('.tools/interiors/cards-'))
  console.log(out)
  writeFileSync(join(out,'list.json'),JSON.stringify(list))
  execFileSync('cargo',['run','--quiet','--locked','--release','--features','editor',
    '--example','editor_cards','--',out],{stdio:'inherit'})
  const metrics=JSON.parse(readFileSync(join(out,'sizes.json')))
  const items=list.map((item,i)=>({...item,...metrics[i],bytes:statSync(item.path).size,sha256:hash(item.path)}))
  writeFileSync(join(out,'models.json'),JSON.stringify({sha256:hash(join(out,'models.jpg')),textures:textures(),items,labels:names()},null,2)+'\n')
  verify(out)
  copyFileSync(join(out,'models.jpg'),join(previews,'models.jpg'))
  copyFileSync(join(out,'models.json'),target)
}
