// Arşivi donanım veya derleme olmadan denetle.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {text} from '../projects/project.mjs'

const dir=process.argv[2] ?? 'output/ui'
const read=file=>JSON.parse(text(join(dir,file+'.json')))
const tsv=file=>text(join(dir,file+'.tsv')).trim().split('\n').slice(1).map(row=>row.split('\t'))
function image(file,hash) {
  const bytes=readFileSync(join(dir,file))
  assert.equal(bytes.toString('ascii',1,4),'PNG')
  assert.equal(sha(bytes),hash)
}
const mac=tsv('mac')
const packages=read('packages')
assert.equal(mac.length,2)
assert.notEqual(packages.ts.id,packages.rust.id)
for(const lang of ['ts','rust']) {
  const info=packages[lang]
  const row=mac.find(r=>r[6]===lang)
  assert.equal(row[5],'local.luma.'+info.id)
  assert.equal(row[7],info.binary.sha256)
  assert.deepEqual(row.slice(9),['ok','Metal','24','0','ok'])
  const web=read(lang+'-web')
  assert.deepEqual(web.paused,[true,false,true,false,true])
  assert.equal(web.passThrough,0)
  assert.equal(web.nonzeroPausedDt,0)
  assert.deepEqual(web.errors,[])
  assert(web.keys.includes('ArrowRight') && web.keys.includes('Escape'))
  for(const key of ['menu','options','play','narrow','list']) image(lang+'-web-'+key+'.png',web.images[key])
  const metal=read(lang+'-metal')
  const {menu,options,play,zoom150,zoom200}=metal.screens
  assert.equal(metal.frozenSteps,24)
  assert.equal(menu.focus,'play')
  assert.equal(menu.theme,'dark')
  assert.equal(options.focus,'speed')
  assert.equal(options.theme,'light')
  assert.equal(options.items.find(i=>i.id==='light').value,1)
  assert(Math.abs(options.items.find(i=>i.id==='speed').value-0.55)<1e-5)
  assert.equal(play.paused,false)
  assert(play.items.find(i=>i.id==='progress').value>0.3)
  assert.deepEqual([zoom150.scale,zoom200.scale],[1.5,2])
  for(const [key,screen] of Object.entries(metal.screens)) {
    image(lang+'-metal-'+key+'.png',metal.images[key])
    for(const {bounds:[x,y,w,h]} of screen.items) {
      assert(x>=0 && y>=0 && w>0 && h>0 && (x+w)*screen.scale<=960.01 && (y+h)*screen.scale<=600.01)
    }
  }
  if(lang==='ts') {
    assert(metal.tsBytes[0]>0 && metal.tsBytes.slice(1,13).every(n=>n===0))
    assert(web.tsEmptyPackets>0)
  } else assert.deepEqual(metal.tsBytes,[])
}
assert.deepEqual(read('ts-metal').screens,read('rust-metal').screens)
const records=['metal','web'].map(platform=>{
  const base='diagnostics/'+platform+'/'
  const {projectId,attempt,displayed,stale}=read(base+'attempt-1')
  assert.equal(projectId,packages.ts.id)
  assert.equal(attempt.status,'ok')
  assert.equal(displayed.id,attempt.frameId)
  assert.equal(stale,false)
  image(base+displayed.png,displayed.sha256)
  const api=JSON.parse(text(join(dir,base,attempt.api.file)))
  assert.equal(api.sha256,attempt.api.sourceSha256)
  assert.equal(api.sha256,JSON.parse(text('output/diagnostics/capabilities.json')).sha256)
  const ui=displayed.inventory.ui
  assert.equal(ui.focus,'play')
  assert(ui.items.some(i=>i.id===ui.focus && i.role==='button'))
  return ui
})
assert.deepEqual(...records)
for(const file of ['cost','web-cost']) {
  const rows=tsv(file)
  for(const mode of ['none','hidden','static','changing']) {
    const batch=rows.filter(row=>row[0]===mode)
    assert.equal(batch.length,24)
    const web=file==='web-cost'
    for(const row of batch) {
      assert(+row[2]>=0 && +row[web?3:4]>0)
      if(mode==='none'||mode==='hidden') {
        assert.equal(row[web?4:3],'NA')
        assert.equal(+row[5],0)
      } else if(web) assert.equal(+row[5]>0,mode==='changing')
    }
  }
}
console.log('UI02-C · 4 dağıtım, 20 ekran, 2 AI02 kaydı ve 192 süre örneği doğrulandı.')
