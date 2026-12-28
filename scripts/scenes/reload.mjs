// Run only on our disposable UI07 fixture. The dev player must not restart
// when an invalid file replaces the active scene. Observe commands in Chrome.
import assert from 'node:assert/strict'
import {readFileSync,renameSync,rmSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {prepare} from '../projects/build.mjs'
import {serve,watchGame} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'
import {readProject,json} from '../projects/project.mjs'
import {sha} from '../diagnostics/compile.mjs'

async function initialize(page,url){
  await page.setViewportSize({width:960,height:600})
  await page.goto(url)
  await page.waitForFunction(()=>document.querySelector('#status').hidden && !!globalThis.engineFrame,null,{timeout:25000})
  await page.evaluate(async()=>{
    const {WebEngine}=await import(new URL('luma.js',location.href).href)
    const run=WebEngine.prototype.tick
    globalThis.eventsForTest=[]
    WebEngine.prototype.tick=function(...args){
      const value=run.apply(this,args)
      if(args[0][0]===0)eventsForTest.push(args[0].length)
      return value
    }
  })
}
export async function refresh(root,proof){
  const file=join(root,'scenes/main.luma.scene.json')
  const doc=readFileSync(file,'utf8')
  const next=JSON.parse(doc)
  next.nodes.find(n=>n.id==='chair-west').transform.position[0]+=.37
  const {dir,source}=await prepare(readProject(root),['web'],true)
  let stop,server,ready
  const write=bytes=>new Promise((resolve,reject)=>{
    const timer=setTimeout(()=>reject(Error('Scene file watcher timed out')),30000)
    ready=err=>{clearTimeout(timer);resolve(err)}
    writeFileSync(file+'.tmp',bytes)
    renameSync(file+'.tmp',file)
  })
  const bundle=()=>sha(readFileSync(join(dir,'game.js')))
  try{
    stop=await watchGame(root,dir,'web',source,err=>ready?.(err))
    server=await serve(dir,0)
    const url='http://127.0.0.1:'+server.address().port+'/'
    const first=bundle()
    return await chrome(async run=>{
      await run('run-code','page=>('+initialize.toString()+')(page,'+JSON.stringify(url)+')')
      const invalid=await write('{"schema":77,"nodes":[]}')
      assert.match(invalid?.message??'',/SCENE_DOCUMENT/)
      assert.equal(first,bundle())
      assert.equal(await write(json(next)),null)
      assert.notEqual(first,bundle())
      const second=bundle()
      await run('run-code',`async page=>{
        await page.waitForFunction(()=>eventsForTest.length===1 && document.querySelector('#status').hidden,null,{timeout:25000})
        await page.evaluate(async()=>{for(let i=0;i<22;i++)await new Promise(requestAnimationFrame)})
        await page.screenshot({path:${JSON.stringify(join(proof,'hot-web.png'))}})
      }`)
      assert.equal(await write(doc),null)
      assert.equal(first,bundle())
      await run('run-code',`async page=>{
        await page.waitForFunction(()=>eventsForTest.length===2 && document.querySelector('#status').hidden,null,{timeout:25000})
      }`)
      return {lastGoodOnError:true,changed:true,restored:true,reloads:2,bundle:first,updated:second}
    })
  }finally{
    stop?.()
    server?.close()
    if(readFileSync(file,'utf8')!==doc)writeFileSync(file,doc)
    rmSync(dir,{recursive:true,force:true})
  }
}
