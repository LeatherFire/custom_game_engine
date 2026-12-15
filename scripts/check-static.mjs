// B01 · node scripts/check-static.mjs [.tools/b01/frames] [--no-build] [--scene car|valley]
// Pair both renderers at each setting. Then pair the two settings on each
// renderer. Only the static LOD selector changes. Vegetation stays enabled.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { parseArgs } from 'node:util'
import { platformBuild, recordWeb, review } from './check-platform.mjs'

const routes = new Map([['valley', ['--valley','--bank']], ['car', ['--car']]])
const systems = ['metal','web']
const views = ['camera','sun','mirror']
const tsv = rows => rows.map(row => row.join('\t')).join('\n')+'\n'

export function staticWork(text, mode) {
  const [head,...rows] = text.trimEnd().split('\n')
  assert.equal(head, 'frame\tview\ttriangles\tfull\tdraws\tinstances\treduced')
  assert.equal(rows.length,37*views.length)
  const table = rows.map((row,i) => {
    const [frame,view,...values] = row.split('\t')
    assert.equal(frame,String(Math.floor(i/views.length)))
    assert.equal(view,views[i%views.length])
    assert(values.length===5 && values.every(v=>/^\d+$/.test(v) && Number.isSafeInteger(+v)))
    const [triangles,full,draws,instances,reduced] = values.map(Number)
    assert(triangles<=full && reduced<=instances)
    if (mode!=='lod') assert(triangles===full && reduced===0,'Tam ayrıntıda LOD devreye girdi')
    return {frame:+frame,view,triangles,full,draws,instances,reduced}
  })
  assert(table.some(r=>r.view==='camera' && r.triangles>0),'Kamera sabit geometri çizmedi')
  return table
}

async function measure(binary, root, scene) {
  const dir = join(root,scene)
  mkdirSync(dir)
  const run = (mode, out, ...flags) =>
    execFileSync(binary,[mode,out,...routes.get(scene),...flags],{stdio:'inherit'})
  const summary = [['pair','rgb','motion','worst_frame','gt3','gt10','gt32','peak_00','peak_12','peak_36']]
  const still = {}
  function compare(pair) {
    const out = join(dir,pair)
    run('--compare',out)
    const {frames,stats} = review(out,[scene],scene==='valley')
    still[pair] = frames[0]
    summary.push([pair,stats.rgb.toFixed(8),stats.temporal.toFixed(8),stats.worst,...stats.counts,
      ...[0,12,36].map(i=>frames[i].peak)])
  }

  const work = {}
  // Repeat full detail to measure normal run-to-run variation.
  for (const mode of ['full','lod','repeat']) {
    const out = join(dir,mode)
    mkdirSync(out)
    console.log(scene,mode,'· Metal / WebGPU')
    run('--record',out,...(mode==='lod' ? [] : ['--no-static-lod']))
    if (mode!=='full') {
      assert.deepEqual(readFileSync(join(out,'route.tsv')),readFileSync(join(dir,'full','route.tsv')))
    }
    work[mode] = staticWork(readFileSync(join(out,'work.tsv'),'utf8'),mode)
    await recordWeb(out,[scene],false,mode==='lod')
    compare(mode)
  }
  assert.deepEqual(work.full,work.repeat)
  for (let i=0;i<work.full.length;i++) {
    const {view,frame,triangles,instances} = work.full[i]
    const row = work.lod[i]
    assert.equal(row.full,triangles,scene+' · '+view+' · '+frame)
    assert.equal(row.instances,instances)
    if (view!=='camera') assert.deepEqual(row,work.full[i])
  }
  // The PNG reader names its two inputs metal/ and web/. Temporarily point
  // those names to the full-detail and automatic frames of one renderer.
  for (const system of systems) for (const second of ['lod','repeat']) {
    const pair = second==='lod' ? system : system+'-repeat'
    const out = join(dir,pair)
    mkdirSync(out)
    console.log(scene,pair,'· full /',second)
    const links = []
    try {
      const modes = ['full',second]
      modes.forEach((mode,i)=>{
        const link = join(out,systems[i])
        symlinkSync(join(dir,mode,system),link,'dir')
        links.push(link)
      })
      compare(pair)
    } finally {
      for (const link of links) unlinkSync(link)
    }
  }
  writeFileSync(join(dir,'summary.tsv'),tsv(summary))
  console.log(tsv(summary))
  const camera = work.lod.filter(r=>r.view==='camera')
  assert(camera.some(r=>r.reduced>0 && r.triangles<r.full),scene+' · LOD hiç devreye girmedi')
  if (scene==='car') {
    // Frame 0 starts with the same 32 full-detail frames on each run. At 24
    // the camera has returned but the two temporal histories can still differ.
    // The independent Metal depth test requires exact equality up close.
    // A few LDR values can vary between two identical full-detail runs.
    for (const system of systems) {
      const baseline = still[system+'-repeat']
      assert(still[system].mae <= baseline.mae + 0.002 && still[system].gt32 <= baseline.gt32 + 2,
        system+' · yakın planda renk farkı')
    }
    assert.equal(camera[0].reduced,0,'Yakın planda geometri kaybı')
    assert(camera.some(r=>r.frame>0 && r.frame<=12 && r.reduced>0),'Uzaklaşırken geçiş olmadı')
    assert.equal(camera[24].reduced,0,'Yakına dönerken tam ayrıntı geri gelmedi')
  }
}

async function main() {
  const {values,positionals} = parseArgs({options:{
    scene:{type:'string'}, 'no-build':{type:'boolean'},
  },allowPositionals:true})
  const scenes = values.scene===undefined ? [...routes.keys()] : [values.scene]
  if (positionals.length>1 || !scenes.every(scene=>routes.has(scene))) {
    throw Error('Beklenen · [yeni klasör] [--no-build] [--scene valley|car]')
  }
  const dest = positionals.length ? resolve(positionals[0]) : undefined
  const {binary,verify} = platformBuild(values['no-build'])
  mkdirSync(dest ? dirname(dest) : '.tools/b01',{recursive:true})
  const root = dest ?? mkdtempSync(resolve('.tools/b01/frames-'))
  if (dest) mkdirSync(root)
  console.log('Kayıtlar ·',root)
  for (const scene of scenes) await measure(binary,root,scene)
  verify(root)
}

if (import.meta.main) await main()
