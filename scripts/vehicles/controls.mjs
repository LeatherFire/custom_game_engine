// U06 · Send real keyboard events and a synthetic standard pad into a packaged
// project. Read unmodified 120 Hz physics feedback; never inject a vehicle pose.
import assert from 'node:assert/strict'
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {resolve,join} from 'node:path'
import {serve} from '../projects/run.mjs'
import {chrome} from '../projects/browser.mjs'

async function runRoute(page,url,out,rust,keys) {
  const errors=[]
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if (m.type()==='error') errors.push(m.text())})
  await page.setViewportSize({width:1152,height:720})
  await page.addInitScript(()=>{
    const pad=window.testPad={mapping:'standard',connected:true,axes:[.07,0,0,0],buttons:Array.from({length:17},()=>({value:0}))}
    Object.defineProperty(navigator,'getGamepads',{value:()=>[null,pad]})
  })
  await page.goto(url)
  await page.bringToFront()
  await page.waitForFunction(()=>document.querySelector('#status').hidden,null,{timeout:60000})
  await page.evaluate(async rust=>{
    const {WebEngine}=await import(new URL(rust?'game.js':'luma.js',location.href).href)
    const method=rust?'tick_rust':'tick',original=WebEngine.prototype[method]
    window.steps=[]
    window.travel=0
    WebEngine.prototype[method]=function(...args){
      window.travel+=args[1]
      const result=original.apply(this,args)
      const data=JSON.parse(this.character_frame())
      const {speed,position,wheels,gear}=Object.values(data.vehicles)[0]
      steps.push({speed,position,steer:wheels[0].steer,gear,contacts:wheels.filter(w=>w.contact).length})
      return result
    }
  },rust)
  const sample=()=>page.evaluate(()=>steps.at(-1))
  const enough=n=>page.waitForFunction(n=>steps.length>=n,n,{timeout:30000})
  await enough(25)
  const ratio=await page.evaluate(()=>devicePixelRatio)
  async function drag(prefix) {
    const travel=[]
    const capture=async name=>{
      await page.evaluate(()=>{steps.length=0})
      await enough(24)
      travel.push(await page.evaluate(()=>window.travel))
      await page.screenshot({path:out+'/'+prefix+'-'+name+'.png'})
    }
    await capture('start')
    await page.mouse.move(490,323)
    await page.mouse.down()
    if(prefix==='park')await capture('down')
    await page.mouse.move(490+240/ratio,323,{steps:10})
    await page.mouse.up()
    await page.mouse.move(845,410)
    await capture('look')
    await page.mouse.down()
    await page.mouse.move(845-240/ratio,410,{steps:12})
    await page.mouse.up()
    await capture('return')
    return travel
  }
  const parked=await drag('park')
  // Try the old shortcuts after a remap. Neither should feed a named axis.
  if(keys.gas!=='w'){
    await page.keyboard.down('w')
    await page.keyboard.down('d')
    await page.evaluate(()=>{steps.length=0})
    await enough(35)
    await page.keyboard.up('d')
    await page.keyboard.up('w')
  }
  const neutral=await sample()
  await page.evaluate(()=>{testPad.buttons[7].value=.8})
  await page.waitForFunction(()=>steps.at(-1).speed>3)
  const gas=await sample()
  await page.evaluate(()=>{testPad.axes[0]=.82})
  await page.waitForFunction(()=>Math.abs(steps.at(-1).steer)>.15)
  const pad=await sample()
  await page.keyboard.down(keys.gas)
  await page.evaluate(()=>{testPad.connected=false})
  await page.waitForFunction(()=>Math.abs(steps.at(-1).steer)<.03)
  const unplug=await sample()
  const turns=[]
  for(const key of [keys.left,keys.right]){
    await page.keyboard.press(keys.reset)
    await page.waitForFunction(()=>steps.at(-1).speed<1)
    await page.keyboard.down(key)
    await page.evaluate(()=>{steps.length=0})
    await enough(180)
    const turn=await page.evaluate(()=>steps.slice(-40))
    turns.push({key,last:turn.at(-1),min:Math.min(...turn.map(v=>v.speed))})
    await page.screenshot({path:out+'/turn-'+key+'.png'})
    await page.keyboard.up(key)
  }
  await page.keyboard.up(keys.gas)
  await page.keyboard.down(keys.brake)
  await page.waitForFunction(()=>Math.abs(steps.at(-1).speed)<.15)
  const stopped=await sample()
  await page.keyboard.up(keys.brake)
  // Same physical displacement as the editor, with an unpressed cursor warp
  // between the two drags. Screenshots exercise the actual packaged cameras.
  await page.keyboard.press(keys.reset)
  const travel=await drag('view')
  return 'U06-'+encodeURIComponent(JSON.stringify({keys,neutral,gas,pad,unplug,turns,stopped,parked,travel,errors}))+'-end'
}

export function checkInput(data){
  assert.deepEqual(data.errors,[])
  assert.deepEqual(data.parked,[0,0,240,0])
  assert.deepEqual(data.travel,[0,240,0])
  assert(Math.abs(data.stopped.speed)<.15)
  assert(Math.abs(data.neutral.steer)<.001 && Math.abs(data.neutral.speed)<.1)
  assert(data.gas.speed>3 && Math.abs(data.gas.steer)<.001)
  assert(data.pad.steer>.15 && data.unplug.speed>data.gas.speed)
  assert(Math.abs(data.unplug.steer)<.03)
  const [a,d]=data.turns
  assert.deepEqual(data.turns.map(t=>t.key),[data.keys.left,data.keys.right])
  assert(a.last.steer<-.1 && d.last.steer>.1)
  for(const t of data.turns) assert(t.min>3 && t.last.contacts===4)
}
export async function controls(project,output) {
  const {input,language}=JSON.parse(readFileSync(join(project,'Game.json')))
  const rust=language==='rust'
  const key=(action,sign=1)=>{
    const source=input[action].find(b=>/^(Key[A-Z]|Arrow\w+)$/.test(b.source) && Math.sign(b.scale??1)===sign)?.source
    assert(source,'Keyboard binding required for '+action)
    return source.startsWith('Key')?source.slice(3).toLowerCase():source
  }
  const keys={gas:key('throttle'),left:key('steer',-1),right:key('steer'),reset:key('reset'),brake:key('brake')}
  const out=resolve(output)
  mkdirSync(out)
  const server=await serve(join(project,'dist/web'),0)
  try{
    const args=['http://127.0.0.1:'+server.address().port+'/',out,rust,keys].map(s=>JSON.stringify(s)).join(',')
    const raw=await chrome(run=>run('run-code','page=>('+runRoute.toString()+')(page,'+args+')'))
    const data=JSON.parse(decodeURIComponent(raw.match(/U06-(\S+?)-end/)[1]))
    writeFileSync(join(out,'feedback.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'})
    checkInput(data)
    console.log(rust?'Rust':'TypeScript','· WebGPU',data.turns.map(t=>[t.key,t.min*3.6]))
  }finally{ server.close() }
}
if(import.meta.main) await controls(resolve(process.argv[2]),resolve(process.argv[3]))
