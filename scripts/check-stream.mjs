// B02 · node scripts/check-stream.mjs .tools/b02/run [--no-build]
// İki platform aynı sayıları okur. Süre ve PNG koşuları farklı süreçlerde yapılır.
import assert from 'node:assert/strict'
import { execFile, execFileSync, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { once } from 'node:events'
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { dirname, join, resolve } from 'node:path'
import { parseArgs, promisify } from 'node:util'
import { field, sample, valleySeed, xs, zs } from '../game/valley-field.ts'
import { serve } from './dev.mjs'

const columns = 'resident pending near near_missing requested loaded evicted failed transferred_bytes gpu_bytes wanted peak_pending'.split(' ')
const table = rows => rows.map(row => row.join('\t')).join('\n')+'\n'
const modes = ['full','stream']
const binary = 'target/release/examples/stream_check'

function route() {
  const height = field(valleySeed).height
  const start = [0, 9.5, 30, 0, 8.65, 8]
  const edge = [0, 4.8, 7, 2, 3.6, -30]
  const path = []
  let prev = start
  function go(phase, frames, pose, shots = []) {
    for (let i = 1; i <= frames; i++) {
      const p = pose.map((v,j) => Math.fround(prev[j] + (v-prev[j]) * i/frames))
      const [x,y,z] = p
      assert(y > Math.max(0,sample(height,x,z))+1, 'Kamera araziye giriyor · '+path.length)
      path.push([path.length,phase,+shots.includes(i),...p])
    }
    prev = pose
  }
  // İki bölge ekseninin kesişiminde dur. Kameranın konumu sabitken
  // aynı sayfaların tekrar istenip istenmediği zaman tablosunda görülebilir.
  assert(xs.some((x,i)=>x===edge[0] && i%64===0) && zs.some((z,i)=>z===edge[2] && i%64===0))
  go('shore',18,edge,[1,18])
  go('border',40,edge,[40])
  go('forest',44,[-30,26,-62,-41,29,-94],[28])
  go('climb',20,[-42,48,-94,-52,40,-134])
  go('ridge',31,[-60,56,-145,-37,60,-170],[31])
  go('reverse',1,[-60,56,-145,0,4,-25],[1])
  go('east',72,[45,53,-72,-2,4,-25],[36,72])
  go('return',34,[14,20,-22,1,5,-46],[34])
  go('bank',22,edge,[22])
  go('home',16,start)
  go('rest',56,start,[56])
  return path
}

// Tarayıcıda çalışır. Bölge istekleri yüklenirken kare üretimi devam eder.
// Zaman ölçümüne yalnızca GPU kuyruğu tamamlanana kadar geçen süre girer.
async function prepare({mode,kind}) {
  const route = await (await fetch('/route')).json()
  const start = performance.now()
  const [{default:init,create_engine}] = await Promise.all([import('/luma.js'),import('/host.js')])
  const wasm = await init()
  const canvas = document.querySelector('canvas')
  const engine = await create_engine(canvas)
  const {device} = canvas.getContext('webgpu').getConfiguration()
  const errors = []
  device.addEventListener('uncapturederror', e => errors.push(e.error.message))
  if (devicePixelRatio!==1 || canvas.width!==1920 || canvas.height!==1080) throw Error('1080p gerekli')
  const dt = Math.fround(1/60)
  const fence = () => device.queue.onSubmittedWorkDone()
  globalThis.selectScene(17)
  engine.set_streaming(mode==='stream')
  const files = []
  const requests = []
  const pending = new Set()
  const delayed = []
  let clock = 0
  const read = async path => {
    const url = new URL(path, location.origin)
    if (url.origin!==location.origin || !url.pathname.startsWith('/assets/')) throw Error(path)
    const response = await fetch(url)
    if (!response.ok) throw Error(path+' · '+response.status)
    return new Uint8Array(await response.arrayBuffer())
  }
  function request(path) {
    if (pending.has(path) || requests.length > 4096) throw Error('Yinelenen istek · '+path)
    pending.add(path)
    const item = [path,clock]
    requests.push(item)
    const deliver = bytes => {
      engine.provide_region(path,bytes)
      pending.delete(path)
      item.push(clock,bytes.length)
    }
    // Özel arıza turunda ilk aktarım başarısız, diğerleri en az 12 kare geç.
    const fault = kind==='fault'
    const data = fault && requests.length===1 ? Promise.resolve(new Uint8Array()) : read(path)
    data.then(bytes=>{
      if (fault && bytes.length) delayed.push({due:item[1]+12,provide:()=>deliver(bytes)})
      else deliver(bytes)
    }).catch(e=>errors.push(String(e)))
  }
  function tick(frame, pose) {
    clock = frame
    for (let i=delayed.length-1;i>=0;i--) {
      if (delayed[i].due <= frame) delayed.splice(i,1)[0].provide()
    }
    let packet = globalThis.engineFrame(dt,Math.fround(frame*dt),0,0,0,0)
    if (pose) {
      const cmd = new Float32Array(packet.length+16)
      cmd.set(packet)
      cmd.set([6,0,...pose,0,1,1,1,0,1,52,0],packet.length)
      packet = cmd
    }
    engine.tick(packet,0,0,0,0,dt)
    let path
    while ((path=engine.next_region())) request(path)
  }

  const rows = []
  function record(begin) {
    rows.push([Math.round((performance.now()-begin)*1e6),...engine.stream_stats(),wasm.memory.buffer.byteLength])
  }
  let ready
  while (true) {
    ready = performance.now()
    tick(0)
    const waiting = []
    let path
    while ((path=engine.next_asset())) waiting.push(path)
    if (!waiting.length) break
    if (waiting.length+files.length>128) throw Error('Çok fazla dosya')
    await Promise.all(waiting.map(async path=>{
      const bytes = await read(path)
      engine.provide_asset(path,bytes)
      files.push(path)
    }))
    engine.set_sky_time(0)
  }
  await fence()
  const first = Math.round((performance.now()-start)*1e6)
  if (!files.length) throw Error('Vadi yüklenemedi')
  record(ready)
  // Her ısınma adımında tarayıcıya bilgi getirme işlerini bitirme fırsatı ver.
  for (let i=1;i<32;i++) {
    const begin = performance.now()
    tick(i)
    await fence()
    record(begin)
  }
  const commands = route.map(row=>row.slice(3))
  globalThis.advance = async (end) => {
    while (rows.length<32+end) {
      const i = rows.length-32
      const begin = performance.now()
      tick(32+i,commands[i%commands.length])
      await fence()
      record(begin)
      if (errors.length || engine.next_asset()) throw Error('WebGPU · '+errors.join(' '))
    }
  }
  globalThis.report = () => ({rows,first,requests,files:files.sort(),browser:navigator.userAgent,
    vendor:device.adapterInfo?.vendor,architecture:device.adapterInfo?.architecture})
}

async function replay(page, options, init) {
  const errors = []
  page.on('pageerror', e=>errors.push(e.message))
  await page.setViewportSize({width:1920,height:1080})
  await page.goto(options.origin+'/test')
  await page.evaluate(init,options)
  for (const end of options.shots) {
    await page.evaluate(n=>globalThis.advance(n),end)
    await page.screenshot({path:options.out+'/'+String(end-1).padStart(3,'0')+'.png'})
  }
  await page.evaluate(n=>globalThis.advance(n),options.frames)
  if (errors.length) throw Error(errors.join('\n'))
  const result = await page.evaluate(()=>globalThis.report())
  return 'B02-'+encodeURIComponent(JSON.stringify(result))+'-end'
}

async function withWeb(path, callback) {
  const server = createServer((req,res)=>{
    if (req.url==='/route') {
      res.writeHead(200,{'Content-Type':'application/json'})
      res.end(JSON.stringify(path))
    } else if (req.url==='/test') {
      res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'})
      res.end('<!doctype html><link rel="icon" href="data:,"><style>body{margin:0}</style><canvas width="1920" height="1080"></canvas>')
    } else return serve(req,res)
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  const origin = 'http://127.0.0.1:'+server.address().port
  const cli = process.env.PWCLI ? [process.env.PWCLI] : ['npx','--yes','--package','@playwright/cli@0.1.26','playwright-cli']
  const run = async (...args) => {
    const {stdout} = await promisify(execFile)(cli[0],[...cli.slice(1),'--session=stream'+process.pid,...args],
      {timeout:120000,maxBuffer:4*1024*1024})
    if (stdout.includes('### Error')) throw Error(stdout.slice(0,1200))
    return stdout
  }
  try {
    await run('open','about:blank','--browser','chrome')
    await callback(async (mode,kind,out)=>{
      const shots = kind!=='timing' ? path.filter(row=>row[2]).map(row=>row[0]+1) : []
      if (shots.length) mkdirSync(out)
      const frames = path.length*(kind==='timing'?2:1)
      const options = JSON.stringify({mode,kind,out,shots,frames,origin})
      const body = await run('run-code','page => ('+replay.toString()+')(page,'+options+','+prepare.toString()+')')
      const encoded = body.match(/B02-(\S+?)-end/)
      if (!encoded) throw Error('Eksik WebGPU kaydı · '+body.slice(0,240))
      return JSON.parse(decodeURIComponent(encoded[1]))
    })
  } finally {
    server.close()
    await run('close')
  }
}

function metal(dir, mode, kind) {
  const args = ['--'+kind,dir,...(mode==='full'?['--no-stream']:[])]
  const {stdout,stderr,status,error} = spawnSync('/usr/bin/time',['-l',binary,...args],
    {encoding:'utf8',env:{...process.env,LC_ALL:'C'}})
  if (error) throw error
  assert(status===0 && stderr.includes('Metal') && stderr.includes('1920×1080'),stderr)
  const [head,...rows] = stdout.trim().split('\n').map(line=>line.split('\t').map(Number))
  const [first,...rss] = head
  const peak = Number(stderr.match(/(\d+)\s+maximum resident set size/)?.[1])
  assert(peak>0 && rss.length===(kind==='timing'?2:1) && rss.every(n=>n>0))
  return {rows,first,peak,rss}
}

function report(dir,path) {
  const name = 'system mode lap'
  const row = name+' frame phase ns '+columns.join(' ')
  // Eşitlikte pozitif taraftaki bölgeye geç. Bir önceki karede 30 m'lik
  // yakın kümenin tamamı hazırsa (< 2 m adım) yeni hücre de hazırdı.
  const band = (axis,value) => axis.findIndex((v,i)=>i%64===0 && v>value)/64-1
  const ids = path.map(([,,,x,,z])=>band(xs,x)+8*band(zs,z))
  const tables = {
    summary: [(name+' frames first_ms mean_ms p95_ms p99_ms max_ms slow_frame near_ready_frames missing_frames resident_peak pending_peak loaded evicted failed transferred_bytes gpu_peak_bytes').split(' ')],
    timing: [row.split(' ')],
    warmup: [('system mode kind tick ns '+columns.join(' ')).split(' ')],
    entries: [(name+' frame phase from_region to_region near_before missing_before near_after missing_after').split(' ')],
    memory: [(name+' end_resident end_pending end_gpu_bytes end_rss_bytes peak_process_rss_bytes end_wasm_bytes').split(' ')],
    captures: [('system mode frame phase '+columns.join(' ')).split(' ')],
    requests: ['kind mode path request_tick completion_tick bytes'.split(' ')],
    fault: [row.split(' ')],
    web: ['kind mode browser vendor architecture files'.split(' ')],
  }
  const save = () => {
    for(const [file,data] of Object.entries(tables)) {
      if (data.length>1) writeFileSync(join(dir,file+'.tsv'),table(data))
    }
  }
  return (system,mode,kind,result)=>{
    const {rows,first,requests,files,rss,peak,browser,vendor,architecture} = result
    const laps = kind==='timing'?2:1
    const web = system==='web'
    const stream = mode==='stream'
    assert.equal(rows.length,laps*path.length+32)
    assert(Number.isSafeInteger(first) && first>0)
    if (web) {
      assert(files.includes(stream?'assets/nature/valley/base.lum':'assets/nature/valley.glb'))
      assert.equal(files.length,new Set(files).size)
      assert.equal(requests.length>0,stream)
      tables.requests.push(...requests.map(([path,start,end,bytes])=>[kind,mode,path,start,end,bytes]))
      tables.web.push([kind,mode,browser,vendor,architecture,files.join(',')])
    }
    for(const r of rows) {
      assert(r.length===1+columns.length+Number(web) && r[0]>0 && r.every(v=>Number.isSafeInteger(v) && v>=0))
      assert(r[4]<=r[3] && r[2]<=r[12], 'Geçersiz bölge sayacı')
      if (kind!=='fault') assert.equal(r[8],0,'Beklenmeyen yükleme hatası')
    }
    for(let i=0;i<32;i++) tables.warmup.push([system,mode,kind,i,...rows[i].slice(0,13)])
    for(let i=0;i<laps;i++) {
      const group = rows.slice(32+i*path.length,32+(i+1)*path.length)
      const last = group.at(-1)
      const prefix = [system,mode,i+1]
      const max = j=>Math.max(...group.map(r=>r[j]))
      const stats = group.map(r=>r[0]).sort((a,b)=>a-b)
      const count = stats.length
      const ms = ns=>(ns/1e6).toFixed(4)
      const p = q=>ms(stats[Math.ceil(count*q)-1])
      const mean = ms(stats.reduce((a,b)=>a+b)/count)
      const missing = group.filter(r=>r[4]>0).length
      for(const [frame,r] of group.entries()) {
        const [index,phase,shot] = path[frame]
        if (kind==='timing' && frame>0 && ids[frame-1]!==ids[frame]) {
          tables.entries.push([...prefix,index,phase,ids[frame-1],ids[frame],
            group[frame-1][3],group[frame-1][4],r[3],r[4]])
        }
        if (kind==='capture') {
          if (shot) tables.captures.push([system,mode,index,phase,...r.slice(1,13)])
        } else tables[kind].push([...prefix,index,phase,...r.slice(0,13)])
      }
      if (kind==='timing') {
        tables.summary.push([...prefix,count,i===0?ms(first):'',mean,p(.95),p(.99),p(1),
          group.findIndex(r=>r[0]===stats.at(-1)),group.filter(r=>r[3]>0 && !r[4]).length,
          missing,max(1),max(2),...last.slice(6,10),max(10)])
        tables.memory.push([...prefix,last[1],last[2],last[10],rss?.[i]??'NA',peak??'NA',web?last[13]:'NA'])
      }
      console.log(system,mode,kind,'· tur',i+1,'·',mean,'ms · eksik yakın',missing,'· son durum',last.slice(1,13).join(' '))
    }
    save()
    if (stream) {
      const end = rows.at(-1)
      assert(end[6]>0 && end[7]>0 && end[9]>0 && end[10]>0,'Bölgesel yükleme veya boşaltma gerçekleşmedi')
      if (kind==='timing') {
        assert(rows.slice(32).every(r=>r[3] && r[4]===0),'Yakın ayrıntı gecikti')
        for (let i=0;i<laps;i++) {
          const group = rows.slice(32+i*path.length,32+(i+1)*path.length)
          const wait = group.filter((_,j)=>path[j][1]==='border')
          assert(wait.every(r=>r[5]===wait[0][5]),'Sınırda gereksiz yükleme')
          assert.equal(group.at(-1)[2],0,'Tur sonunda bekleyen iş')
          assert.equal(group.at(-1)[10],end[10],'Turlar arasında arazi tamponları büyüdü')
        }
      }
      if (kind==='fault') {
        assert(rows.slice(32).some(r=>r[4]>0) && !end[4],'Arıza ve toparlanma gözlenmedi')
        assert(requests.some(([file,,,bytes])=>file===requests[0][0] && bytes>0),'Başarısız dosya yeniden alınmadı')
        assert(end[8]>0 && requests.some(([,start,end,bytes])=>bytes>0 && end-start>=12),'Arıza yolu sınanamadı')
      }
    }
  }
}

async function main() {
  const {values,positionals} = parseArgs({options:{'no-build':{type:'boolean'}},allowPositionals:true})
  assert(process.platform==='darwin' && positionals.length===1,'node scripts/check-stream.mjs YENİ_DİZİN [--no-build]')
  const dir = resolve(positionals[0])
  if (!values['no-build']) {
    process.env.CARGO_BUILD_JOBS ??= '2'
    const run = (file,...args)=>execFileSync(file,args,{stdio:'inherit'})
    run(process.execPath,'scripts/bundle.mjs')
    run('cargo','build','--release','--locked','--example','stream_check')
    run('cargo','build','--release','--locked','--lib','--target','wasm32-unknown-unknown')
    run(existsSync('.tools/wasm-bindgen')?'.tools/wasm-bindgen':'wasm-bindgen','--target','web','--out-dir','dist',
      '--out-name','luma','target/wasm32-unknown-unknown/release/luma_engine.wasm')
  }
  const path = route()
  const files = [binary,'dist/game.js','dist/host.js','dist/luma.js','dist/luma_bg.wasm',
    ...readdirSync('assets/nature',{recursive:true}).filter(f=>/\.(glb|lum)$/.test(f)).sort().map(f=>'assets/nature/'+f)]
  const hashes = ()=>files.map(f=>createHash('sha256').update(readFileSync(f)).digest('hex')+'  '+f).join('\n')+'\n'
  const build = hashes()
  mkdirSync(dirname(dir),{recursive:true})
  mkdirSync(dir)
  writeFileSync(join(dir,'build.txt'),build)
  writeFileSync(join(dir,'route.tsv'),table([['frame','phase','shot','x','y','z','focus_x','focus_y','focus_z'],...path]))
  const record = report(dir,path)
  console.log('Dağ Vadisi ·',path.length,'kare/tur ·',dir)
  for (const kind of ['timing','capture']) {
    for (const mode of modes) record('metal',mode,kind,metal(dir,mode,kind))
  }
  await withWeb(path,async run=>{
    for (const kind of ['timing','capture','fault']) {
      for (const mode of kind==='fault'?['stream']:modes) {
        record('web',mode,kind,await run(mode,kind,join(dir,kind==='fault'?'web-fault':'web-'+mode)))
      }
    }
  })
  assert.equal(hashes(),build,'Dosyalar test sırasında değişti')
  const result = execFileSync(binary,['--compare',dir],{encoding:'utf8'})
  assert.equal(result.trim().split('\n').length,1+5*path.filter(p=>p[2]).length)
  writeFileSync(join(dir,'comparisons.tsv'),result)
  // Always save the evidence before reporting a regression. This guard
  // catches the native distant-lighting error observed in the first trial.
  for (const line of result.trim().split('\n').slice(1)) {
    const [a,b,frame,mae]=line.split('\t')
    if (a.split('-')[0]===b.split('-')[0]) assert(+mae<0.12,'Görüntü farkı · '+a+' · '+frame+' · '+mae)
  }
  console.log('Görüntüler ve süreler ·',dir)
}

if(import.meta.main) await main()
