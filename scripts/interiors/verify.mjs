// A separate test controls Chrome. The read-only server only supplies
// bounds, diagnostics and image bytes from one explicitly named project.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {connect} from '../mcp/client.mjs'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/serve.mjs'
import {readProject,engine,json} from '../projects/project.mjs'
import {resources} from '../projects/resources.mjs'
import {rooms} from './create.mjs'
import {hash} from './inspect.mjs'

const pages=['first','evening','detail','dark','clean','restored','return','wide','dim']
const frames=['metal','web',...pages]
const file=(out,name)=>join(out,name+'.png')
const btn=['other','angle','light','reset']
async function play(page,{url,out,buttons}){
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  page.on('response',r=>{if(!r.ok())errors.push(r.url())})
  await page.setViewportSize({width:768,height:512})
  await page.goto(url)
  const show=async name=>{
    await page.waitForFunction(()=>document.body.dataset.ready==='true')
    await page.evaluate(async settle=>{
      const start=performance.now()
      // Unlike the frame-32 evidence, live exposure adapts in seconds.
      for(let i=0;i<32||performance.now()-start<settle;i++)await new Promise(requestAnimationFrame)
      await document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
    },['first','wide','clean','restored','return'].includes(name)?3200:750)
    await page.screenshot({path:out+'/'+name+'.png'})
  }
  const click=async id=>{
    const [x,y,w,h]=buttons[id]
    await page.mouse.click(x+w/2,y+h/2)
    await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))))
  }
  await show('first')
  await click('other')
  await page.waitForFunction(()=>performance.getEntriesByType('resource')
    .some(r=>r.name.endsWith('/assets/interiors/listening-room.glb')))
  await show('evening')
  await click('angle')
  await show('detail')
  await click('light')
  await show('dark')
  await click('light')
  await page.keyboard.press('Escape')
  await show('clean')
  await page.mouse.click(523,289)
  await show('restored')
  await click('other')
  await show('return')
  await click('reset')
  await show('wide')
  await click('light')
  await show('dim')
  if(errors.length)throw Error(errors.join('\n'))
  return 'ROOM_OK'
}

async function read(root,out){
  const api=await connect(['--project',root])
  const reports={}
  try{
    for(const platform of ['metal','web']){
      const snap=await api.call('snapshot',{platform,image:true})
      assert.equal(snap.stale,false)
      assert(snap.frame.id.endsWith('/32'))
      const pin=snap.pin
      const ui=await api.call('items',{pin,group:'ui'})
      const models=await api.call('items',{pin,group:'models'})
      const photo=await api.call('image',{pin})
      const issues=await api.call('items',{pin,group:'issues'})
      for(const data of [ui,models,photo,issues])assert.equal(data.frameId,snap.frame.id)
      assert(models.items.every(x=>x.loaded))
      const buttons=Object.fromEntries(ui.items.filter(n=>n.role==='button'&&n.enabled).map(n=>[n.id,n.bounds]))
      writeFileSync(file(out,platform),photo.bytes)
      assert.equal(hash(file(out,platform)),photo.sha256)
      reports[platform]={counts:snap.counts,buttons,frame:32,issues:issues.items.map(x=>x.code)}
    }
  }finally{await api.close()}
  assert.deepEqual(reports.metal,reports.web)
  return reports
}

function inspect(root){
  const {game}=readProject(root)
  const files=resources(root,game)
  const app=join(root,'dist',game.title+'.app')
  const web=join(root,'dist/web'),mac=join(app,'Contents/Resources')
  execFileSync('codesign',['--verify','--strict',app])
  for(const [name,path] of files){
    for(const base of [web,mac])assert.equal(hash(join(base,name)),hash(path),name)
  }
  for(const folder of [web,mac])for(const path of readdirSync(folder,{recursive:true}))
    assert(!/(\.rs$|\.ts$|\.mjs$|\.map$|editor\/|mcp\/|\.luma\/|\.env$)/.test(path),path)
  return {assets:game.assets.length,files:files.size,images:[...files.keys()].filter(x=>x.endsWith('.png')).length}
}

function measure(path){
  const rgb=execFileSync('ffmpeg',['-nostdin','-v','error','-i',path,'-pix_fmt','rgb24','-f','rawvideo','pipe:1'],
    {maxBuffer:2*1024*1024})
  assert.equal(rgb.length,768*512*3)
  function mean(x0,y0,x1,y1){
    let sum=0
    for(let y=y0;y<y1;y++)for(let x=x0;x<x1;x++){
      const i=3*(y*768+x)
      sum+=rgb[i]+rgb[i+1]+rgb[i+2]
    }
    return +(sum/(3*(x1-x0)*(y1-y0))).toFixed(3)
  }
  return {scene:mean(321,0,768,512),panel:mean(20,298,316,490),sha256:hash(path)}
}

function check(out){
  const {reports,packageFiles,images}=JSON.parse(readFileSync(join(out,'test.json')))
  assert.deepEqual(reports.metal,reports.web)
  const {counts,buttons,issues}=reports.web
  assert.equal(counts.objects,40)
  assert.equal(counts.models,16)
  assert.deepEqual(issues,['WIND_NAME_DEPENDENT'])
  assert.equal(packageFiles.assets,29)
  assert(packageFiles.images>=30)
  assert.deepEqual(Object.keys(buttons).sort(),btn.slice().sort())
  for(const id of frames)assert.equal(images[id].sha256,hash(file(out,id)))
  const level=id=>images[id].scene
  assert(level('first')>level('evening')+30)
  assert(level('detail')>level('dark')+8)
  assert(Math.abs(level('clean')-level('restored'))<5)
  assert(Math.abs(images.clean.panel-images.restored.panel)>4)
  assert(level('return')>level('restored')+35)
  assert(Math.abs(level('wide')-level('first'))<12)
  assert(level('wide')>level('dim')+3&&level('dim')>10)
  console.log('J01 · TS · MCP × 2 ·',packageFiles,'·',frames.length,'PNG')
}

async function verify(source){
  mkdirSync('output/playwright',{recursive:true})
  const run=mkdtempSync(resolve('output/playwright/i01-demo-'))
  const root=source?resolve(source):rooms(join(run,'İki Oda'))
  const out=join(run,'project')
  mkdirSync(out)
  console.log(run)
  if(!source){
    for(const args of [['diagnose','--platform','both','--steps','32'],['package']])
      execFileSync(process.execPath,[join(engine,'scripts/luma.mjs'),args[0],root,...args.slice(1)],{stdio:'inherit'})
    execFileSync(join(root,'dist/İki Oda.app/Contents/MacOS/luma-player'),['--smoke'],{stdio:'inherit'})
  }
  const packageFiles=inspect(root)
  const reports=await read(root,out)
  const server=await serve(join(root,'dist/web'))
  try{
    const url='http://127.0.0.1:'+server.address().port+'/'
    const args=JSON.stringify({url,out,buttons:reports.web.buttons})
    const result=await chrome(run=>run('run-code','page=>('+play.toString()+')(page,'+args+')'))
    assert(result.includes('ROOM_OK'),result.slice(0,500))
  }finally{server.close()}
  const images=Object.fromEntries(frames.map(id=>[id,measure(file(out,id))]))
  writeFileSync(join(out,'test.json'),json({reports,packageFiles,images}))
  check(out)
}
if(process.argv.includes('--check'))check(process.argv[3]??'output/interiors/project')
else await verify(process.argv[2])
