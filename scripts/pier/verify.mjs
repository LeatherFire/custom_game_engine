// K06 · inspect the packaged player in Chrome. Only edit disposable D1 copies.
// The second shot goes through the game's mounted TS or Rust camera.
import assert from 'node:assert/strict'
import {pixels} from '../preview/frames.mjs'
import {cpSync,mkdirSync,rmSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {serve} from '../projects/run.mjs'
import {bundle,writeBundle} from '../projects/build.mjs'
import {chrome} from '../projects/browser.mjs'
import {json,text} from '../projects/project.mjs'

async function scene(page,url,prefix,rust) {
  const errors=[]
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.setViewportSize({width:1280,height:720})
  await page.goto(url)
  await page.bringToFront()
  const wait=async(fn,arg=null)=>{
    try{await page.waitForFunction(fn,arg,{timeout:45000})}
    catch(e){
      await page.screenshot({path:prefix+'-error.png'})
      const info=await page.evaluate(()=>({status:document.querySelector('#status')?.textContent,
        frames:window.pierFrames?.length,latest:window.pierFrames?.at(-1)}))
      throw Error(String(e)+' '+JSON.stringify({errors,info}))
    }
  }
  await wait(()=>document.querySelector('#status').hidden)
  await page.evaluate(async rust=>{
    const {WebEngine}=await import(new URL(rust?'game.js':'luma.js',location.href).href)
    const method=rust?'tick_rust':'tick'
    const original=WebEngine.prototype[method]
    window.pierFrames=[]
    WebEngine.prototype[method]=function(...args){
      const result=original.apply(this,args)
      const {speed,position,wheels}=Object.values(JSON.parse(this.character_frame()).vehicles)[0]
      pierFrames.push({speed,position,touch:wheels.filter(w=>w.contact).length})
      return result
    }
  },rust)
  const sample=()=>page.evaluate(()=>pierFrames.at(-1))
  await wait(()=>pierFrames.length>=68)
  const rest=await sample()
  await page.screenshot({path:prefix+'-street.png'})
  await page.keyboard.press('c')
  const t=await page.evaluate(()=>pierFrames.length)
  await wait(t=>pierFrames.length>=t+68,t)
  const mounted=await sample()
  await page.screenshot({path:prefix+'-car.png'})
  await page.keyboard.down('w')
  await wait(()=>pierFrames.at(-1).speed>5)
  await page.keyboard.up('w')
  const rolling=await sample()
  await page.screenshot({path:prefix+'-go.png'})
  return 'K06-'+encodeURIComponent(JSON.stringify({rest,mounted,rolling,errors}))+'-end'
}

export function delta(a,b) {
  const x=pixels(a).rgb, y=pixels(b).rgb
  assert.equal(x.length,y.length)
  let total=0
  for(let i=0;i<x.length;i++)total+=Math.abs(x[i]-y[i])
  return +(total/x.length).toFixed(3)
}
export async function pierWeb(project,out){
  const game=JSON.parse(text(join(project,'Game.json')))
  const rust=game.language==='rust'
  const path='scenes/main.luma.scene.json'
  const doc=JSON.parse(text(join(project,path)))
  const camera=doc.nodes.find(n=>n.camera)?.camera
  assert.equal(camera?.style?.preset,'line')
  mkdirSync(out)
  const temp=join(out,'copy')
  const web=join(temp,'dist/web')
  cpSync(join(project,'dist/web'),web,{recursive:true})
  if(!rust){
    for(const file of ['Game.json','src','scenes','tsconfig.json','assets','licenses'])cpSync(join(project,file),join(temp,file),{recursive:true})
    const config=JSON.parse(text(join(temp,'tsconfig.json')))
    config.compilerOptions.paths.luma=config.compilerOptions.paths.luma.map(p=>resolve(project,p))
    writeFileSync(join(temp,'tsconfig.json'),json(config))
  }
  const observations={}
  const stats={}
  try{
    for(const [label,style] of [['line',camera.style],['print',{preset:'print',contour:75,tones:5,palette:['#173145','#5D827F','#FFF7DE','#FFCB7E']}],['standard',undefined]]){
      if(label!=='line'){
        camera.style=style
        writeFileSync(join(web,path),json(doc))
        if(!rust){
          writeFileSync(join(temp,path),json(doc))
          writeBundle(web,await bundle(temp),'web')
        }
      }
      const server=await serve(web,0)
      try{
        const args=['http://127.0.0.1:'+server.address().port+'/',join(out,label),rust].map(v=>JSON.stringify(v)).join(',')
        const raw=await chrome(run=>run('run-code','page=>('+scene.toString()+')(page,'+args+')'))
        const encoded=raw.match(/K06-(\S+?)-end/)
        if(!encoded)throw Error(raw.slice(0,800))
        const data=JSON.parse(decodeURIComponent(encoded[1]))
        console.log(label,data.rest.speed,data.rolling.speed)
        assert.deepEqual(data.errors,[])
        assert(data.rest.touch===4 && data.mounted.touch===4 && Math.abs(data.rest.speed)<.15)
        assert(data.rolling.speed>4 && data.rolling.position[2]>data.rest.position[2]+.5)
        observations[label]=data
      }finally{server.close()}
    }
    for(const shot of ['street','car']){
      for(const style of ['line','print']){
        const d=delta(join(out,style+'-'+shot+'.png'),join(out,'standard-'+shot+'.png'))
        console.log(shot,style,d)
        assert(d>5,'No visible style change')
        stats[style+'-'+shot]=d
      }
    }
    writeFileSync(join(out,'check.json'),json({language:game.language,observations,meanChannelDifference:stats}),{flag:'wx'})
  }finally{rmSync(temp,{recursive:true,force:true})}
}
if(import.meta.main){
  assert.equal(process.argv.length,4,'node scripts/pier/verify.mjs PACKAGED_PROJECT NEW_FOLDER')
  await pierWeb(resolve(process.argv[2]),resolve(process.argv[3]))
}
