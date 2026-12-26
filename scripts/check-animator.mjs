// N03 · Aynı kareler için bağımsız N02 play kaydı ve N03 kural denetimi.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { build } from 'esbuild'
import { recordDistances } from './distance-web.mjs'
import { addFrame, compareRuns, dir, distances, pixels, platforms, save, writePackets } from './check-flight.mjs'

const frames = 178, shots = [0,23,24,32,33,34,45,62,86,87,88,105,124,130,131,142,149,150,151,171,177]
assert(process.argv[2], 'node scripts/check-animator.mjs DİZİN [--analyze | --before]')
const root = resolve(process.argv[2])
const before = process.argv.includes('--before')
const profile = process.env.LUMA_SKIN_PROFILE === '1'
const analyze = process.argv.includes('--analyze')
assert(!(profile && (before || analyze)))
const binary = before ? '.tools/distance_before' : 'target/release/examples/distance_check'
const assets = ['assets/nature/lakebed.glb','assets/animation/walker.glb']
const modes = before ? ['manual'] : ['manual','machine']
const timings = [['mode','distance_m','frame','commands','bytes']]
const expected = new Map([[24,['Walk',.35]],[33,['Wave',.2]],[87,['Walk',.35]],[131,['Wave',.2]],[150,['Idle',.35]]])
const result = await build({stdin: {contents: `
  export {createScene} from './ts/engine'
  export {default as animator,pier} from './game/animator'
`,resolveDir:process.cwd()},bundle:true,write:false,platform:'node',format:'esm'})
const {createScene,animator,pier} = await import('data:text/javascript;base64,' + Buffer.from(result.outputFiles[0].contents).toString('base64'))

// N03 kurallarından bağımsız olarak tam geçiş karelerini N02'ye bildir.
function manual(scene,d,still) {
  const {lead,move} = pier(scene,d,true)
  let meters = 0, frame = 0
  scene.onUpdate(({dt}) => {
    const command = expected.get(frame)
    if (command && !still) lead.play(command[0], {fade:command[1]})
    if (frame>=24 && frame<33 || frame>=87 && frame<131) {
      meters += 1.6*dt
      move(meters)
    }
    frame++
  })
}

function packets(mode,d,out) {
  const start = () => createScene(s => mode==='machine' ? animator(s,d) : manual(s,d,mode==='still'),'{}')
  const tick = start(), replay = start(), parts = []
  for (let frame=0;frame<frames;frame++) {
    const args = [Math.fround(1/60),Math.fround(frame/60)]
    const packet = tick(...args)
    assert.deepEqual(packet,replay(...args))
    const ops = []
    for (let i=0;i<packet.length;) {
      const op = packet[i]&~16
      if ([9,10,36,37,38].includes(op)) ops.push(op)
      i += 16 + (packet[i]&16 ? op===6 ? 6 : 3 : 0) + packet[i+15]
      assert(i<=packet.length)
    }
    if (ops.length) timings.push([mode,d,frame,ops.join(','),packet.byteLength])
    if (mode==='machine') {
      const wanted = !frame ? [36,36] : [24,33,42,142].includes(frame) ? [37] :
        frame===131 ? [10] : frame===150 ? [38] : []
      assert.deepEqual(ops,wanted,'N03 komutları · '+frame)
    }
    addFrame(parts,packet,!profile && (mode==='still' ? [0,62,124,142].includes(frame) : shots.includes(frame)))
  }
  writePackets(out,parts,assets)
}

const dirs = []
if (!analyze) {
  mkdirSync(root)
  for (const d of (profile ? [0] : distances)) for (const mode of modes) {
    const out = dir(root,d,mode)
    packets(mode,d,out)
    dirs.push(out)
  }
  if (!before && !profile) {
    // İki özdeş N02 kaydı, farklı pozları olan bir kontrol ve aynı kamera.
    for (const mode of ['repeat','still']) {
      const out = dir(root,0,mode)
      packets(mode,0,out)
      dirs.push(out)
    }
    const bytes = mode => readFileSync(join(dir(root,0,mode),'packets.bin'))
    assert.deepEqual(bytes('manual'),bytes('repeat'))
  }
  save(join(root,'commands.tsv'),timings)
  for (const out of dirs) execFileSync(binary,['--record',out],{stdio:'inherit'})
  await recordDistances(dirs)
}
if (profile) process.exit(0)
const failures = compareRuns(root,modes,shots,frames,34)
if (!before) {
  const control = [['platform','distance_m','frame','mae','peak','gt3','gt10','gt32','temporal_mae']]
  for (const p of platforms) for (const d of distances) {
    const report = execFileSync(binary,['--compare',...modes.map(mode=>dir(root,d,mode,p))],{encoding:'utf8'})
    const rows = report.trim().split('\n').slice(1).map(row=>row.split('\t'))
    assert.deepEqual(rows.map(row=>+row[0]),shots)
    for (const row of rows) {
      control.push([p,d,...row])
      // A repeated manual replay can differ by 9 levels on a few edge
      // pixels. Bound area above 3 levels and check spatial and temporal MAE.
      if (+row[1]>=.05 || +row[6]>=.1 || +row[3] > 1920*1080/10000) failures.push([p,d,...row].join(' · '))
    }
  }
  save(join(root,'control.tsv'),control)
  const repeats = [['platform','frame','mae','peak','gt3','gt10','gt32','temporal_mae']]
  const response = [['platform','frame','region','x','y','width','height','gt10']]
  for (const p of platforms) {
    const path = mode => dir(root,0,mode,p)
    const ref = execFileSync(binary,['--compare',path('manual'),path('repeat')],{encoding:'utf8'})
    for (const row of ref.trim().split('\n').slice(1)) repeats.push([p,...row.split('\t')])
    for (const frame of [0,62,124,142]) {
      const [a,b] = ['machine','still'].map(mode=>pixels(path(mode),frame))
      // İskele ve su şeritleri, kesin nesne maskesi değil.
      for (const [region,x,y,w,h] of [['pose',390,42,605,484],['shadow',320,558,280,55],['water',390,836,600,244]]) {
        let changed = 0
        for(let j=y;j<y+h;j++) for(let i=x;i<x+w;i++) {
          const k = (j*1920+i)*3
          if (Math.max(...[0,1,2].map(c=>Math.abs(a[k+c]-b[k+c])))>10) changed++
        }
        response.push([p,frame,region,x,y,w,h,changed])
      }
    }
  }
  save(join(root,'repeat.tsv'),repeats)
  save(join(root,'response.tsv'),response)
  for (const p of platforms) for (const region of ['pose','shadow','water']) {
    const rows = response.filter(r=>r[0]===p && r[2]===region)
    assert(rows[0][7] < 100 && rows.slice(1).some(r=>r[7]>100),p+' · '+region)
  }
}
assert(!failures.length,failures.join('\n'))
