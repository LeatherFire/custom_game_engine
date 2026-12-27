// The standalone package gets real mouse and keyboard events. Do not preload
// switch variants or inject debug bindings here. MCP reads the AI02 result only.
import assert from 'node:assert/strict'
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/serve.mjs'
import {json} from '../projects/project.mjs'
import {read,inspect,buildGame} from '../interiors/verify.mjs'
import {hash} from '../interiors/inspect.mjs'
import {nightProject} from './create.mjs'
import {files,verify} from './inventory.mjs'
import {route} from './route.mjs'

const names=['metal','web','entry','guide','english','standby','night','pass','tour','free','hidden','controls']
async function play(page,{url,buttons,clicks,out}){
  const seen=new Set(),errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  page.on('response',res=>{
    if(!res.ok())errors.push(res.url()+' '+res.status())
    if(res.url().startsWith(url+'assets/night/'))seen.add(res.url().slice(url.length))
  })
  await page.setViewportSize({width:768,height:512})
  const begin=Date.now()
  await page.goto(url)
  const ready=()=>page.waitForFunction(()=>document.body.dataset.ready==='true',null,{timeout:60000})
  await ready()
  const startup=Date.now()-begin
  const show=async(name,wait=860)=>{
    await ready()
    await page.evaluate(async wait=>{
      const canvas=document.querySelector('canvas')
      if(canvas.width!==768||canvas.height!==512)throw Error('Unexpected display size')
      const start=performance.now()
      for(let i=0;i<12||performance.now()-start<wait;i++)await new Promise(requestAnimationFrame)
      await canvas.getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
    },wait)
    await ready()
    await page.screenshot({path:out+'/'+name+'.png'})
    if(errors.length)throw Error(errors.join('\n'))
  }
  const click=id=>{
    const [x,y,w,h]=buttons[id]
    return page.mouse.click(x+w/2,y+h/2)
  }
  const select=async(id,model)=>{
    const [u,v]=clicks[id]
    const path='assets/night/'+model+'.glb'
    if(seen.has(path))throw Error('Expected a cold switch for '+path)
    const load=page.waitForResponse(response=>response.url()===url+path,{timeout:8000})
    await page.mouse.click(384+(u-.5)*512*16/9,v*512)
    await load
  }
  await show('entry',2900)
  await click('guide')
  await show('guide')
  await click('lang')
  await show('english')
  await click('guide')
  await page.waitForTimeout(300)
  await select('hold','hold')
  await show('standby')
  await select('night','unlit')
  await show('night')
  await select('pass','ready')
  await show('pass')
  await click('visit')
  await show('tour',2100)
  await page.keyboard.down('w')
  await page.waitForTimeout(319)
  await page.keyboard.up('w')
  await show('free')
  await page.keyboard.press('Escape')
  await show('hidden')
  await page.mouse.click(448,489)
  await show('controls')
  return 'NIGHT_PROJECT '+encodeURIComponent(JSON.stringify({
    startup,requests:[...seen].sort(),errors,chrome:await page.evaluate(()=>navigator.userAgent.match(/Chrome\/[0-9.]+/)[0])
  }))+' END'
}

const photo=(out,key)=>join(out,key+'.png')
async function capture(source){
  mkdirSync('output/playwright',{recursive:true})
  const work=mkdtempSync(resolve('output/playwright/i02-game-'))
  const root=source?resolve(source):nightProject(join(work,'Gece Vardiyası'))
  const out=join(work,'project')
  console.log('I02 ·',out)
  mkdirSync(out)
  if(!source)buildGame(root)
  const packageFiles=inspect(root)
  const reports=await read(root,out)
  const server=await serve(join(root,'dist/web'))
  try{
    const url='http://127.0.0.1:'+server.address().port+'/'
    const clicks=Object.fromEntries(route.filter(r=>r.click).map(r=>[r.name,r.click]))
    const args=JSON.stringify({url,buttons:reports.web.buttons,clicks,out})
    const result=await chrome(run=>run('run-code','page=>('+play.toString()+')(page,'+args+')'))
    const m=/NIGHT_PROJECT (\S+) END/.exec(result)
    if(!m)throw Error(result.slice(0,700))
    const browser=JSON.parse(decodeURIComponent(m[1]))
    const images=Object.fromEntries(names.map(key=>[key,hash(photo(out,key))]))
    writeFileSync(join(out,'test.json'),json({packageFiles,reports,browser,images}))
  }finally{ server.close() }
  return out
}

function check(out){
  const {packageFiles,reports,browser,images}=JSON.parse(readFileSync(join(out,'test.json')))
  assert.equal(packageFiles.assets,files().length)
  assert(packageFiles.files>=verify())
  assert.deepEqual(reports.metal,reports.web)
  const {buttons,counts,frame}=reports.web
  assert.equal(frame,32)
  for(const name of ['lang','guide','visit']){
    const rect=buttons[name]
    assert(rect&&rect[1]===buttons.guide[1]&&rect[3]===44,name+' wraps')
  }
  assert(!reports.web.issues.length)
  assert(counts.objects>50&&counts.lights>20&&counts.models>35)
  assert.equal(browser.errors.length,0)
  assert.match(browser.chrome,/^Chrome\//)
  assert(browser.startup>0)
  for(const id of ['hold.glb','unlit.glb','ready.glb','room.wav','storm.wav','vent.wav','relay.wav'])
    assert(browser.requests.includes('assets/night/'+id),id)
  for(const key of names){
    const file=photo(out,key),img=readFileSync(file)
    assert.deepEqual([img.readUInt32BE(16),img.readUInt32BE(20)],[768,512])
    assert.equal(images[key],hash(file))
  }
  console.log('I02 · TS, Metal, WebGPU, UI, MCP',packageFiles,counts)
}
if(import.meta.main){
  const [, ,mode,directory]=process.argv
  if(mode&&!['--built','--check'].includes(mode))throw Error('Use --built PROJECT or --check EVIDENCE')
  if(mode==='--built'&&!directory)throw Error('Missing project directory')
  check(mode==='--check'?directory??'output/night/project':await capture(directory))
}
