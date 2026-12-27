// Only the listed examples go in the public editor. Never enumerate a
// developer's own project directory or start a game to generate a thumbnail.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,statSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {sidecars} from './projects/resources.mjs'
import {models} from './interiors/models.mjs'
import {views} from '../game/interiors.ts'

const previews='src/editor/previews'
const examples=[
  ['sample','Lantern','Fener'],
  ['car/concept','Concept car','Konsept otomobil'],
  ['architecture/arcade','Arcade','Revak'],
  ['atelier/still-life','Glass workshop','Cam atölyesi'],
  ['nature/fern','Fern','Eğrelti'],
  ['nature/flower','Celandine','Kırlangıç otu'],
  ['nature/grass','Meadow grass','Çayır otu'],
  ['nature/pine','Pine','Çam'],
  ['nature/shrub','Shrub','Çalı'],
  ['nature/stone','Mossy rocks','Yosunlu taşlar'],
  ['nature/stump','Stump','Ağaç kütüğü'],
]
// Enclosed spaces have an authored point of view. Showing the outside
// of the ceiling would hide the walls and floor that the artist is looking for.
const interiorViews={'garden-room':views.loft,'listening-room':views.listening}
const pieces=Object.entries(models).map(([id,[en,,tr]])=>['interiors/'+id,en,tr,interiorViews[id]])
const list=[...pieces,...examples].map(([id,en,tr,view])=>({path:'assets/'+id+'.glb',en,tr,view}))
const hash=p=>createHash('sha256').update(readFileSync(p)).digest('hex')
const target=join(previews,'models.json')
function textures(){
  const paths=list.flatMap(({path})=>sidecars(path,path))
  return Object.fromEntries([...new Set(paths)].sort().map(path=>[path,hash(path)]))
}
function verify(dir) {
  const data=JSON.parse(readFileSync(join(dir,'models.json')))
  assert.equal(data.sha256,hash(join(dir,'models.jpg')))
  assert.equal(data.items.length,list.length)
  assert.deepEqual(data.textures,textures())
  for(const [i,item] of data.items.entries()){
    for(const key of ['path','en','tr'])assert.equal(item[key],list[i][key])
    assert.deepEqual(item.view,list[i].view)
    assert.equal(item.bytes,statSync(item.path).size)
    assert.equal(item.sha256,hash(item.path),item.path)
    assert.equal(item.size.length,3)
    assert(item.size.every(v=>Number.isFinite(v)&&v>=0))
    assert(item.triangles>0)
  }
  console.log('Metal · '+data.items.length+' model cards verified')
}
if(process.argv.includes('--check')) verify(previews)
else {
  mkdirSync('.tools/interiors',{recursive:true})
  const out=mkdtempSync(resolve('.tools/interiors/cards-'))
  console.log(out)
  writeFileSync(join(out,'list.json'),JSON.stringify(list))
  execFileSync('cargo',['run','--quiet','--locked','--release','--features','editor',
    '--example','editor_cards','--',out],{stdio:'inherit'})
  const metrics=JSON.parse(readFileSync(join(out,'sizes.json')))
  const items=list.map((item,i)=>({...item,...metrics[i],bytes:statSync(item.path).size,sha256:hash(item.path)}))
  writeFileSync(join(out,'models.json'),JSON.stringify({sha256:hash(join(out,'models.jpg')),textures:textures(),items},null,2)+'\n')
  verify(out)
  copyFileSync(join(out,'models.jpg'),join(previews,'models.jpg'))
  copyFileSync(join(out,'models.json'),target)
}
