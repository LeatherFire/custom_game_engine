// R11 · Select only the measured samples and reviewed views. Keep browser
// profiles, copied game projects and private paths outside the evidence.
import assert from 'node:assert/strict'
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {evidence} from '../scenes/report.mjs'
import {cars,measure} from './fracture-record.mjs'

export const sides=['wheel','right']
export function pair(source,id,side,stage){
  return ['old','new'].map(version=>join(source,version+'-'+id,side+'-'+stage+'.png'))
}

export function sample(trace){
  const hit=trace.findIndex(t=>t.damage.hits>0)
  assert(hit>35 && trace.length===hit+121)
  assert.equal(trace.slice(hit).findIndex(t=>!t.damage.hits),82)
  return {
    before:trace[35],approach:trace[hit-1],first:trace[hit],stopped:trace[hit+76],reset:trace.at(-1),
  }
}

if(import.meta.main){
  const [source,out]=process.argv.slice(2)
  assert(source && out,'node scripts/vehicles/wheel-record.mjs RUN NEW_DIRECTORY')
  const read=name=>JSON.parse(readFileSync(join(source,name+'.json')))
  const save=(name,data)=>writeFileSync(join(out,name+'.json'),JSON.stringify(data)+'\n')
  const copy=(file,name)=>copyFileSync(file,join(out,name+'.png'))
  const records={},images={}
  mkdirSync(out)
  for(const id of cars){
    const old=read('old-'+id+'/trace'),current=read('new-'+id+'/trace')
    const entry=records[id]={old:sample(old),new:sample(current)}
    const native='tyre-'+id
    entry.editor=read('editor/'+native)
    entry.editorSha256=evidence(join(source,'editor')).picture(native+'-flat',[2112,1528])
    copy(join(source,'editor',native+'-flat.png'),'editor-'+id)
    const hit=entry.new.first.frame
    entry.pressures=current.slice(hit,hit+13).map(t=>t.wheels.map(w=>w.pressure))
    for(const side of sides){
      const name=id+'-'+side
      const after=pair(source,id,side,'76')
      images[name]={before:measure(...pair(source,id,side,'before')),after:measure(...after)}
      copy(after[0],'old-'+name)
      copy(after[1],name)
    }
    const folder=join(source,'new-'+id)
    const {picture}=evidence(folder)
    entry.alignment=picture('alignment-76',[1280,720])
    copy(join(folder,'alignment-76.png'),id+'-alignment')
    if(id==='regent'){
      entry.repaired=picture('wheel-reset',[1280,720])
      copy(join(folder,'wheel-reset.png'),id+'-wheel-reset')
    }
    for(const lang of ['ts','rust']){
      const web=lang+'-web-'+(id==='regent'?'regent':'circuit')
      const {picture}=evidence(join(source,web))
      const run=read(web+'/'+id)
      assert.deepEqual(run.errors,[])
      for(const stage of ['before','hit','reset']){
        run[stage+'Sha256']=picture(id+'-'+stage,[1152,720])
      }
      entry[lang]=run
      copy(join(source,web,id+'-hit.png'),lang+'-'+id)
      if(id==='regent'){
        run.oppositeSha256=picture(id+'-opposite',[1152,720])
        copy(join(source,web,id+'-opposite.png'),lang+'-'+id+'-opposite')
      }
    }
  }
  const before=read('before1/trace'),after=read('after1/trace')
  const pairs=[1,2,3,4,5,6].map(i=>['before','after'].map(key=>{
    assert.deepEqual(read(key+i+'/trace'),key==='before'?before:after)
    return read(key+i+'/timings')
  }))
  save('times',{before,after,pairs})
  save('runs',records)
  save('pixels',images)
}
