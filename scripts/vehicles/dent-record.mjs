// Collect only the reviewed crash samples. Exclude project paths, the engine
// directory, private browser profiles, app state and arbitrary extra files.
import assert from 'node:assert/strict'
import {copyFileSync, mkdirSync, readFileSync, writeFileSync} from 'node:fs'
import {join} from 'node:path'

const [source,out]=process.argv.slice(2)
assert(source && out,'node scripts/vehicles/dent-record.mjs RUN NEW_DIRECTORY')
const read=file=>JSON.parse(readFileSync(join(source,file+'.json')))
const save=(file,data)=>writeFileSync(join(out,file+'.json'),JSON.stringify(data)+'\n')
const copy=(src,name)=>copyFileSync(join(source,src),join(out,name))
mkdirSync(out)

const records={}
for(const [car,frame] of [['regent','17'],['coupe','10'],['kora','17']]){
  const project=car==='regent'?'regent':'circuit'
  const heights={}
  function stages(dir,key){
    const t=read(dir+'/trace')
    const hit=t.findIndex(s=>s.damage.hits>0)
    assert(hit>110 && t.length===hit+121)
    // The step just before the hit through the last frame before reset.
    assert.equal(t.slice(hit).findIndex(s=>!s.damage.hits),82)
    heights[key]=t.slice(hit-1,hit+82).map(s=>s.pos[1])
    return [t[hit],t[hit+76],t.at(-1)]
  }
  const dir='detail-'+car
  const row=records[car]={editor:read('editor/editor-'+car),
    light:stages(dir,'light'),heavy:stages('metal-'+car,'heavy'),heights}
  for(const lang of ['ts','rust']){
    const path=lang+'-web-'+project+'/'+car
    row[lang]=read(path)
    copy(path+'-hit.png',lang+'-'+car+'.png')
  }
  copy(dir+'/panel-'+frame+'.png',car+'-panel.png')
  copy(dir+'/front-76.png',car+'-front.png')
}
save('runs',records)
copy('original/panel-17.png','original-panel.png')
copy('original/front-76.png','original-front.png')
copy('metal-regent/impact.mp4','regent.mp4')
assert.deepEqual(read('partial-regent/trace'),read('detail-regent/trace'))
copy('partial-regent/impact.mp4','regent-partial.mp4')
const before=read('before1/trace'),after=read('after1/trace')
const pairs=[1,2,3,4,5,6].map(i=>['before','after'].map(key=>{
  assert.deepEqual(read(key+i+'/trace'),key==='before'?before:after)
  return read(key+i+'/timings')
}))
save('times',{before,after,pairs})
