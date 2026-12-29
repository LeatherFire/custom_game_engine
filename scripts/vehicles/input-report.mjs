// U06 · Recheck the same recorded vehicle telemetry used in the browser.
import assert from 'node:assert/strict'
import {evidence} from '../scenes/report.mjs'
import {delta} from '../pier/verify.mjs'
import {checkInput} from './controls.mjs'

const {read,picture,fingerprint}=evidence('output/workbench/input')
for(const lang of ['ts','rust'])for(const name of ['wasd','ijkl']){
  const id=lang+'-'+name
  const input=read(id+'.json')
  const [gas,left,,right]=name
  assert.deepEqual(input.keys,{gas,left,right,reset:name==='ijkl'?'u':'r',brake:name==='ijkl'?'ArrowDown':'ArrowLeft'})
  checkInput(input)
  for(const k of [left,right,'park-down'])picture(id+'-'+k,[1152,720])
  for(const view of ['park','view']){
    const root=id+'-'+view+'-'
    for(const shot of ['start','look','return'])picture(root+shot,[1152,720])
    if(process.argv.includes('--pixels')){
      const frame=shot=>'output/workbench/input/'+root+shot+'.png'
      const change=shot=>delta(frame('start'),frame(shot))
      const motion=change('look'), restored=change('return')
      const press=view==='park'?change('down'):0
      console.log(id,view,{press,motion,restored})
      assert(motion>3 && restored<motion*.25 && press<motion*.1,root)
    }
  }
  console.log(id,input.turns.map(t=>Math.round(t.min*36)/10),'km/h')
}
const hot=read('hot.json')
assert(hot.reloads===1 && !hot.failed && hot.speed>3)
picture('hot',[1152,720])
fingerprint()
