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
import {checkPairs,metal} from './metal.mjs'

const pages=['first','evening','detail','dark','clean','restored','return','wide','dim']
const bonus=['english','turned','plain','shadows']
const current=[...pages,...bonus]
const file=(out,name)=>join(out,name+'.png')
const btn=['other','angle','light','reset']
async function play(page,{url,out,buttons,rust}){
  const errors=[]
  page.on('pageerror',e=>errors.push(String(e)))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  page.on('response',r=>{if(!r.ok())errors.push(r.url())})
  await page.setViewportSize({width:768,height:512})
  await page.goto(url)
  const show=async name=>{
    if(rust) await page.waitForFunction(()=>document.querySelector('#status')?.hidden)
    else await page.waitForFunction(()=>document.body.dataset.ready==='true')
    await page.evaluate(async settle=>{
      const start=performance.now()
      // Unlike the frame-32 evidence, live exposure adapts in seconds.
      for(let i=0;i<32||performance.now()-start<settle;i++)await new Promise(requestAnimationFrame)
      await document.querySelector('canvas').getContext('webgpu').getConfiguration().device.queue.onSubmittedWorkDone()
    },['first','wide','clean','restored','return','turned','evening','plain','shadows'].includes(name)?3200:750)
    await page.screenshot({path:out+'/'+name+'.png'})
  }
  const click=async id=>{
    const [x,y,w,h]=buttons[id]
    await page.mouse.click(x+w/2,y+h/2)
    await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))))
  }
  await show('first')
  await click('lang')
  await show('english')
  await click('shadow')
  await show('turned')
  await click('shadow')
  await click('other')
  await page.waitForFunction(()=>performance.getEntriesByType('resource')
    .some(r=>r.name.endsWith('/assets/interiors/listening-room.glb')))
  await show('evening')
  await click('shadow')
  await show('plain')
  await click('shadow')
  await show('shadows')
  await click('lang')
  await click('angle')
  await show('detail')
  await click('light')
  await show('dark')
  await click('shadow') // disabled while the room is dark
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

export async function read(root,out){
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

export function inspect(root){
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
  return {scene:mean(321,0,768,512),panel:mean(20,298,316,490),rug:mean(321,384,545,476),sha256:hash(path)}
}

function check(out,both=false){
  const {reports,packageFiles,images,edition,rust}=JSON.parse(readFileSync(join(out,'test.json')))
  assert.deepEqual(reports.metal,reports.web)
  if(both){
    assert.equal(edition,2)
    assert(rust,'İki dildeki bağımsız oyun için Rust kanıtı eksik.')
    checkPairs(join(out,'metal-pairs'))
  }
  const {counts,buttons,issues}=reports.web
  assert.equal(counts.objects,40)
  assert.equal(counts.models,16)
  assert.deepEqual(issues,['WIND_NAME_DEPENDENT'])
  assert.equal(packageFiles.assets,29)
  assert(packageFiles.images>=30)
  const controls=edition===2?[...btn,'shadow','lang']:btn.slice()
  assert.deepEqual(Object.keys(buttons).sort(),controls.sort())
  trip(out,images,edition===2?['metal','web',...current]:['metal','web',...pages])
  if(rust){
    assert.deepEqual(rust.packageFiles,packageFiles)
    assert.equal(rust.assets,rust.packageFiles.assets)
    assert.deepEqual(rust.diagnostics,['metal','web'])
    trip(join(out,'rust'),rust.images,current)
    for(const name of current)assert(Math.abs(rust.images[name].scene-images[name].scene)<12,name)
  }
  console.log('J01 · '+(rust?'TS + Rust':'TS')+' · TS MCP × 2 ·',packageFiles,
    '·',Object.keys(images).length+Object.keys(rust?.images??{}).length,'PNG')
}

function trip(out,images,frames){
  for(const id of frames)assert.equal(images[id].sha256,hash(file(out,id)))
  const level=id=>images[id].scene
  assert(level('first')>level('evening')+30)
  assert(level('detail')>level('dark')+8)
  assert(Math.abs(level('clean')-level('restored'))<5)
  assert(Math.abs(images.clean.panel-images.restored.panel)>4)
  assert(level('return')>level('restored')+35)
  assert(Math.abs(level('wide')-level('first'))<12)
  assert(level('wide')>level('dim')+3&&level('dim')>10)
  if(images.english){
    assert.notEqual(images.english.sha256,images.first.sha256)
    assert(Math.abs(level('turned')-level('first'))>1)
    assert(level('plain')>level('shadows')+.2)
    assert(Math.abs(level('evening')-level('shadows'))<6)
  }
}

async function tour(root,out,buttons,rust){
  const server=await serve(join(root,'dist/web'))
  try{
    const url='http://127.0.0.1:'+server.address().port+'/'
    const args=JSON.stringify({url,out,buttons,rust})
    const result=await chrome(run=>run('run-code','page=>('+play.toString()+')(page,'+args+')'))
    assert(result.includes('ROOM_OK'),result.slice(0,500))
  }finally{server.close()}
  const frames=rust?current:['metal','web',...current]
  return Object.fromEntries(frames.map(id=>[id,measure(file(out,id))]))
}

export function buildGame(root) {
  const {game}=readProject(root)
  const rust=game.language==='rust'
  const launch=(...args)=>execFileSync(process.execPath,[join(engine,'scripts/luma.mjs'),args[0],root,...args.slice(1)],
    {stdio:['ignore','pipe','inherit'],encoding:'utf8'})
  const data=launch('diagnose','--platform','both',...rust?[]:['--steps','32'])
  const platforms=data.trim().split('\n').map(line=>JSON.parse(line)).map(event=>{
    const r=JSON.parse(readFileSync(join(root,event.file)))
    assert.equal(event.projectId,game.id)
    if(rust){
      assert.equal(event.status,'ok')
      assert.equal(r.kind,'cargo-check')
      assert.equal(r.frame,null)
    }
    return event.platform
  }).sort()
  assert.deepEqual(platforms,['metal','web'])
  launch('package')
  const app=join(root,'dist',game.title+'.app')
  execFileSync('/bin/sh',[join(engine,'scripts/projects/check-mac.sh'),app],{stdio:'inherit'})
  return platforms
}

async function verify(source,both){
  mkdirSync('output/playwright',{recursive:true})
  const run=mkdtempSync(resolve('output/playwright/i01-demo-'))
  const root=source?resolve(source):rooms(join(run,'İki Oda'))
  const out=join(run,'project')
  mkdirSync(out)
  console.log(run)
  if(!source)buildGame(root)
  const packageFiles=inspect(root)
  const reports=await read(root,out)
  const buttons=reports.web.buttons
  const images=await tour(root,out,buttons,false)
  let rust
  if(both){
    const game=rooms(join(run,'İki Oda Rust'),undefined,'İki Oda Rust','rust')
    const diagnostics=buildGame(game)
    rust=await rustTour(root,game,out,buttons,diagnostics)
    metal(root,game,out)
  }
  writeFileSync(join(out,'test.json'),json({edition:2,reports,packageFiles,images,rust}))
  check(out,both)
}

async function rustTour(ts,root,out,buttons,diagnostics) {
  const dir=join(out,'rust')
  mkdirSync(dir)
  const {game}=readProject(root)
  assert.equal(game.language,'rust')
  const other=readProject(ts).game
  assert.deepEqual(game.assets,other.assets)
  for(const {path} of game.assets)assert.equal(hash(join(ts,path)),hash(join(root,path)))
  const packageFiles=inspect(root)
  const images=await tour(root,dir,buttons,true)
  return {packageFiles,assets:game.assets.length,diagnostics,images}
}

if(import.meta.main) {
  if(process.argv[2]==='--check')check(process.argv[3]??'output/interiors/project',process.argv.includes('--both'))
  else if(process.argv[2]==='--both')await verify(undefined,true)
  else await verify(process.argv[2],false)
}
