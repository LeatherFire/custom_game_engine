// UI08, UI09, A03 and U06 captured from the native editor on two layouts.
// Keep both replays and the CLI parity checks without publishing project IDs.
import assert from 'node:assert/strict'
import {evidence} from '../scenes/report.mjs'

const {read,picture,fingerprint}=evidence('output/workbench')
for(const [width,height] of [[1280,760],[2560,1600]]){
  picture('welcome-'+width,[width,height])
  picture('driving-'+width,[width,height])
  for(const name of ['create','scenes','bindings']){
    const a=picture(name+'-'+width,[width,height])
    const b=picture(name+(name==='create'?'-en-':'-tr-')+width,[width,height])
    assert.notEqual(a,b)
  }
}
for(const key of ['ts','rs']){
  const a=picture(key+'-completion',[2560,1600])
  assert.notEqual(a,picture(key+'-definition',[2560,1600]))
}
assert.notEqual(picture('picker-tr',[2112,1528]),picture('picker-en',[2112,1528]))
assert.notEqual(picture('pcg-tr',[1856,1348]),picture('pcg-en',[1856,1348]))
picture('example',[2560,1600])
// Resources include the declared D1 documents as well as referenced assets.
const counts={island:[6,4],lamp:[8,8],shore:[22],rooms:[68,68],studio:[47,47],
  regent:[41,41],circuit:[63,63],pier:[30,30]}
const expected=Object.entries(counts).flatMap(([template,sizes])=>{
  const scenes=['regent','circuit'].includes(template)?['main','impact']:
    ['studio','pier'].includes(template)?['main']:[]
  return sizes.map((resources,i)=>({
    template,language:i?'rust':'ts',scenes,resources,checks:i?['cargo','wasm32']:['tsc']
  }))
})
assert.deepEqual(read('templates.json'),expected)
const results=read('review.json')
assert.deepEqual(results.map(r=>r.language),['ts','rust'])
for(const {language,browser,diagnostics,macModes,cli,receipts,sameCliPackages,sourcesPreserved} of results){
  assert(sameCliPackages && sourcesPreserved)
  assert.deepEqual(browser.errors,[])
  assert.equal(new Set(receipts).size,2)
  for(const platform of ['metal','web']){
    const report=diagnostics[platform]
    assert.equal(report.kind,language==='ts'?'frame':'cargo-check')
    assert.equal(report.status,'ok')
  }
  for(const k of ['start','move'])assert.equal(picture(language+'-'+k,[960,600]),browser[k])
  assert.notEqual(browser.start,browser.move)
  const [off,on]=macModes
  assert(!off.enabled && !off.generated && on.enabled && on.generated>0)
  assert.deepEqual(cli,on)
  for(const trace of macModes){
    assert.equal(trace.real,24)
    assert.equal(trace.rendered,trace.real)
    assert.equal(trace.submitted,trace.real+trace.generated)
  }
}
fingerprint()
console.log('UI08 · UI09 · A03 · two languages, two layouts, fifteen templates and language combinations, four packages, two live code services, PCG')
