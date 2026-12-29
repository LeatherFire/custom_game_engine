// UI10 · Replay the editor's saved Regent scene in the WebGPU player.
// The control keeps the cube visible and removes only its body in a private copy.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createRegent} from './regent.mjs'
import {cpSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {chrome} from '../projects/browser.mjs'
import {bundle,prepare,writeBundle} from '../projects/build.mjs'
import {json,readProject,text} from '../projects/project.mjs'
import {checkInputs} from '../projects/publish.mjs'
import {file,sceneFile} from '../projects/resources.mjs'
import {serve} from '../projects/serve.mjs'

async function drive(page,url,path,shotZ) {
  const errors=[]
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error') errors.push(m.text())})
  await page.setViewportSize({width:1152,height:720})
  await page.goto(url)
  await page.bringToFront()
  await page.waitForFunction(()=>document.querySelector('#status').hidden &&
    performance.getEntriesByType('resource').some(r=>r.name.endsWith('/regent/wheel.glb')),
    null,{timeout:60000})
  const gpu=await page.evaluate(async()=>{
    const canvas=document.querySelector('canvas')
    const {format}=canvas.getContext('webgpu').getConfiguration()
    const {WebEngine}=await import(new URL('luma.js',location.href).href)
    const tick=WebEngine.prototype.tick
    const probe=window.probe={frames:0,steps:[],seconds:0}
    addEventListener('keydown',e=>{if(e.code==='KeyW')probe.driving=true})
    WebEngine.prototype.tick=function(...args){
      const result=tick.apply(this,args)
      probe.frames++
      if(probe.driving && probe.seconds<4) {
        // Accumulate the player's actual dt. Never override the timestep,
        // controls, telemetry, or simulated pose.
        probe.seconds+=args[5]
        const [car]=Object.values(JSON.parse(this.character_frame()).vehicles)
        const {position,speed,damage}=car
        probe.steps.push({seconds:probe.seconds,position,speedMps:speed,hits:damage?.hits,
          zone:damage?.zone,impactMps:damage?.lastImpactMps})
      }
      return result
    }
    return {format,size:[canvas.width,canvas.height],chrome:navigator.userAgent.match(/Chrome\/[\d.]+/)?.[0]}
  })
  const waitFrames=async n=>{
    const frame=await page.evaluate(()=>probe.frames)
    await page.waitForFunction(target=>probe.frames>=target,frame+n)
  }
  await waitFrames(18)
  // Use the game's side camera so the contact and the visible cube fit together.
  for(let i=0;i<4;i++){
    await page.keyboard.press('c')
    await waitFrames(3)
  }
  await page.mouse.move(576,320)
  await page.mouse.wheel(0,400)
  await waitFrames(8)
  await page.keyboard.down('w')
  try {
    // Capture the settled contact under throttle, and the control while
    // its visible cube still intersects the car's front half.
    await page.waitForFunction(z=>z===null ? probe.seconds>=3.8 :
      probe.steps.at(-1)?.position[2]<=z || probe.seconds>=4,shotZ)
    await page.screenshot({path})
    await page.waitForFunction(()=>probe.seconds>=4)
  }finally{await page.keyboard.up('w')}
  const data=await page.evaluate(()=>{
    const a=probe.steps
    return {frames:a.length,initial:a[0],final:a.at(-1),firstHit:a.find(s=>s.hits)??null,
      minZ:Math.min(...a.map(s=>s.position[2])),peakMps:Math.max(...a.map(s=>s.speedMps)),
      lastHalfSecondPeakMps:Math.max(...a.filter(s=>s.seconds>=3.5).map(s=>Math.abs(s.speedMps)))}
  })
  return 'UI10-'+encodeURIComponent(JSON.stringify({gpu,...data,errors}))+'-end'
}

async function trial(web,out,name,shotZ){
  const server=await serve(web,0)
  try {
    const args=['http://127.0.0.1:'+server.address().port+'/',join(out,name+'.png'),shotZ]
    const raw=await chrome(run=>run('run-code','page=>('+drive.toString()+')(page,'+args.map(x=>JSON.stringify(x)).join(',')+')'))
    const result=raw.match(/UI10-(\S+?)-end/)
    if(!result) throw Error(raw.slice(0,800))
    return JSON.parse(decodeURIComponent(result[1]))
  }finally{server.close()}
}

export async function obstacle(source,output){
  const {root,game}=readProject(source)
  assert.equal(game.language,'ts')
  assert(game.input.throttle.some(b=>b.source==='KeyW' && (b.scale??1)>0))
  assert(game.input.camera.some(b=>b.source==='KeyC'))
  const unchanged=checkInputs(root)
  const main=sceneFile('main')
  const original=text(file(root,main))
  const scene=JSON.parse(original)
  const car=scene.nodes.find(n=>n.id==='regent')
  const cube=scene.nodes.at(-1)
  assert.equal(scene.nodes.filter(n=>n.vehicle).length,1)
  assert(cube.mesh==='box' && cube.body && !cube.body.dynamic && !cube.parent,'Editörde eklenmiş sabit bir küp gerekiyor.')
  assert.deepEqual(cube.transform.scale??[1,1,1],[1,1,1])
  assert.deepEqual(cube.transform.rotation??[0,0,0],[0,0,0])
  const [x,y,z]=cube.transform.position
  assert(Math.abs(x-car.transform.position[0])<1e-4 && Math.abs(y-.5)<1e-4 && Math.abs(z+5)<1e-4)
  const clearance=(car.vehicle.size[2]+1)/2
  const stopZ=z+clearance
  const out=resolve(output)
  mkdirSync(out)
  const tmp=mkdtempSync(join(tmpdir(),'luma-obstacle-'))
  try {
    for(const f of ['Game.json','tsconfig.json','src','assets','licenses','scenes','NOTICE.md']){
      cpSync(join(root,f),join(tmp,f),{recursive:true})
    }
    unchanged()
    assert.equal(text(file(tmp,main)),original)
    const config=JSON.parse(text(file(tmp,'tsconfig.json')))
    const paths=config.compilerOptions.paths
    paths.luma=paths.luma.map(path=>resolve(root,path))
    writeFileSync(join(tmp,'tsconfig.json'),json(config))
    const [web]=await prepare(readProject(tmp),['web'])
    assert.equal(text(file(web,main)),original)
    const wasm=sha(readFileSync(file(web,'luma_bg.wasm')))
    const fixed=await trial(web,out,'fixed',null)
    // TS embeds the scene at build time. Refresh both representations
    // without rebuilding or changing the WASM player between runs.
    delete cube.body
    writeFileSync(join(tmp,main),json(scene))
    cpSync(join(tmp,main),join(web,main))
    writeBundle(web,await bundle(tmp),'web')
    const visual=await trial(web,out,'visual',z+1.6)
    assert.equal(sha(readFileSync(file(web,'luma_bg.wasm'))),wasm)
    unchanged()
    const feedback={sceneSha256:sha(original),wasmSha256:wasm,cube:cube.id,position:[x,y,z],stopZ,fixed,visual}
    writeFileSync(join(out,'feedback.json'),json(feedback),{flag:'wx'})
    for(const run of [fixed,visual]){
      assert.deepEqual(run.errors,[])
      assert(Math.abs(run.initial.position[2]-car.transform.position[2])<.1)
      assert(run.peakMps>3 && run.final.seconds>=4)
    }
    assert(Math.abs(fixed.minZ-stopZ)<.15 && Math.abs(fixed.final.position[2]-stopZ)<.2)
    assert(fixed.lastHalfSecondPeakMps<.5)
    assert(visual.final.position[2]<z-clearance && visual.final.speedMps>4)
    assert.equal(visual.firstHit,null)
    for(const [tag,drive] of [['fixed',fixed],['off',visual]]) {
      console.log(`WebGPU · ${tag} · min Z ${drive.minZ.toFixed(3)} m · final Z ${drive.final.position[2].toFixed(3)} m · peak ${drive.peakMps.toFixed(3)} m/s · final ${drive.final.speedMps.toFixed(3)} m/s`)
    }
  }finally{rmSync(tmp,{recursive:true,force:true})}
}

// Replay the acceptance conditions on the reviewed captures without a GPU.
function check(dir){
  const load=path=>readFileSync(join(dir,path))
  const [fixed,off]=JSON.parse(load('metal/motion.json'))
  const web=JSON.parse(load('web/feedback.json'))
  const stop=web.stopZ
  assert.deepEqual([fixed.collision,off.collision],['fixed','off'])
  for(const drive of [fixed,off]){
    assert.equal(drive.frames.length,120)
    assert(drive.frames.every(([frame,x,z,speed],i)=>frame===i+1 && [x,z,speed].every(Number.isFinite)))
    assert.equal(drive.minZ,Math.min(...drive.frames.map(row=>row[2])))
    assert.equal(drive.speed,drive.frames.at(-1)[3])
    assert.equal(drive.peakSpeed,Math.max(...drive.frames.map(row=>row[3])))
    assert(drive.peakSpeed>4)
  }
  assert(Math.abs(fixed.minZ-stop)<.1)
  assert(fixed.frames.slice(-15).every(([,,z,speed])=>Math.abs(speed)<.15 && Math.abs(z-stop)<.1))
  assert(off.minZ<-12 && off.speed>8)
  for(const run of [web.fixed,web.visual]){
    assert.deepEqual(run.errors,[])
    assert(run.final.seconds>=4 && run.peakMps>3)
  }
  assert(Math.abs(web.fixed.final.position[2]-stop)<.2 && web.fixed.lastHalfSecondPeakMps<.5)
  assert.equal(web.fixed.firstHit.zone,'front')
  assert.equal(web.visual.firstHit,null)
  assert(web.visual.final.position[2]<-12 && web.visual.final.speedMps>4)
  const shots=['metal/fixed','metal/off','metal/fixed-drive','metal/off-drive','web/fixed','web/visual']
  const hashes=shots.map(path=>{
    const data=load(path+'.png')
    assert.equal(data.subarray(0,8).toString('hex'),'89504e470d0a1a0a')
    assert.deepEqual([data.readUInt32BE(16),data.readUInt32BE(20)],path.startsWith('web')?[1152,720]:[2560,1708])
    return sha(data)
  })
  assert.equal(new Set(hashes).size,shots.length)
  console.log('UI10 · Metal, WebGPU · 4 sürüş · 6 görüntü')
}

if(import.meta.main && process.argv[2]==='--check'){
  check('output/assembly')
}else if(import.meta.main) {
  const [name]=process.argv.slice(2)
  if(!name || process.argv.length!==3) throw Error('npm run test:obstacle -- YENİ_DİZİN')
  const dir=resolve(name)
  mkdirSync(dir)
  const project=createRegent(join(dir,'regent'),'ts')
  cpSync(join(project,sceneFile('main')),join(dir,'fixture.json'))
  const env={...process.env,LUMA_OBSTACLE_TEST:dir,LUMA_EDITOR_LANG:'tr',
    LUMA_EDITOR_LAYOUT:join(dir,'layout'),LUMA_EDITOR_EDITS:join(dir,'edits'),
    LUMA_EDITOR_PROJECTS:join(dir,'projects')}
  execFileSync('cargo',['test','--release','--locked','--features','editor','--bin','luma-engine',
    'project_obstacle_with_metal','--','--ignored','--test-threads=1','--nocapture'],{env,stdio:'inherit'})
  await obstacle(project,join(dir,'web'))
  check(dir)
  console.log('UI10 · Metal / WebGPU',dir)
}
