// A second ordinary D1 document. No private collision events, scene IDs or
// hard-coded triggers in the engine. The original flat field stays empty.
import {span} from './checker.mjs'

export const grid='assets/vehicles/checker.glb'
export function impact(main) {
  const nodes=structuredClone(main.nodes.filter(n=>n.vehicle||n.camera||n.sun||n.id==='fleet'))
  nodes.push({id:'grid',name:'Damalı zemin   /   Grid',mesh:{model:grid},
    transform:{position:[0,-.125,0]},body:{boxSize:[span,.25,span],grip:1}})
  for (const [id,name,x,z,width,paint] of [
    ['run','Uzun hat   /   Long run',0,-118,12,'#fe6b38'],
    ['short','Kısa hat   /   Short run',-13,-37,7,'#fac255'],
    ['offset','Dar engel   /   Offset',12,-67,1.8,'#44bdfa']
  ]){
    nodes.push({id,name,transform:{position:[x,0,z]}})
    const box=(part,position,scale,color,angle=0,solid=false)=>{
      nodes.push({id:id+'-'+part,parent:id,mesh:'box',transform:{position,scale,rotation:[0,0,angle]},
        material:{color,roughness:.74},...(solid?{body:{}}:{})})
    }
    box('stop',[0,.82,0],[width,1.64,1.38],'#444952',0,true)
    box('band',[0,.89,.699],[width-.06,.62,.016],paint)
    const count=Math.floor((width-.32)/.8)
    for(let i=0;i<count;i++)
      box('stripe-'+i,[(i-(count-1)/2)*.8,.89,.713],[.22,.63,.014],'#212631',-.48)
    box('cap',[0,1.594,.705],[width,.082,.02],'#e9e9eb')
    for (const side of [-1,1]){
      const line=side*(width/2-.14)
      box(side>0?'right':'left',[line,.002,-z/2],[.115,.004,-z-1.46],paint)
    }
  }
  return {schema:1,fog:false,nodes}
}
export const guide=`
**Çarpışma testi** için Sahneyi düzenle → **impact** → **Oynat**. Ortadaki uzun hatta
gazı basılı tut. Sarı kısa hat ve mavi dar engelle darbe yerini ve şiddetini değiştir.
**Sıfırla** parçaları geri takar. Hasar, araç bileşeninde değişir.
Bağımsız oyunda da denemek için kodda yüklenen sahne adını main yerine impact yap.

**Crash test** · Edit scene → **impact** → **Play**. Hold throttle down the centre.
Try a shorter run on yellow or a glancing hit on blue. Reset restores the vehicle.
Tune damage per vehicle. To run it in the standalone game, load impact instead of main.

**Bakış** · Oynat ve Stüdyo sırasında 3B alanda sol tuşla sürükle, tekerlekle
yakınlaş. Sürüşte **Ayrıntılar → Ortala** kamerayı düzeltir ve aracı durdurmaz.
**Aracı sıfırla** başlangıca döner ve hasarı temizler. **Proje → Girdiler**
ile tuşları değiştir ve kaydet. Oyunu yeniden açınca yeni tuşlar ekranda görünür.
**Kod** giriş dosyasını açar. **Kod → Çalıştır** oyun kodunu başlatır.

**Look around** · Drag with the left button inside the viewport. Scroll to zoom.
In Play, **Details → Center** restores the view while you drive. **Reset car**
returns to the start and clears damage. Change controls under **Project → Input**.
Save and restart the game to see the updated hints. **Code** opens the entry
file. **Code → Run** launches the game.
`
