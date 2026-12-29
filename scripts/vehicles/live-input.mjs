// U06 · Run only on the new IJKL fixture created by remap.mjs.
// Use the development player and the ordinary TypeScript file watcher.
import assert from 'node:assert/strict'
import {readFileSync,rmSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {chrome} from '../projects/browser.mjs'
import {prepare} from '../projects/build.mjs'
import {readProject,json} from '../projects/project.mjs'
import {serve,watchGame} from '../projects/run.mjs'

async function hold(page,url) {
  await page.setViewportSize({width:1152,height:720})
  await page.goto(url)
  await page.bringToFront()
  await page.waitForFunction(()=>document.querySelector('#status').hidden && !!globalThis.engineFrame)
  await page.evaluate(async()=>{
    const {WebEngine}=await import(new URL('luma.js',location.href).href)
    const tick=WebEngine.prototype.tick
    window.check={reloads:0,speed:0,failed:false}
    const log=console.error
    console.error=(...args)=>{check.failed=true;log(...args)}
    WebEngine.prototype.tick=function(...args){
      const output=tick.apply(this,args)
      if(args[0][0]===0)check.reloads++
      check.speed=Object.values(JSON.parse(this.character_frame()).vehicles)[0].speed
      return output
    }
  })
  await page.keyboard.down('i')
  await page.waitForFunction(()=>check.speed>3)
}

async function after(page,path) {
  await page.waitForFunction(()=>check.failed||(check.reloads===1&&check.speed>3),null,{timeout:25000})
  await page.keyboard.up('i')
  await page.screenshot({path})
  return 'U06-'+encodeURIComponent(await page.evaluate(()=>JSON.stringify(check)))+'-end'
}

export async function liveInput(root,out) {
  const file=join(root,'src/main.ts')
  const before=readFileSync(file,'utf8')
  const mark='scene.onUpdate(({input})=>{'
  const sourceCheck=before.replace(mark,mark+`
    if (showHints && (!input.held('throttle') || input.bindings('throttle')[0]?.source !== 'KeyI')) {
      throw Error('input lost on reload')
    }`)
  assert.notEqual(sourceCheck,before)
  const {dir,source}=await prepare(readProject(root),['web'],true)
  let server,stop
  try{
    server=await serve(dir,0)
    const url='http://127.0.0.1:'+server.address().port+'/'
    await chrome(async run=>{
      await run('run-code','page=>('+hold.toString()+')(page,'+JSON.stringify(url)+')')
      let finish
      stop=await watchGame(root,dir,'web',source,e=>finish?.(e))
      const error=await new Promise((ok,fail)=>{
        const timeout=setTimeout(()=>fail(Error('No hot refresh')),25000)
        finish=e=>{clearTimeout(timeout);ok(e)}
        writeFileSync(file,sourceCheck)
      })
      if(error)throw error
      const raw=await run('run-code','page=>('+after.toString()+')(page,'+JSON.stringify(join(out,'hot.png'))+')')
      const result=JSON.parse(decodeURIComponent(raw.match(/U06-(\S+?)-end/)[1]))
      assert.equal(result.failed,false)
      assert.equal(result.reloads,1)
      assert(result.speed>3)
      console.log('U06 · held input across reload',result)
      writeFileSync(join(out,'hot.json'),json(result),{flag:'wx'})
    })
  }finally{
    stop?.()
    server?.close()
    if(readFileSync(file,'utf8')===sourceCheck) writeFileSync(file,before)
    rmSync(dir,{recursive:true,force:true})
  }
}
