// K06 · inspect the original frames without a GPU. --pixels needs ffmpeg.
import assert from 'node:assert/strict'
import {join} from 'node:path'
import {evidence} from '../scenes/report.mjs'
import {pier} from './create.mjs'
import {delta} from './verify.mjs'

const doc=pier()
const camera=doc.nodes.find(n=>n.camera).camera
assert.deepEqual(camera.style,{preset:'line',contour:93,tones:7})
assert.equal(doc.nodes.length,65)
const root='output/styles'
const metal=evidence(join(root,'metal'))
const distinct=new Set(['authored','print','standard','inspector'].map(name=>metal.picture(name)))
assert.equal(distinct.size,4)
metal.fingerprint()
for(const lang of ['ts','rust']){
  const dir=join(root,lang)
  const {read,picture,fingerprint}=evidence(dir)
  const data=read('check.json')
  assert.equal(data.language,lang)
  for(const preset of ['standard','line','print']){
    const {errors,rest,mounted,rolling}=data.observations[preset]
    assert.deepEqual(errors,[])
    assert.equal(rest.touch,4)
    assert.equal(mounted.touch,4)
    assert(Math.abs(rest.speed)<.15 && rolling.speed>4 && rolling.position[2]-rest.position[2]>.5)
    for(const shot of ['car','street']){
      const key=preset+'-'+shot
      picture(key,[1280,720])
      if(preset==='standard')continue
      const diff=data.meanChannelDifference[key]
      assert(diff>5)
      if(process.argv.includes('--pixels')){
        assert.equal(delta(join(dir,key+'.png'),join(dir,'standard-'+shot+'.png')),diff,key)
      }
    }
  }
  picture('line-go',[1280,720])
  fingerprint()
}
console.log('K06 · Rıhtım 07 · Metal ve iki WebGPU paketi · 3 stil · 18 kare')
