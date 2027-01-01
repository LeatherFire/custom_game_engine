// Refresh only the explicitly reviewed R12 evidence. No player invocation,
// browser profile, directory scans, or project manifests enter this folder.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {compare} from './playground-web.mjs'

const check=process.argv.length===3 && process.argv[2]==='--check'
const [metal,web,rust]=check?['metal','web','rust']:process.argv.slice(2)
assert(check || (metal && web && rust && process.argv.length===5),
  'node scripts/vehicles/playground-report.mjs --check | METAL TS_WEB RUST_WEB')
const root=fileURLToPath(new URL('../../output/impact/playground/',import.meta.url))
const files=new Map()
function record(dir,name,target){
  const bytes=readFileSync(check?join(root,target+'.json'):join(dir,name+'.json'))
  const rows=JSON.parse(bytes,(_,v)=>{
    if(typeof v==='string')assert.match(v,/^[a-z0-9_-]+$/i)
    return v
  })
  files.set(target+'.json',bytes)
  return rows
}
function picture(dir,name,prefix){
  const bytes=readFileSync(check?join(root,prefix+'-'+name+'.png'):join(dir,name+'.png'))
  assert.equal(bytes.readUInt32BE(0),0x89504e47)
  assert.equal(bytes.readUInt32BE(16),dir===metal?1280:1152)
  assert.equal(bytes.readUInt32BE(20),720)
  files.set(prefix+'-'+name+'.png',bytes)
}
const rows=record(metal,'records','metal')
assert.equal(rows.length,15)
for(const name of ['side-before','side-after','left-after','roof-live','roof-focus',
  'glass-after','vela-left-focus','kora-left-focus'])picture(metal,name,'metal')
for(const name of ['right-contact','right-detail'])picture(web,name,'web')
for(const name of ['glass-detail','glass-reset'])picture(rust,name,'web')

const fmt=(v,n=3)=>v.toFixed(n).replace('.',',').replace('-','−')
const table=[['Regent LX',''],['Vela GT','vela-'],['Kora 4×4','kora-']].map(([label,prefix])=>{
  const row=k=>rows.find(r=>r.name===prefix+k)
  for(const [k,zone] of Object.entries({left:'Left',right:'Right',side:'Left',roof:'Top',glass:'Top'})){
    const {hits,amount,position,marks}=row(k)
    assert(hits===0 && amount===0 && marks.length<=2)
    const scrape=k==='left'||k==='right'
    if(scrape)assert(position[2]<-41 && (k==='left'?position[0]>0:position[0]<0))
    assert(marks.some(m=>m.zone===zone && (scrape?m.length>1:m.severity>.2)))
  }
  const max=(k,field)=>Math.max(...row(k).marks.map(m=>m[field]))
  const lengths=['left','right'].map(k=>fmt(max(k,'length'),2))
  const x=['left','right'].map(k=>fmt(row(k).position[0]))
  const severity=['side','roof','glass'].map(k=>fmt(max(k,'severity')))
  return '| '+label+' | '+lengths.join(' / ')+' m | +'+x.join(' / ')+' m | '+severity.join(' | ')+' |'
}).join('\n')

function browser(dir,prefix){
  const summary=record(dir,'summary',prefix+'-summary')
  let control
  for(const k of ['control','left','right','roof','side','glass']){
    const data=record(dir,k,prefix+'-'+k)
    assert.equal(data.station,k)
    if(k==='control')control=data
    assert.deepEqual(compare(data,control),summary[k].contact)
    assert.equal(data.clear.position[0],summary[k].x)
  }
  return summary
}
const ts=browser(web,'web'),r=browser(rust,'rust')
assert.deepEqual(ts,r)
const note='Sağ ray görüntüleri TypeScript, kabin görüntüleri Rust paketinden alındı. '+
    '[Rust koşusunda](rust-summary.json) sol ve sağ raylardaki X konumları sırasıyla +'+
    fmt(r.left.x)+' m ve '+fmt(r.right.x)+' m. Yandan, tavandan ve ön cam bölgesinden gelen yüklerde gövdenin boş koşuya göre en yüksek hız farkları sırasıyla '+
    ['side','roof','glass'].map(k=>fmt(r[k].contact.deltaMps,5)).join(' / ')+' m/s.'
const path=join(root,'README.md')
const original=readFileSync(path,'utf8')
function section(doc,name,text){
  const mark='<!-- '+name+' -->',end='<!-- /'+name+' -->'
  const a=doc.indexOf(mark), b=doc.indexOf(end)
  assert(a>=0 && b>a)
  return doc.slice(0,a+mark.length)+'\n'+text+'\n'+doc.slice(b)
}
const heading=original.match(/^\| Araç \| Sol \/ sağ .*\n\| --- \| .*$/m)?.[0]
assert(heading)
const updated=section(section(original,'metal',heading+'\n'+table),'browser',note)
for(const file of ['metal-gpu.txt','templates.json','inspection-tr.png'])files.set(file,readFileSync(join(root,file)))
const templates=JSON.parse(files.get('templates.json'))
assert.equal(templates.length,17)
const labs=templates.filter(t=>t.template==='playground')
assert.deepEqual(labs.map(t=>t.language),['ts','rust'])
for(const t of labs){
  assert.equal(t.resources,95)
  assert.deepEqual(t.scenes,['main','vela','kora'].flatMap(name=>[
    name,...['left','right','side','roof','glass'].map(k=>name==='main'?k:name+'-'+k)
  ]))
}
const digest=[...files.keys()].sort().map(name=>
  createHash('sha256').update(files.get(name)).digest('hex')+'  '+name).join('\n')
if(check){
  assert.equal(original,updated)
  assert.equal(readFileSync(join(root,'SHA256SUMS'),'utf8'),digest+'\n')
  console.log('R12 · 15 Metal, 6 TS and 6 Rust WebGPU experiments verified')
}else{
  for(const [name,bytes] of files)writeFileSync(join(root,name),bytes)
  writeFileSync(path,updated)
  writeFileSync(join(root,'SHA256SUMS'),digest+'\n')
  console.log('R12 ·',files.size,'files · review the pictures and manual observations in README.md')
}
