// Repeat the Metal two-car lamp test on WebGPU in a disposable project.
// Compare the recorded pixels in a common colour space, before gallery resizing.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,cpSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {bundle,writeBundle} from '../projects/build.mjs'
import {serve} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'
import {json,engine} from '../projects/project.mjs'
import {sceneFile} from '../projects/resources.mjs'
import {createCircuit} from './create.mjs'
import {createRegent} from './regent.mjs'

const states=['off','brake','reverse','both','reset']

async function capture(page,url,base,steps){
  const errors=[]
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  page.on('pageerror',e=>errors.push(String(e)))
  await page.setViewportSize({width:1600,height:900})
  await page.goto(url)
  const frames=[]
  try{
    await page.waitForFunction(()=>document.querySelector('#status').hidden,null,{timeout:40000})
    await page.evaluate(async ()=>{
      const {WebEngine}=await import(new URL('luma.js',location.href).href)
      const tick=WebEngine.prototype.tick
      const sample=window.sample={frames:0}
      WebEngine.prototype.tick=function(...args){
        const v=tick.apply(this,args)
        const cars=Object.values(JSON.parse(this.character_frame()).vehicles)
        sample.cars=cars.map(({gear,speed,shifting,position})=>({gear,speed,shifting,position}))
        sample.frames++
        return v
      }
    })
    for(const state of steps) {
      const reverse=state==='reverse'||state==='both'
      const brake=state==='brake'||state==='both'
      for(const [key,pressed] of [['w',brake],['d',reverse]]) {
        if(pressed)await page.keyboard.down(key)
        else await page.keyboard.up(key)
      }
      if(state==='reset')await page.mouse.click(140,146)
      await page.waitForFunction(g=>sample.cars?.length===2 && sample.cars[0].gear===g &&
        sample.cars.every(c=>!c.shifting && Math.abs(c.speed)<.01),reverse?-1:1,{timeout:18000})
      const count=await page.evaluate(()=>sample.frames)
      await page.waitForFunction(n=>sample.frames>=n,count+38,{timeout:18000})
      const {cars}=await page.evaluate(async()=>{
        const {device}=document.querySelector('canvas').getContext('webgpu').getConfiguration()
        await device.queue.onSubmittedWorkDone()
        return sample
      })
      frames.push({case:state,gear:cars[0].gear,brake,control:cars[1].gear})
      await page.screenshot({path:base+'-'+state+'.png'})
    }
    if(errors.length)throw Error(errors.join('\n'))
    return 'lamps-'+encodeURIComponent(JSON.stringify(frames))+'-end'
  }catch(err){
    await page.screenshot({path:base+'-failure.png'})
    throw Error(err+' '+JSON.stringify(errors))
  }
}

function rgb(file){
  const frame=execFileSync('ffmpeg',['-v','error','-i',file,'-frames:v','1','-pix_fmt','rgb24',
    '-f','rawvideo','-'],{maxBuffer:5*1024*1024})
  assert.equal(frame.length,1600*900*3)
  return frame
}

// Parked pit view only. A volume on the windscreen used to insert an
// opaque band across the road. The rectangle excludes the dash and A posts.
export function windshield(file){
  const frame=rgb(file)
  const rect=[615,198,331,92]
  const [left,top,w,h]=rect
  let dark=0
  for(let y=top;y<top+h;y++)for(let x=left;x<left+w;x++){
    const i=(y*1600+x)*3
    if(Math.max(frame[i],frame[i+1],frame[i+2])<100)dark++
  }
  return {rect,dark}
}

// The car band matches the Metal readback. Keep the floor separate. Screen
// reflections are view-dependent, so do not equate their change to a light.
export function compareLamps(base,steps=states){
  const rest=rgb(base+'-off.png')
  return steps.map(name=>{
    const image=name==='off'?rest:rgb(base+'-'+name+'.png')
    const red=[0,0],white=[0,0],floor=[0,0]
    for(let y=225;y<900;y++)for(let x=0;x<1600;x++){
      const i=(y*1600+x)*3,j=Number(x>=800)
      const r=image[i]-rest[i],g=image[i+1]-rest[i+1],b=image[i+2]-rest[i+2]
      if(y<=600){
        if(r>25 && r>g+14 && r>b+14)red[j]++
        if(Math.min(r,g,b)>45 && image[i+2]>160 && Math.abs(image[i]-image[i+2])<28)white[j]++
      }else if(y>=702 && r>15 && r>g+8 && r>b+8)floor[j]++
    }
    return {red,white,floor}
  })
}

export async function checkLamps(root,proof,id){
  const fresh=id==='regent'?createRegent:createCircuit
  const project=fresh(root+'-lamps-'+id,'ts')
  const path=sceneFile('main')
  const template=JSON.parse(readFileSync(join(project,path))).nodes.find(n=>n.id===id)
  const h=template.transform.position[1]
  const dx=h>.72?1.54:1.36
  const nodes=[-dx,dx].map(x=>({id:x<0?'left':'right',transform:{position:[x,h,0]},vehicle:template.vehicle}))
  writeFileSync(join(project,path),json({schema:1,nodes}))
  copyFileSync(join(engine,'scripts/vehicles/lamps.ts'),join(project,'src/main.ts'))
  const web=join(project,'test-web')
  cpSync(join(root,'dist/web'),web,{recursive:true})
  copyFileSync(join(project,path),join(web,path))
  writeBundle(web,await bundle(project),'web')
  const base=join(proof,id+'-web-lamps')
  const server=await serve(web,0)
  try{
    const args=['http://127.0.0.1:'+server.address().port+'/',base,states].map(x=>JSON.stringify(x)).join(',')
    const raw=await chrome(run=>run('run-code','page=>('+capture.toString()+')(page,'+args+')'))
    const encoded=raw.match(/lamps-(\S+?)-end/)
    if(!encoded)throw Error(raw.slice(0,950))
    const frames=JSON.parse(decodeURIComponent(encoded[1]))
    const pixels=compareLamps(base)
    const result=frames.map((frame,i)=>({...frame,...pixels[i]}))
    for(const [i,frame]of result.entries()){
      assert.equal(frame.case,states[i])
      assert.equal(frame.control,1)
    }
    writeFileSync(base+'.json',json(result))
    const metal=join(proof,id+'-lamps')
    const first=JSON.parse(readFileSync(metal+'.json'))
    const samples=compareLamps(metal)
    first.forEach((s,i)=>{
      assert.deepEqual(s.red,samples[i].red)
      assert.deepEqual(s.white,samples[i].white)
      s.floor=samples[i].floor
    })
    writeFileSync(metal+'.json',json(first))
    console.log('WebGPU',id,result)
  }finally{server.close()}
}
if(import.meta.main)await checkLamps(resolve(process.argv[2]),resolve(process.argv[3]),process.argv[4])
