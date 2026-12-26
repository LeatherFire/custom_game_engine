// H14, L08 · Serial full-resolution orbits on two locally built revisions.
// Build the trusted baseline and current release binaries before running.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const root=realpathSync(fileURLToPath(new URL('../../',import.meta.url)))
const file='quality.json'
const scenes=['main','nature','lake','walk']
const run=(cwd,cmd,...args)=>execFileSync(cmd,args,{cwd,encoding:'utf8',timeout:150000}).trim()
const short=n=>Math.round(n*1000)/1000
function stats(ns) {
  assert.equal(ns.length,180)
  assert(ns.every(n=>Number.isSafeInteger(n)&&n>0))
  const ms=ns.map(t=>t/1e6).sort((a,b)=>a-b)
  return {meanMs:short(ms.reduce((a,b)=>a+b)/ms.length),p95Ms:short(ms[Math.ceil(ms.length*.95)-1])}
}
function pixels(path,width=1920,height=1080) {
  const buf=execFileSync('ffmpeg',['-v','error','-nostdin','-i',path,'-pix_fmt','rgba','-f','rawvideo','pipe:1'],{maxBuffer:9*1024*1024})
  assert.equal(buf.length,width*height*4)
  return buf
}
function compare(ref,test) {
  const a=pixels(ref),b=pixels(test)
  let max=0,total=0,changed=0
  for(let i=0;i<a.length;i+=4){
    let peak=0
    for(let j=0;j<4;j++){
      const d=Math.abs(a[i+j]-b[i+j])
      total+=d
      peak=Math.max(peak,d)
    }
    max=Math.max(max,peak)
    if(peak>0)changed++
  }
  const hash=p=>createHash('sha256').update(p).digest('hex')
  return {before:hash(a),after:hash(b),changedPixels:changed,meanRgba:+(total/a.length).toFixed(8),max}
}
function measure(before) {
  assert(before,'node scripts/live/quality.mjs BASELINE_DIRECTORY')
  const base=realpathSync(before)
  assert.notEqual(base,root)
  const prior=run(base,'git','rev-parse','HEAD')
  assert.equal(run(base,'git','status','--porcelain'),'','The baseline checkout must be clean')
  mkdirSync(join(root,'.tools'),{recursive:true})
  const dir=mkdtempSync(join(root,'.tools/quality-'))
  console.log(dir)
  const power=()=>run(root,'pmset','-g','batt').split('\n')[0]
  const data={prior,system:run(root,'sw_vers','-productVersion'),
    chip:run(root,'sysctl','-n','machdep.cpu.brand_string'),powerBefore:power(),scenes:[]}
  for(const [i,name] of scenes.entries()){
    const order=i%2?'BAAB':'ABBA'
    const runs=[]
    for(const side of order){
      const cwd=side==='A'?base:root
      const args=['--scene',name,'--bench-frames']
      if(!runs.some(r=>r.side===side))args.push('--capture',join(dir,name+'-'+side+'.png'))
      const stdout=run(cwd,join(cwd,'target/release/luma-engine'),...args)
      const mode=stdout.split('\n').find(x=>x.startsWith('Metal 1920'))
      assert(mode?.includes('DDGI + SSGI') && mode.includes('Local + SSR') && mode.includes('180 frames'))
      if(runs.length)assert.equal(mode,runs[0].mode)
      const frames=stdout.match(/^frames_ns\t([0-9,]+)$/m)[1].split(',').map(Number)
      const summary=stats(frames)
      console.log(name,side,summary)
      runs.push({side,mode,frames,summary})
    }
    const delta=compare(join(dir,name+'-A.png'),join(dir,name+'-B.png'))
    data.scenes.push({name,runs,delta})
  }
  data.powerAfter=power()
  writeFileSync(join(dir,file),JSON.stringify(data,null,2)+'\n')
  return dir
}
export {compare,pixels,stats,scenes}

if(import.meta.main) {
  const dir=process.argv[2]==='--check'?resolve(process.argv[3]??'output/metalfx'):measure(process.argv[2])
  const data=JSON.parse(readFileSync(join(dir,file)))
  assert.match(data.prior,/^[a-f0-9]{40}$/)
  assert.deepEqual(data.scenes.map(s=>s.name),scenes)
  for(const [i,s] of data.scenes.entries()){
    assert.equal(s.runs.map(r=>r.side).join(''),i%2?'BAAB':'ABBA')
    for(const r of s.runs){
      assert.deepEqual(r.summary,stats(r.frames))
      assert.equal(r.mode,s.runs[0].mode)
    }
    if(s.delta.changedPixels===0)assert.equal(s.delta.before,s.delta.after)
  }
  console.log('Quality · 4 scenes × 4 orbits × 180 frames · 1920 × 1080')
}
