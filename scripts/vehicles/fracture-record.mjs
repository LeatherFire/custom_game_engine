// R10. Only publish the selected captures and numeric samples, never a
// private browser profile, complete project, or an absolute working path.
import assert from 'node:assert/strict'
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {pixels} from '../preview/frames.mjs'
import {difference} from '../scattering/pixels.mjs'
import {evidence} from '../scenes/report.mjs'

export const cars=['regent','coupe','kora']
export const views=['glass','lamp','bumper']

// Compare decoded 8-bit RGB, not compressed bytes. The central rectangle
// excludes the driving HUD. A change there may still include moving smoke.
export function measure(oldFile,newFile){
  const [a,b]=[oldFile,newFile].map(file=>{
    const bytes=readFileSync(file)
    const {width,height,rgb}=pixels(file,bytes)
    assert.deepEqual([width,height],[1280,720])
    return {rgb,hash:sha(bytes)}
  })
  let over10=0,centerOver10=0
  for(let y=0,i=0;y<720;y++)for(let x=0;x<1280;x++,i+=3){
    if(Math.abs(a.rgb[i]-b.rgb[i])>10 || Math.abs(a.rgb[i+1]-b.rgb[i+1])>10 ||
       Math.abs(a.rgb[i+2]-b.rgb[i+2])>10){
      over10++
      if(x>=320 && x<960 && y>=180 && y<540)centerOver10++
    }
  }
  return {...difference(a.rgb,b.rgb),over10,centerOver10,oldSha256:a.hash,newSha256:b.hash}
}

export function rawPair(source,id,view,stage){
  const file=folder=>join(source,folder+'-'+id,view+'-'+stage+'.png')
  return [file('old'),file('detail')]
}

if(import.meta.main){
  const [source,out]=process.argv.slice(2)
  assert(source && out,'node scripts/vehicles/fracture-record.mjs RUN NEW_DIRECTORY')
  const read=file=>JSON.parse(readFileSync(join(source,file+'.json')))
  const save=(file,data)=>writeFileSync(join(out,file+'.json'),JSON.stringify(data)+'\n')
  const copy=(src,name)=>copyFileSync(src,join(out,name+'.png'))
  mkdirSync(out)
  const records={},images={}
  for(const id of cars){
    const project=id==='regent'?'regent':'circuit'
    const row=records[id]={editor:read('editor/editor-'+id)}
    const reference=read('old-'+id+'/trace')
    for(const key of ['old','detail']){
      const trace=key==='old'?reference:read('detail-'+id+'/trace')
      if(key==='detail')assert.deepEqual(trace,reference,id+' · driving trace changed')
      const hit=trace.findIndex(s=>s.damage.hits>0)
      assert(hit>110 && trace.length===hit+121)
      assert.equal(trace.slice(hit).findIndex(s=>!s.damage.hits),82)
      row[key]={
        before:trace[35],first:trace[hit],stopped:trace[hit+76],reset:trace.at(-1),
        heights:trace.slice(hit-1,hit+82).map(s=>s.pos[1]),
      }
    }
    for(const lang of ['ts','rust']){
      const web=lang+'-web-'+project
      const {picture}=evidence(join(source,web))
      const hit=picture(id+'-hit',[1152,720]),reset=picture(id+'-reset',[1152,720])
      assert.notEqual(hit,reset)
      const run=read(web+'/'+id)
      assert.deepEqual(run.errors,[])
      row[lang]={...run,hitSha256:hit,resetSha256:reset}
      copy(join(source,web,id+'-hit.png'),lang+'-'+id)
      if(id==='regent')for(const stage of ['broken','reset']){
        const name='cabin-'+stage
        row[lang][name]=picture(id+'-'+name,[1152,720])
        copy(join(source,web,id+'-'+name+'.png'),lang+'-'+name)
      }
    }
    for(const view of views){
      const name=id+'-'+view
      const pair=rawPair(source,id,view,'76')
      images[name]={before:measure(...rawPair(source,id,view,'before')),after:measure(...pair)}
      copy(pair[0],'old-'+name)
      copy(pair[1],name)
    }
  }
  assert.deepEqual(read('partial-regent/trace'),read('detail-regent/trace'))
  copyFileSync(join(source,'partial-regent/impact.mp4'),join(out,'regent.mp4'))
  save('runs',records)
  save('pixels',images)
  const before=read('before1/trace'),after=read('after1/trace')
  const pairs=[1,2,3,4,5,6].map(i=>['before','after'].map(key=>{
    assert.deepEqual(read(key+i+'/trace'),key==='before'?before:after)
    return read(key+i+'/timings')
  }))
  save('times',{before,after,pairs})
}
