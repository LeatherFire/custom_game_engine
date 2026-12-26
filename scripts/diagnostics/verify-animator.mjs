// AI02 / N03 · Aynı glTF'yi kullanan iki modelden yalnızca biri hatalı.
import assert from 'node:assert/strict'
import {copyFileSync,mkdirSync,mkdtempSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {prepare} from './hosts.mjs'
import {session} from './session.mjs'

const platforms=['metal','web']
if(!process.argv.includes('--built')) prepare(platforms)
mkdirSync('.tools/ai02',{recursive:true})
const dir=mkdtempSync(resolve('.tools/ai02/animator-'))
console.log('Kayıt',dir)
const root=join(dir,'project')
for(const name of ['game','ts','assets']) mkdirSync(join(root,name),{recursive:true})
for(const file of ['ts/engine.ts','ts/tsconfig.json']) copyFileSync(file,join(root,file))
const path='assets/crane.glb'
copyFileSync('assets/animation/crane.glb',join(root,path))
const entry='game/animator.ts'
const live=session({root,entry,dir,platforms,steps:8})

function scene(stage) {
  return `import type {Scene} from '../ts/engine'
export default function setup(scene: Scene) {
  const bird = (x:number) => scene.model('${path}', {position:[x,1,0], size:0.52})
  bird(-1.15).animator({initial:'fly',states:{fly:'Flight'},transitions:[]})
  const lead = bird(1.15)
  const controller = lead.animator({
    initial:'fly',
    states:{fly:'Flight',glide:'${stage==='definition'?'MissingStateClip':'Glide'}'},
    transitions:[{from:'fly',to:'glide',when:{speed:{gt:0.1}}}],
  })
  controller.set({speed:1})
  ${stage==='manual'?"lead.play('MissingManualClip')":''}
}
`
}

try {
  for(const stage of ['first','definition','manual','fixed']) {
    writeFileSync(join(root,entry),scene(stage))
    const results=await live.run()
    const missing=stage==='definition'?'MissingStateClip':stage==='manual'?'MissingManualClip':null
    for(const p of platforms) {
      const {attempt,displayed,stale,lastGood}=results[p]
      console.log(p,stage,attempt.status,attempt.issues.map(i=>i.code))
      assert(displayed && !stale,JSON.stringify(attempt.issues))
      const {objects,models}=displayed.inventory
      assert.equal(models.length,1)
      assert(models[0].loaded)
      assert.deepEqual(models[0].objectIds,[1,2])
      assert(!objects[0].animationError)
      const errors=attempt.issues.filter(i=>i.severity==='error')
      if(missing) {
        assert.equal(attempt.status,'partial')
        assert.equal(lastGood.report,'attempt-1.json')
        assert(objects[1].animationError.includes(missing))
        assert.deepEqual(errors,[{severity:'error',code:'ANIMATION_CLIP',path,
          objectIds:[2],message:objects[1].animationError}])
      } else {
        assert(['ok','warning'].includes(attempt.status))
        assert.equal(lastGood.id,displayed.id)
        assert(!objects[1].animationError)
        assert.deepEqual(errors,[])
      }
    }
  }
} finally {await live.close()}
