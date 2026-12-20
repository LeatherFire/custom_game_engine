// H01 · Launch one visible player at a time. No capture, debug overlay,
// fixed clock, forced GPU wait or graphics preset override.
import assert from 'node:assert/strict'
import { spawn, execFile, execFileSync } from 'node:child_process'
import { once } from 'node:events'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { createHash } from 'node:crypto'
import { setTimeout as delay } from 'node:timers/promises'
import { webRun } from './browser.mjs'

const read = p => readFileSync(p,'utf8')
const sha = p => createHash('sha256').update(readFileSync(p)).digest('hex')
const route = read('scripts/live/route.tsv').trim().split('\n').slice(1).map(line => {
  const [end,id,mask,x,y] = line.split('\t')
  return {end:+end,id,mask:+mask,x:+x,y:+y}
})
// A comparison selects a read-only build without swapping the running
// developer's files. Keep stable resource names in the archived hashes.
const build = process.env.LUMA_LIVE_BUILD
const scene = process.env.LUMA_LIVE_SCENE ?? 'walk'
assert(['walk','car'].includes(scene),'LUMA_LIVE_SCENE must be walk or car')
const binary = join(build || '.tools/h01','luma-live')
const power = () => execFileSync('pmset',['-g','batt'],{encoding:'utf8'}).replace(/\(id=\d+\)/g,'').trim()
const resources = {
  'luma-live':binary,'luma_bg.wasm':join(build || 'dist','luma_bg.wasm'),
  'luma.js':join(build || 'dist','luma.js'),
}
const models = scene === 'car' ? ['assets/car/concept.glb'] : ['assets/animation/walker.glb',
  'assets/nature/pine.glb','assets/nature/fern.glb','assets/nature/stone.glb']
for (const file of ['dist/game.js','scripts/live/route.tsv',...models]) resources[file] = file

// Sample from outside the player, recording only anonymous RSS totals of the
// test root and its descendants. Shared pages can count more than once.
function monitor(dir) {
  return pid => {
    const rows = []
    const origin = performance.now()
    let stopped = false, busy = false
    const poll = () => {
      if (busy) return
      busy = true
      execFile('/bin/ps', ['-axo','pid=,ppid=,rss='], {maxBuffer:8*1024*1024}, (error, data) => {
        busy = false
        if (stopped || error) return
        const table = data.trim().split('\n').map(line=>line.trim().split(/\s+/).map(Number))
        const tree = new Set([pid])
        let count
        do {
          count = tree.size
          for (const [p,parent] of table) if (tree.has(parent)) tree.add(p)
        } while (count !== tree.size)
        let total = 0, root = 0
        for (const [p,,rss] of table) {
          if (tree.has(p)) total += rss
          if (p === pid) root = rss
        }
        if (root) rows.push([Math.round(performance.now()-origin),tree.size,root,total])
      })
    }
    const timer = setInterval(poll,200)
    poll()
    return () => {
      if (stopped) return
      clearInterval(timer)
      stopped = true
      writeFileSync(join(dir,'rss.tsv'), ['ms\tprocesses\troot_KiB\tsum_KiB',...rows.map(r=>r.join('\t')),''].join('\n'))
    }
  }
}

async function metalRun(dir,gpu,ssr) {
  const args = ['--scene',scene]
  if (ssr) args.push('--ssr')
  if (gpu) args.push(gpu === 'detail' ? '--profile-detail' : '--profile')
  const child = spawn(binary,args,{env:{...process.env,LUMA_LIVE_DIR:resolve(dir)}})
  let log = ''
  for (const s of [child.stdout,child.stderr]) s.on('data',chunk=>log+=chunk)
  const timer = setTimeout(()=>child.kill(),60000)
  const stop = monitor(dir)(child.pid)
  try {
    const [code] = await once(child,'exit')
    assert.equal(code,0,log.slice(-800))
    assert.match(log,/Metal.*Apple .*1920×1080/)
    assert.doesNotMatch(log,/error|failed|warning/i)
    const lines = read(join(dir,'host.tsv')).trim().split('\n').slice(1)
    return { submissions:lines.length, presentations:lines.filter(l=>+l.split('\t').at(-1)>0).length }
  } finally { stop(); clearTimeout(timer) }
}

const [root, ...selected] = process.argv.slice(2)
assert(root,'node scripts/live/run.mjs NEW_DIRECTORY [metal-1 web-1 ...]')
mkdirSync(root,{recursive:true})
// A separate diagnostic control changes the image. Never report this as
// production throughput. Alternate pair order and reverse platform order.
const pairs = ['metal-full1','metal-ssr1','web-ssr1','web-full1',
  'web-full2','web-ssr2','metal-ssr2','metal-full2',
  'metal-full3','metal-ssr3','web-ssr3','web-full3']
const plan = selected[0]==='--pairs' ? pairs : selected.length ? selected : [
  'metal-1','web-1','web-2','metal-2','metal-3','web-3',
  'web-gpu','metal-gpu','metal-detail','web-detail',
]
for (const name of plan) {
  assert.match(name,/^(web|metal)-([1-3]|gpu|detail|(?:full|ssr)[1-3])$/)
  const dir = join(root,name)
  mkdirSync(dir)
  const [target,mode] = name.split('-')
  const gpu = mode === 'detail' ? 'detail' : mode === 'gpu'
  const ssr = mode.startsWith('ssr')
  const meta = {name,scene,localReflections:!ssr,started:new Date().toISOString(),power:power(),
    hashes:Object.fromEntries(Object.entries(resources).map(([k,p])=>[k,sha(p)])) }
  console.log(meta.started, name)
  const result = target==='metal' ? await metalRun(dir,gpu,ssr) : await webRun(dir,route,gpu,monitor(dir),ssr,build,scene)
  for (const [key,file] of Object.entries(resources)) assert.equal(meta.hashes[key],sha(file),'Changed while running: '+file)
  assert(result.presentations > 80)
  assert(read(join(dir,'rss.tsv')).trim().split('\n').length > 40)
  if (gpu) {
    const [frames, skipped, pending] = read(join(dir,'gpu.txt')).split('\n---\n').at(-1).split('\n')[0].split('\t').map(Number)
    Object.assign(result,{frames, skipped, pending})
    assert.equal(frames,result.submissions)
    assert.equal(pending,0)
  }
  const record = {...meta, ...result,finished:new Date().toISOString(),endPower:power()}
  writeFileSync(join(dir,'run.json'), JSON.stringify(record,null,2)+'\n')
  console.log(name,result)
  await delay(1400)
}
