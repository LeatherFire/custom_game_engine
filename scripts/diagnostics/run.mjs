import {existsSync,mkdirSync,mkdtempSync,watch} from 'node:fs'
import {dirname,join,relative,resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {prepare} from './hosts.mjs'
import {session} from './session.mjs'
import {local} from './compile.mjs'

const {values,positionals}=parseArgs({allowPositionals:true,options:{
  platform:{type:'string',default:'metal'},steps:{type:'string',default:'8'},
  watch:{type:'boolean'},help:{type:'boolean'},
}})
const usage='npm run diagnose -- [game/main.ts] [--platform metal|web|both] [--steps 8] [--watch]'
if(values.help) { console.log(usage); process.exit(0) }
const steps=Number(values.steps)
const root=process.cwd()
const entry=local(root,positionals[0]??'game/main.ts')
if(positionals.length>1 || !entry.endsWith('.ts') || !Number.isInteger(steps) || steps<1 || steps>120 ||
    !['metal','web','both'].includes(values.platform)) throw Error(usage)
const platforms=values.platform==='both'?['metal','web']:[values.platform]
prepare(platforms)
mkdirSync('.tools/ai02',{recursive:true})
const dir=mkdtempSync(resolve('.tools/ai02/session-'))
const live=session({root,entry,dir,platforms,steps})
const watchers=[]
let stop=false, pending=false, wake, timer
function request() { pending=true; wake?.() }
function finish() { stop=true; request() }
try {
  if(values.watch) {
    for(const folder of new Set(['ts','game','assets',dirname(entry)])) {
      if(!existsSync(folder)) continue
      watchers.push(watch(folder,{recursive:true},(_,file)=>{
        if(folder!=='assets' && file && !file.endsWith('.ts')) return
        clearTimeout(timer)
        timer=setTimeout(request,180)
      }))
    }
    process.once('SIGINT',finish)
    process.once('SIGTERM',finish)
    if(process.stdin.isTTY) {
      process.stdin.on('data',request)
      console.error('Değişiklikler izleniyor. Yeni rapor için Enter, çıkmak için Ctrl+C.')
    }
  }
  do {
    pending=false
    const results=await live.run()
    for(const [platform,record] of Object.entries(results)) {
      const file=relative(root,join(dir,platform,'latest.json'))
      console.log(JSON.stringify({file,platform,attempt:record.attempt.id,status:record.attempt.status,
        stale:record.stale,frame:record.attempt.frameId,issues:record.attempt.issues}))
      if(!values.watch && ['error','partial'].includes(record.attempt.status)) process.exitCode=2
    }
    if(values.watch && !pending && !stop) await new Promise(resolve=>{wake=resolve})
    wake=undefined
  } while(values.watch && !stop)
} finally {
  clearTimeout(timer)
  for(const watcher of watchers) watcher.close()
  if(values.watch && process.stdin.isTTY) process.stdin.pause()
  await live.close()
}
