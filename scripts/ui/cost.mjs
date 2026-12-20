// Yalnız sınama sayfasında gerçek WebGPU geçişine zaman damgası ekle.
// Dağıtılan WASM ve çizim kodunu değiştirme.
import {copyFileSync, mkdtempSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join, resolve} from 'node:path'
import {build} from 'esbuild'
import {chrome} from '../projects/browser.mjs'
import {serve} from '../projects/run.mjs'

async function measure(page, url) {
  await page.goto(url)
  const rows = await page.evaluate(async () => {
    const {createScene} = await import('./scene.js')
    const {default: init, create_engine} = await import('./luma.js')
    await init()
    const canvas = document.querySelector('canvas')
    const engine = await create_engine(canvas)
    const {device} = canvas.getContext('webgpu').getConfiguration()
    const errors = []
    device.onuncapturederror = event => errors.push(event.error.message)
    const gpu = device.features.has('timestamp-query')
    const queries = gpu && device.createQuerySet({type:'timestamp',count:2})
    const read = gpu && device.createBuffer({size:16,usage:GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST})
    const resolve = gpu && device.createBuffer({size:16,usage:GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC})
    const original = GPUCommandEncoder.prototype.beginRenderPass
    let drawn = false
    GPUCommandEncoder.prototype.beginRenderPass = function(config) {
      if (config.label === 'Luma oyun arayüzü') {
        drawn = true
        if (gpu) config = {...config, timestampWrites:{
          querySet:queries,beginningOfPassWriteIndex:0,endOfPassWriteIndex:1}}
      }
      return original.call(this,config)
    }
    async function elapsed() {
      if (!gpu || !drawn) return 'NA'
      const encoder = device.createCommandEncoder()
      encoder.resolveQuerySet(queries,0,2,resolve,0)
      encoder.copyBufferToBuffer(resolve,0,read,0,16)
      device.queue.submit([encoder.finish()])
      await read.mapAsync(GPUMapMode.READ)
      const [a,b] = new BigUint64Array(read.getMappedRange())
      read.unmap()
      return b >= a && a > 0n ? Number(b-a)/1e6 : 'NA'
    }

    const rows = []
    for (const mode of ['none','hidden','static','changing']) {
      let index = 0
      const frame = createScene(scene => {
        scene.camera({position:[1,2.35,6.85],target:[0,0.96,0],fov:32})
        scene.sun({direction:[-2.8,3.3,3.6]})
        scene.ground()
        scene.box({position:[-1,0.7,0],size:1.4,yaw:0.35})
        scene.sphere({position:[1,0.8,0],size:1.6})
        if (mode==='none') return
        scene.ui.mount({id:'panel',kind:'panel',width:400,hidden:mode==='hidden',children:[
          {id:'title',kind:'heading',text:'Görünüm'},
          {id:'count',kind:'text',text:'Sayaç 000'},
          {id:'list',kind:'list',height:276,children:Array.from({length:100},(_,i)=>({
            id:'option-'+i,kind:'checkbox',text:'Işık kümesi '+String(i+1).padStart(3,'0'),value:+(i%3===0)
          }))},
          {id:'done',kind:'button',text:'Uygula'}
        ]})
        if (mode==='changing') scene.onUpdate(()=>{
          scene.ui.set('count',{text:'Sayaç '+String(index++).padStart(3,'0')})
        })
      },'{}')
      for (let i=0;i<32;i++) {
        await new Promise(requestAnimationFrame)
        drawn=false
        const start = performance.now()
        if(i && mode==='changing') engine.ui_pointer('scroll',480,300,19)
        const packet = frame(1/60,i/60)
        engine.tick(packet,0,0,0,0,1/60)
        const cpu = performance.now()-start
        await device.queue.onSubmittedWorkDone()
        const total = performance.now()-start
        if (errors.length) throw Error(errors[0])
        if (drawn !== ['static','changing'].includes(mode)) throw Error('Geçiş · '+mode)
        if (i>=8) rows.push([mode,i-8,cpu.toFixed(3),total.toFixed(3),await elapsed(),packet.byteLength])
      }
    }
    return rows
  })
  return 'cost-'+encodeURIComponent(JSON.stringify(rows))+'-end'
}

export async function webCost(work) {
  const temp = mkdtempSync(join(tmpdir(),'luma-web-cost-'))
  try {
    for(const name of ['luma.js','luma_bg.wasm']) copyFileSync(join(work,'TS/dist/web',name),join(temp,name))
    writeFileSync(join(temp,'index.html'),'<canvas width="960" height="600"></canvas>')
    await build({entryPoints:['ts/engine.ts'],format:'esm',bundle:true,outfile:join(temp,'scene.js')})
    const server = await serve(temp)
    try {
      const url = 'http://127.0.0.1:'+server.address().port+'/'
      const result = await chrome(run=>run('run-code','page=>('+measure.toString()+')(page,'+JSON.stringify(url)+')'))
      const match = result.match(/cost-(\S+?)-end/)
      if(!match) throw Error(result.slice(0,400))
      const rows = JSON.parse(decodeURIComponent(match[1]))
      const header = ['mode','frame','frame_cpu_ms','frame_wait_ms','ui_gpu_ms','ts_bytes']
      writeFileSync(join(work,'proof/web-cost.tsv'),[header,...rows].map(r=>r.join('\t')).join('\n')+'\n')
    } finally {server.close()}
  } finally {rmSync(temp,{recursive:true,force:true})}
}
if(import.meta.main) await webCost(resolve(process.argv[2]))
