// Open the same offline files that ship in the repository. No web server,
// external requests or permissions to edit the actual recorded scene.
import assert from 'node:assert/strict'
import {mkdirSync,mkdtempSync,readFileSync} from 'node:fs'
import {join} from 'node:path'
import {pathToFileURL} from 'node:url'
import {chrome} from '../projects/browser.mjs'
import {engine} from '../projects/project.mjs'
import {circuit} from './create.mjs'
import {travelSeries} from './travel.mjs'
import {seatSeries} from './seat.mjs'

async function gallery(p,url,folder){
  const errors=[]
  const shots=[]
  const movies=[]
  const frames=[]
  const seat=[]
  p.on('pageerror',e=>errors.push(String(e)))
  p.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  p.on('request',r=>{if(!r.url().startsWith('file:'))errors.push(r.url())})
  const expect=(ok,msg)=>{if(!ok)throw Error(msg)}
  const ready=()=>p.evaluate(()=>Promise.all([...document.images].filter(i=>i.src).map(i=>i.decode())))
  const view=async(width,height,name,fullPage=false)=>{
    await p.setViewportSize({width,height})
    await ready()
    const fits=await p.evaluate(()=>{
      const v=document.getElementById('viewer')
      const r=document.getElementById('clip').getBoundingClientRect()
      const modes=document.getElementById('modes')
      const shots=[...document.querySelectorAll('#shots button')]
      return modes.scrollWidth<=modes.clientWidth+1 && shots.every(b=>b.offsetWidth>=40) &&
        document.documentElement.scrollWidth===innerWidth &&
        (!v.open || v.scrollHeight<=innerHeight && v.scrollWidth<=innerWidth && r.height>130)
    })
    expect(fits,name+' overflow')
    if(fullPage){
      // Capture a settled layout also on small HiDPI displays.
      const h=await p.evaluate(()=>document.documentElement.scrollHeight)
      await p.setViewportSize({width,height:h})
      await p.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(null)))))
    }
    await p.screenshot({path:folder+'/'+name+'.png'})
    if(fullPage)await p.setViewportSize({width,height})
    shots.push(name)
  }
  await p.goto(url)
  await view(1440,900,'main',true)
  await view(992,716,'small')
  await view(390,844,'mobile',true)
  await view(320,640,'narrow',true)
  const swipe=async selector=>{
    const b=await p.locator(selector).boundingBox()
    await p.mouse.move(b.x+b.width*.8,b.y+b.height/2)
    await p.mouse.down()
    await p.mouse.move(b.x+b.width*.2,b.y+b.height/2,{steps:6})
    await p.mouse.up()
  }
  await swipe('#zoom')
  expect(!await p.isVisible('#viewer'),'open after swipe')
  expect(await p.getAttribute('[data-index="1"]','aria-pressed')==='true','swipe')
  await p.click('#zoom')
  await swipe('#photo')
  expect(await p.isVisible('#viewer'),'close after swipe')
  expect(await p.getAttribute('[data-index="2"]','aria-pressed')==='true','swipe full')
  await p.keyboard.press('Escape')
  let count=0
  for(const id of ['kora','coupe']){
    await p.click('[data-model='+id+']')
    expect(await p.isVisible('[data-film=travel]')===(id==='kora'),'rear wheel clip')
    for(const mode of ['studio','editor','circuit','lamps']){
      await p.click('[data-mode='+mode+']')
      const n=await p.locator('#shots button').count()
      count+=n
      for(let i=0;i<n;i++){
        const selector='[data-index="'+i+'"]'
        await p.click(selector)
        await ready()
        expect(await p.getAttribute(selector,'aria-pressed')==='true','selection')
        const img=await p.getAttribute('#view','src')
        expect(img.endsWith('.png'),'image')
        if(mode==='lamps'){
          await p.click('[data-second=true]')
          await ready()
          expect(await p.getAttribute('#view','src')===img.replace('-lamps-','-web-lamps-'),'lamp pair')
          expect(await p.getAttribute(selector,'aria-pressed')==='true','lamp state')
          await p.click('[data-second=false]')
          count++
        }
      }
      if(id==='kora' && ['editor','circuit'].includes(mode)){
        await p.click('[data-model=coupe]')
        expect(await p.getAttribute('[data-index="'+(n-2)+'"]','aria-pressed')==='true','last shared view')
        await p.click('[data-model=kora]')
        await p.click('[data-index="'+(n-1)+'"]')
      }
      await p.click('#zoom')
      await p.keyboard.press('ArrowRight')
      expect(await p.getAttribute('[data-index="0"]','aria-pressed')==='true','wrap')
      await p.keyboard.press('Escape')
    }
  }
  expect(count===54,'capture count '+count)
  await p.click('#language')
  await p.click('[data-mode=studio]')
  await p.click('[data-test=corner]')
  await p.click('[data-test=axle]')
  await p.evaluate(()=>scrollTo(0,0))
  await view(1280,720,'english',true)
  await view(375,678,'english-mobile',true)
  const play=async name=>{
    await p.click('[data-film='+name+']')
    // Setting currentTime for the second car can precede media metadata.
    // Require a decoded frame after the start offset, not just a pending seek.
    await p.waitForFunction(()=>{
      const v=document.querySelector('#clip')
      return v.readyState>=2 && !v.paused && !v.seeking && v.currentTime>.25
    },null,{timeout:12000})
    movies.push(await p.evaluate(()=>{
      const v=document.querySelector('#clip')
      return [v.duration,v.videoWidth,v.videoHeight,v.currentTime]
    }))
  }
  for(const name of ['studio','circuit']){
    await play(name)
    await p.click('#close')
    await p.waitForFunction(()=>document.querySelector('#clip').paused)
  }
  await p.click('[data-model=kora]')
  await play('travel')
  await p.waitForFunction(()=>+document.querySelector('#cursor').value>=5)
  const record=async()=>{
    await p.waitForFunction(()=>{const v=document.querySelector('#clip');return v.paused&&!v.seeking})
    frames.push(await p.evaluate(()=>{
      const e=id=>document.getElementById(id)
      return [+e('cursor').value,Math.floor(30*e('clip').currentTime),parseInt(e('displacement').innerText),
        parseInt(e('length').innerText),Number(e('load').innerText.replace(/\D/g,'')),parseInt(e('touch').innerText)]
    }))
  }
  await p.click('#bump')
  await record()
  await view(390,844,'bump-mobile')
  await p.click('#launch')
  await record()
  await view(844,390,'jump-mobile')
  await p.keyboard.press('ArrowRight')
  await record()
  await p.click('[data-tick="-1"]')
  await record()
  await p.click('#landing')
  await record()
  await view(1440,900,'landing')
  await p.locator('#cursor').focus()
  for(const key of ['End','Home']){
    await p.keyboard.press(key)
    await record()
  }
  await p.keyboard.press('Escape')
  await p.click('#language')
  await play('travel')
  await p.click('#launch')
  await record()
  await view(1280,720,'jump')
  await p.click('#close')
  // The deep link shares the same viewer and chart. Toggle the source
  // without losing the chosen viewpoint, even after a language change.
  await p.goto(url+'#regent')
  await p.waitForFunction(()=>document.querySelector('#name').textContent==='Regent LX')
  await view(1440,900,'regent',true)
  await view(320,612,'regent-small',true)
  await view(992,716,'regent-laptop')
  await p.setViewportSize({width:1280,height:900})
  let regent=0
  for(const mode of ['studio','detail','editor','lamps','circuit']){
    await p.click('[data-mode='+mode+']')
    const compare=['studio','detail','circuit','lamps'].includes(mode)
    expect(await p.isVisible('#backend')===compare,'unexpected toggle '+mode)
    const n=await p.locator('#shots button').count()
    for(let i=0;i<n;i++){
      const slug='[data-index="'+i+'"]'
      await p.click(slug)
      await ready()
      const src=await p.getAttribute('#view','src')
      expect(src.startsWith('regent/'),'regent shot')
      regent++
      if(compare){
        await p.click('[data-second=true]')
        await ready()
        const next=await p.getAttribute('#view','src')
        expect(next===src.replace('regent/clear-','regent/fog-').replace('regent-lamps-','regent-web-lamps-').replace('-metal-','-web-').replace('regent/metal-','regent/blender-'),'source '+src)
        expect(await p.getAttribute(slug,'aria-pressed')==='true','lost angle')
        if(i===1 && mode==='detail'){
          await p.click('#language')
          expect(next===await p.getAttribute('#view','src'),'source lost after translation')
          await p.evaluate(()=>scrollTo(0,0))
          await view(390,830,'regent-bay',true)
          await p.setViewportSize({width:1280,height:900})
        }
        await p.click('[data-second=false]')
        regent++
      }
    }
  }
  expect(regent===80,'Regent count '+regent)
  expect(await p.innerText('[data-film=studio] time')==='0:36','wrong duration')
  await play('studio')
  expect((await p.getAttribute('#clip','src')).endsWith('regent/showcase.mp4'),'regent studio')
  await p.click('#close')
  await p.waitForFunction(()=>document.querySelector('#clip').paused)
  await play('circuit')
  expect((await p.getAttribute('#clip','src')).endsWith('regent/regent.mp4'),'regent movie')
  await p.click('#close')
  await p.goto(url+'#regent-grid')
  await p.waitForFunction(()=>document.querySelector('#view').src.endsWith('regent/clear-front.png'))
  await view(1280,800,'regent-grid')
  await p.click('[data-second=true]')
  await ready()
  expect((await p.getAttribute('#view','src')).endsWith('regent/fog-front.png'),'fog comparison')
  await p.click('[data-index="1"]')
  await ready()
  expect((await p.getAttribute('#view','src')).endsWith('regent/fog-profile.png'),'fog retained')
  await view(320,714,'regent-fog',true)
  await p.click('[data-index="2"]')
  expect((await p.getAttribute('#view','src')).endsWith('regent/ts-metal-start.png'),'fog changed platform')
  await p.click('[data-second=true]')
  await ready()
  expect((await p.getAttribute('#view','src')).endsWith('regent/ts-web-start.png'),'grid comparison')
  await p.setViewportSize({width:1280,height:800})
  await p.goto(url+'#regent-seat')
  await p.waitForFunction(()=>document.getElementById('regent-seat').open)
  const angle=await p.getAttribute('#view','src')
  await p.click('#at-rest')
  await p.focus('#seat-cursor')
  for(let i=0;i<32;i++){
    if(i)await p.keyboard.press('ArrowRight')
    seat.push(await p.evaluate(()=>{
      const e=id=>document.getElementById(id)
      const value=id=>parseFloat(e(id).textContent.replace(',','.'))
      const tile=lang=>{
        const img=e(lang+'-dial')
        const {top,left,width,height}=img.parentElement.getBoundingClientRect()
        const r=img.getBoundingClientRect()
        if(!img.src.endsWith('/'+lang+'-seat.png') || img.naturalWidth!==1120 || img.naturalHeight!==832 ||
           Math.abs(r.width/width-8)>.01 || Math.abs(r.height/height-4)>.01)throw Error('Wrong sheet '+lang)
        return Math.round((left-r.left)/width)+8*Math.round((top-r.top)/height)
      }
      return [+e('seat-cursor').value,tile('predicted'),tile('ts'),tile('rust'),Math.round(value('instant')*1000),
        value('seat-speed'),e('drive-state').innerText.includes('ABS'),Number.isFinite(value('predicted-shift'))?value('predicted-shift'):null,value('ts-shift'),value('rust-shift')]
    }))
  }
  expect(angle===await p.getAttribute('#view','src'),'range changed main picture')
  await p.click('#most-shift')
  expect(+await p.inputValue('#seat-cursor')===seat.reduce((k,v,i)=>v[7]>seat[k][7]?i:k,0),'wrong maximum drift')
  await view(1200,840,'regent-compare')
  await p.click('#top-speed')
  expect(await p.inputValue('#seat-cursor')==='22','wrong peak')
  expect(['Görünmüyor','Obscured'].includes(await p.innerText('#predicted-shift')),'missing visibility label')
  await view(1440,900,'regent-speed')
  await p.click('#abs')
  expect((await p.innerText('#drive-state')).includes('ABS'),'wrong braking frame')
  const active=await p.inputValue('#seat-cursor')
  await p.click('#language')
  expect(await p.inputValue('#seat-cursor')===active,'language changed timestamp')
  await p.evaluate(()=>scrollTo(0,0))
  await view(320,640,'regent-abs',true)
  await p.click('#regent-seat summary')
  expect(!await p.isVisible('#seat-cursor'),'fold driver study')
  await p.click('[data-model=coupe]')
  expect(!await p.isVisible('#regent-seat'),'driver study on another vehicle')
  expect(!await p.isVisible('#backend'),'source toggle leftover')
  expect(!errors.length,errors.join('\n'))
  return 'R03-'+encodeURIComponent(JSON.stringify({movies,shots,frames,seat}))+'-end'
}

mkdirSync(join(engine,'.tools'),{recursive:true})
const folder=mkdtempSync(join(engine,'.tools','r03-gallery-'))
const dir=join(engine,'output','vehicles')
const read=name=>JSON.parse(readFileSync(join(dir,name+'.json'),'utf8'))
const data=travelSeries(read('travel'),circuit(),read('before-travel'))
const url=pathToFileURL(join(dir,'index.html')).href
console.log(folder)
const payload=await chrome(run=>run('run-code','page=>('+gallery.toString()+')(page,'+JSON.stringify(url)+','+JSON.stringify(folder)+')'))
const {movies,shots,frames,seat}=JSON.parse(decodeURIComponent(payload.match(/R03-(\S+?)-end/)[1]))
assert.deepEqual(movies.slice(0,3).map(m=>m.slice(0,3)),[[32,1920,1080],[27,1280,720],[20,1920,1080]])
assert(movies[0][3]>16)
const [b,j,l]=data.marks
assert.deepEqual(frames,[b,j,j+1,j,l,599,0,j].map(i=>{
  const [,travel,length,load,,contacts]=data.samples[i]
  return [i,i,travel,length,load,contacts]
}))
assert.deepEqual(movies.slice(3).map(m=>m.slice(0,3)),[[20,1920,1080],[36,1920,1080],[27,1280,720]])
assert.deepEqual(seat,seatSeries(read('regent/ts-seat'),read('regent/rust-seat'),read('regent/predicted-seat')).map(
  ({ms,kmh,abs,predictedPx,tsPx,rustPx},i)=>[i,i,i,i,ms,kmh,abs,predictedPx,tsPx,rustPx]))
console.log('R03 + R07 · 134 görüntü seçimi ·',seat.length,'üçlü gösterge karşılaştırması ·',shots.length,'ekran boyutu ve durum · 2 dil · 5 film ·',frames.length,'eşzamanlı kare')
