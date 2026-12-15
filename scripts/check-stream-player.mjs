import {execFile} from 'node:child_process'
import {promisify} from 'node:util'
import {serve} from './dev.mjs'
import {once} from 'node:events'
import {createServer} from 'node:http'
import {mkdirSync} from 'node:fs'
import {resolve} from 'node:path'

// Exercise the actual player, including the fallback when the base is corrupt.
// Never modify the assets on disk or the application's normal dev server.
if (process.argv.length!==3) throw Error('node scripts/check-stream-player.mjs YENİ_DİZİN')
const out=resolve(process.argv[2])
mkdirSync(out)

let mode
const server=createServer((req,res)=>{
  if(mode==='corrupt'&&req.url==='/assets/nature/valley/base.lum'){
    res.writeHead(200,{'content-type':'application/octet-stream'})
    return res.end(Buffer.from([1,2,3,4,5]))
  }
  return serve(req,res)
})
server.listen(0,'127.0.0.1')
await once(server,'listening')
const origin='http://127.0.0.1:'+server.address().port
const run=async (...args)=>{
  const {stdout}=await promisify(execFile)('npx',['--yes','--package','@playwright/cli@0.1.26','playwright-cli','--session=lumavalley'+process.pid,...args],{timeout:90000})
  if(stdout.includes('### Error')) throw Error(stdout.slice(0,800))
  return stdout
}
async function check(page,origin,mode,out){
  const paths=[], errors=[]
  page.on('response',r=>{
    if(r.url().includes('assets/nature/valley')) paths.push(r.url().split('assets/nature/')[1])
    if(r.status()>=400) errors.push('HTTP '+r.status()+' '+r.url())
  })
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error') errors.push(m.text())})
  await page.setViewportSize({width:1920,height:1080})
  await page.goto(origin+'/?scene=valley&capture=1'+(mode==='off'?'&stream=off':''))
  await page.waitForFunction(()=>document.body.dataset.captured==='true',null,{timeout:25000})
  await page.screenshot({path:out+'/player-'+mode+'.png'})
  const base=paths.filter(p=>p==='valley/base.lum').length
  const full=paths.filter(p=>p==='valley.glb').length
  const pages=paths.length-base-full
  const expected = base===Number(mode!=='off') && full===Number(mode!=='normal')
    && (pages>0)===(mode==='normal') && paths.length===new Set(paths).size
  if(errors.length || !expected) throw Error(JSON.stringify({paths,errors}))
  return 'success '+[mode,base,full,pages,errors.length].join(' ')+' end'
}
try {
  await run('open','about:blank','--browser','chrome')
  console.log('mode base_requests source_requests page_requests errors')
  for(mode of ['normal','corrupt','off']){
    const args=[origin,mode,out].map(s=>JSON.stringify(s)).join(',')
    const result=await run('run-code','page => ('+check.toString()+')(page,'+args+')')
    const info=result.match(/success ([a-z0-9 ]+) end/)?.[1]
    if(!info)throw Error(result.slice(0,500))
    console.log(info)
  }
} finally {
  server.close()
  await run('close')
}
