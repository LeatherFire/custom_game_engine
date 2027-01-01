// H14 · Metal görüntülenme geri çağrılarını oyuncu ve sunum sırasıyla eşleştir.
import {checkLink,linkStats} from './link-stats.mjs'
import assert from 'node:assert/strict'
import {execFileSync,spawnSync} from 'node:child_process'
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs'
import {join} from 'node:path'
const displayLink=process.argv.includes('--display-link')
const checking=process.argv.includes('--check')
const defaultDir=displayLink
  ? (checking?'output/handling/h16/link':'.tools/h16-link/pairs')
  : (checking?'output/metalfx':'.tools/h14')
const dir=process.argv.slice(2).find(a=>!a.startsWith('--'))??defaultDir
const grove=process.argv.includes('--grove')
const file=join(dir,grove?'grove.json':'present.json')
const round=n=>+n.toFixed(3)
export function summarize({order,dt,ms,enabled}) {
  assert.equal(dt.length,150)
  assert(dt.every(t=>Number.isFinite(t) && t>=0 && t<=.1),'Invalid game time step')
  assert(ms.every(t=>t===null || (Number.isFinite(t) && t>=0)),'Invalid Metal display timestamp')
  assert.match(order,enabled?/^D{2,}(?:IR|D)*$/:/^D+$/)
  assert.equal(order.length,ms.length)
  assert.equal(order.replaceAll('I','').length,dt.length)
  if(enabled)assert(order.split('I').length>100)
  const count=mask=>[...order].filter((type,i)=>mask(type,ms[i])).length
  const shown=ms.filter(t=>t>0)
  assert(shown.length>100)
  const deltas=shown.slice(1).map((t,i)=>t-shown[i]).sort((a,b)=>a-b)
  assert(deltas[0]>0,'Metal display timestamps must be strictly increasing')
  // Use the first 24 game updates only for warm-up in both modes.
  let n=0
  const times=ms.filter((t,i)=>{
    if(order[i]!=='I')n++
    return n>24 && t>0
  })
  const span=times.at(-1)-times[0]
  const steps=dt.slice(25).reduce((a,b)=>a+b,0)
  const drift=steps/(span/1000)
  assert(drift>.85 && drift<1.15,'Simulation no longer follows real time')
  return {
    rendered:dt.length,generated:count(type=>type==='I'),
    realShown:count((type,t)=>type!=='I' && t>0),generatedShown:count((type,t)=>type==='I' && t>0),
    zero:count((_,t)=>t===0),missing:count((_,t)=>t===null),
    fullMedianMs:round(deltas[Math.floor(deltas.length/2)]),fullP95Ms:round(deltas[Math.floor(deltas.length*.95)]),
    steadyDisplaysPerSecond:round((times.length-1)*1000/span),
    updatesPerSimulationSecond:round(125/steps),gameTimeRatio:round(drift),
  }
}

if(import.meta.main) {
  if(checking){
    const data=JSON.parse(readFileSync(file))
    assert.equal(data.fixture,grove?'grove':'orbit')
    assert.deepEqual([data.width,data.height],[1440,900])
    assert.deepEqual(data.runs.map(r=>r.enabled),[false,true,true,false])
    for(const r of data.runs){
      assert.equal(!!r.link,displayLink)
      if(displayLink){
        checkLink(r.link)
        assert.equal(r.link[0].capacity,data.runs[0].link[0].capacity)
        assert.equal(r.link.reduce((n,s)=>n+s.delivered,0),r.order.length)
      }
      assert.deepEqual(r.summary,summarize(r))
      assert(r.visibility.every(v=>Number.isInteger(v.step) && v.step>=0 && v.step<=150 && typeof v.paused==='boolean'))
    }
    console.log('H14 · '+data.fixture+' · 4 × 150 oyun adımı, Metal ekran zamanları')
  } else {
    execFileSync('node',['scripts/live/build-metal.mjs','--player',...(displayLink?['--display-link']:[])],{stdio:'inherit'})
    const shell=(cmd,...args)=>execFileSync(cmd,args,{encoding:'utf8'}).trim()
    const system=shell('sw_vers','-productVersion')
    const chip=shell('sysctl','-n','machdep.cpu.brand_string')
    const runs=[]
    for(const enabled of [false,true,true,false]){
      const args=[...(enabled?['--frame-gen']:[]),...(grove?['--grove']:[])]
      const r=spawnSync(displayLink?'.tools/h16-link/luma-pairs':'.tools/h01/luma-pairs',args,{encoding:'utf8',timeout:90000})
      assert.equal(r.status,0,r.stderr)
      assert(r.stderr.includes('1440×900'))
      assert(r.stderr.includes('enabled='+enabled))
      const order=r.stderr.match(/Present order \| ([DIR]+)/)[1]
      const {dt,present}=JSON.parse(r.stdout)
      const first=present.find(t=>t>0)
      const ms=present.slice(0,order.length).map(t=>t===null?null:t===0?0:round(1+(t-first)*1000))
      const visibility=[...r.stderr.matchAll(/Visibility \| (\d+) paused=(true|false)/g)]
        .map(([,step,paused])=>({step:+step,paused:paused==='true'}))
      const run={enabled,order,dt:dt.map(t=>+t.toFixed(6)),ms,visibility}
      if(displayLink)run.link=linkStats(r.stderr)
      if(visibility.length)console.log('Visibility',visibility)
      try {
        run.summary=summarize(run)
      } catch(error) {
        const path=(displayLink?'.tools/h16-link/':'.tools/h01/')+'rejected-'+(grove?'grove':'orbit')+'-'+Date.now()+'.json'
        writeFileSync(path,JSON.stringify(run,null,2)+'\n')
        console.error('H14 · Geçersiz ölçüm',path)
        throw error
      }
      console.log(enabled?'MetalFX':'Direct',run.summary)
      runs.push(run)
    }
    mkdirSync(dir,{recursive:true})
    writeFileSync(file,JSON.stringify({system,chip,fixture:grove?'grove':'orbit',width:1440,height:900,runs},null,2)+'\n')
  }
}
