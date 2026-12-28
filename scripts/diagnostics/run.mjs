import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,watch} from 'node:fs'
import {dirname,join,relative,resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {prepare} from './hosts.mjs'
import {session} from './session.mjs'
import {local} from './compile.mjs'

const {values,positionals}=parseArgs({allowPositionals:true,options:{
  platform:{type:'string',default:'metal'},steps:{type:'string',default:'8'},
  watch:{type:'boolean'},help:{type:'boolean'},project:{type:'string'},
}})
const usage='npm run diagnose -- [game/main.ts | --project DİZİN] [--platform metal|web|both] [--steps 8] [--watch]'
if(values.help) { console.log(usage); process.exit(0) }
const steps=Number(values.steps)
const root=realpathSync(values.project??process.cwd())
const entry=local(root,values.project?'src/main.ts':positionals[0]??'game/main.ts')
if(positionals.length>(values.project?0:1) || !entry.endsWith('.ts') || !Number.isInteger(steps) || steps<1 || steps>120 ||
    !['metal','web','both'].includes(values.platform)) throw Error(usage)
const platforms=values.platform==='both'?['metal','web']:[values.platform]
let project
let output=join(root,'.tools/ai02')
if(values.project) {
  project=JSON.parse(readFileSync(join(root,'Game.json'),'utf8'))
  if(!project?.title || !project.id) throw Error('Game.json içinde title ve id gerekiyor.')
  output=join(root,'.luma/diagnostics')
  for(const path of [dirname(output),output,join(root,'src'),join(root,'assets')]) {
    const info=lstatSync(path,{throwIfNoEntry:false})
    if(info && !info.isDirectory()) throw Error('Normal bir dizin gerekli · '+path)
  }
}
prepare(platforms)
mkdirSync(output,{recursive:true})
const dir=mkdtempSync(join(output,'session-'))
const live=session({root,entry,dir,platforms,steps,project})
const watchers=[]
let stop=false, pending=false, wake, timer
function request() { pending=true; wake?.() }
function finish() { stop=true; request() }
try {
  if(values.watch) {
    const folders=project?['src','scenes','assets','licenses','.']:['ts','game','assets',dirname(entry)]
    for(const folder of new Set(folders)) {
      const path=resolve(root,folder)
      if(!existsSync(path)) continue
      watchers.push(watch(path,{recursive:folder!=='.'},(_,file)=>{
        if(folder==='.' && !['Game.json','tsconfig.json','NOTICE.md'].includes(file)) return
        if(folder==='scenes' && file && !file.endsWith('.luma.scene.json')) return
        if(!['assets','licenses','scenes','.'].includes(folder) && file && !file.endsWith('.ts')) return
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
      console.log(JSON.stringify({project:record.project,projectId:record.projectId,file,platform,attempt:record.attempt.id,status:record.attempt.status,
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
