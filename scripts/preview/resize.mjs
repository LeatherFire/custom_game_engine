// Resize an already running Two Rooms game. No test-only game exports.
// Exercise both production WebGPU players from one trusted local preview.
import assert from 'node:assert/strict'
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {createHash} from 'node:crypto'
import {pixels} from './frames.mjs'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/serve.mjs'
import {engine,json,text} from '../projects/project.mjs'

const views={
  column:[320,640],portrait:[390,844],shadows:[844,390],plain:[844,390],
  hidden:[640,360],restored:[640,360],return:[320,640],
}
async function play(page,{url,out,game,views}) {
  const errors=[],shots={}
  const onerror=e=>errors.push(String(e))
  const onlog=m=>{if(m.type()==='error')onerror(m.text())}
  const onresponse=r=>{if(!r.ok())onerror(r.status()+' '+r.url())}
  page.on('pageerror',onerror)
  page.on('console',onlog)
  page.on('response',onresponse)
  const resize=async name=>{
    const [width,height]=views[name]
    await page.setViewportSize({width,height})
  }
  const settle=async (ms=200)=>page.evaluate(async ms=>{
    const started=performance.now()
    for(let i=0;i<4||performance.now()-started<ms;i++)await new Promise(requestAnimationFrame)
    const c=document.querySelector('canvas')
    const gpu=c.getContext('webgpu').getConfiguration()
    await gpu.device.queue.onSubmittedWorkDone()
    return {width:innerWidth,height:innerHeight,dpr:devicePixelRatio,pixels:[c.width,c.height],
      format:gpu.format,overflow:[document.documentElement.scrollWidth-innerWidth,document.documentElement.scrollHeight-innerHeight],
      chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0]}
  },ms)
  const shot=async(name,ms)=>{
    shots[name]=await settle(ms)
    await page.screenshot({path:out+'/'+game+'-'+name+'.png'})
  }
  const loaded=room=>page.waitForFunction(room=>performance.getEntriesByType('resource')
    .some(r=>r.name.endsWith('/assets/interiors/'+room+'.glb')),room)
  try{
    await resize('column')
    await page.goto(url+game+'/index.html')
    await page.waitForFunction(()=>document.querySelector('#status')?.hidden)
    await loaded('garden-room')
    await shot('column',3200)
    // Same 44px buttons as the 768px UI02 test. The last one moves to
    // the sixth row in a 320px window. The vertical anchor stays fixed.
    await page.mouse.click(160,640-82)
    await settle()
    await resize('portrait')
    await settle()
    await page.mouse.click(97,844-186)
    await loaded('listening-room')
    await shot('portrait',3200)
    await resize('shadows')
    await shot('shadows',1900)
    await page.mouse.click(97,390-82)
    await shot('plain',1900)
    await page.mouse.click(97,390-82)
    await settle()
    await page.keyboard.press('Escape')
    await resize('hidden')
    await shot('hidden',1500)
    await page.mouse.click(510,174)
    await shot('restored',650)
    await resize('return')
    await settle()
    await page.mouse.click(160,640-342)
    await shot('return',3200)
    if(errors.length)throw Error(errors.join('\n'))
    return 'RESIZE-'+encodeURIComponent(JSON.stringify(shots))+'-end'
  }finally{
    page.off('pageerror',onerror)
    page.off('console',onlog)
    page.off('response',onresponse)
  }
}
const games=['rooms','roomsRust']
// The menu is anchored at bottom left, at most 304 logical pixels wide
// with a 16px margin. Compare pixels outside it, before and after resizing.
function samples({rgb,width,height}){
  const left=width<390?0:330
  const bottom=width<390?160:height
  let sum=0
  for(let y=0;y<bottom;y++)for(let x=left;x<width;x++){
    const i=(y*width+x)*3
    sum+=rgb[i]+rgb[i+1]+rgb[i+2]
  }
  return +(sum/(3*(width-left)*bottom)).toFixed(3)
}
function examine(dir,game,shots,record=false){
  assert.deepEqual(Object.keys(shots),Object.keys(views))
  const seen=new Set()
  for(const [name,dimensions] of Object.entries(views)){
    const shot=shots[name]
    assert.deepEqual([shot.width,shot.height],dimensions)
    assert.deepEqual(shot.overflow,[0,0])
    assert(shot.dpr>0&&Number.isFinite(shot.dpr))
    assert.deepEqual(shot.pixels,dimensions.map(n=>Math.round(n*shot.dpr)))
    assert.match(shot.format,/^(rgba|bgra)8unorm$/)
    assert.match(shot.chrome,/^Chrome\//)
    const file=join(dir,game+'-'+name+'.png')
    const bytes=readFileSync(file)
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a')
    assert.deepEqual([bytes.readUInt32BE(16),bytes.readUInt32BE(20)],dimensions)
    const hash=createHash('sha256').update(bytes).digest('hex')
    if(record){
      shot.sha256=hash
      shot.mean=samples(pixels(file,bytes))
    } else assert.equal(shot.sha256,hash)
    assert(shot.mean>0&&shot.mean<255)
    seen.add(hash)
  }
  assert.equal(seen.size,Object.keys(views).length)
  assert(shots.plain.mean>shots.shadows.mean+.2,'Lighting unchanged when shadow toggle was pressed')
  assert(shots.column.mean>shots.portrait.mean,'Garden Room should be brighter')
  assert(Math.abs(shots.column.mean-shots.return.mean)<12,'Room did not return to daylight')
}
async function test(root) {
  const {preview,source}=JSON.parse(text(join(root,'VERSION.json')))
  mkdirSync(join(engine,'.tools'),{recursive:true})
  const out=mkdtempSync(join(engine,'.tools/j07-resize-'))
  console.log(out)
  const server=await serve(join(root,'Web'))
  const url='http://127.0.0.1:'+server.address().port+'/'
  const results={preview,source}
  try{
    await chrome(async run=>{
      for(const game of games) {
        const result=await run('run-code','page=>('+play.toString()+')(page,'+JSON.stringify({url,out,game,views})+')')
        const match=result.match(/RESIZE-(\S+?)-end/)
        if(!match)throw Error(result.slice(0,720))
        results[game]=JSON.parse(decodeURIComponent(match[1]))
        examine(out,game,results[game],true)
        console.log(game+' · '+Object.keys(views).length+' WebGPU captures')
      }
    })
    writeFileSync(join(out,'resize.json'),json(results))
  }finally{server.close()}
}

if(import.meta.main){
  const [arg]=process.argv.slice(2)
  assert(arg,'Usage: node scripts/preview/resize.mjs /path/to/trusted-kit')
  if(arg==='--check'){
    const dir=join(engine,'output/preview-3/update/resize')
    const data=JSON.parse(text(join(dir,'resize.json')))
    const archive=JSON.parse(text(join(dir,'../review.json')))
    assert.equal(data.source,archive.source)
    assert.equal(data.preview,archive.preview)
    for(const game of games)examine(dir,game,data[game])
    console.log('J07 · İki Oda, iki dil, dört pencere boyutu, 14 WebGPU karesi')
  } else await test(resolve(arg))
}
