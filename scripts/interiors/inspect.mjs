// I01 · Audit the shipped scene packet and the exported, scaled bounds.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {existsSync,mkdirSync,readFileSync,readdirSync,copyFileSync} from 'node:fs'
import {join} from 'node:path'
import {runInNewContext} from 'node:vm'
import {validate} from '../models/validation.mjs'
import {models} from './models.mjs'
import {sidecars} from '../projects/resources.mjs'

export const hash=path=>createHash('sha256').update(readFileSync(path)).digest('hex')
export const names=['loft','loft-detail','listening','listening-detail']
export const count=120
const folder='assets/interiors'
const validator='.tools/q03/validator'
export function ensureValidator(){
  if(existsSync(validator+'/node_modules/gltf-validator/module.mjs'))return
  mkdirSync(validator,{recursive:true})
  for(const file of ['package.json','package-lock.json'])
    copyFileSync(join('scripts/models/validator',file),join(validator,file))
  execFileSync('npm',['ci','--ignore-scripts','--no-fund','--no-audit'],{cwd:validator,stdio:'inherit'})
}

function contents(setup,slot) {
  const data=setup('{}',slot)(1/60,0)
  const rows=[]
  for(let i=0;i<data.length;){
    const wide=(data[i]&16)!==0, op=data[i] & ~16
    assert([0,4,5,6,33,34,41,42].includes(op))
    const start=i+16+(wide?op===6?6:3:0)
    const next=start+data[i+15]
    assert(next<=data.length)
    const row=Array.from(data.slice(i,next))
    const position=row.slice(2,5).map((v,d)=>v+(wide?row[16+d]:0))
    rows.push({op:op===41||op===42?op-8:op,shadow:op===41||op===42,offset:i,row,position,size:row[6],id:row[1],
      path:Buffer.from(data.slice(start,next)).toString()})
    i=next
  }
  return rows
}

function contacts(rows,objects){
  const instances=id=>rows.filter(r=>r.path===folder+'/'+id+'.glb').map(item=>{
    const [bottom,top]=objects[id].bounds.map(x=>x[1]*item.size+item.position[1])
    return {id,bottom,top}
  })
  const checks=[]
  function rests(id,targets) {
    const set=instances(id)
    assert.equal(set.length,targets.length,id)
    for(const [i,{bottom}] of set.entries()) {
      const mm=(bottom-targets[i])*1000
      assert(Math.abs(mm)<.01,id+' · '+mm+' mm')
      checks.push([id,i,+mm.toFixed(5)])
    }
  }
  const surface=id=>instances(id)[0].top
  if(instances('garden-room').length) {
    rests('woven-rug',[0])
    rests('boucle-sofa',[0])
    for(const id of ['moss-chair','stone-table'])rests(id,[surface('woven-rug')])
    for(const id of ['field-vase','cup'])rests(id,[surface('stone-table')])
    rests('stack',[surface('stone-table'),1.0985,1.7155])
    rests('ceramics',[1.7155])
    rests('volumes',[1.0985])
    rests('brass-knot',[.4385])
  }else{
    for(const id of ['kilim','sideboard','floor-lamp','olive']) rests(id,[0])
    for(const id of ['bookcase','speaker']) rests(id,[0,0])
    for(const id of ['deck','receiver']) rests(id,[surface('sideboard')])
    rests('leather-chair',[surface('kilim')])
    rests('pedestal',[surface('kilim'),surface('kilim')])
    rests('stack',[2.692,2.692,surface('pedestal')])
    rests('cup',[surface('pedestal')])
    rests('mushroom',[instances('pedestal')[1].top])
    for(const id of ['ceramics','brass-knot'])rests(id,[1.231])
  }
  return checks
}

export async function inspect(exe){
  ensureValidator()
  const objects={},files=new Set()
  for(const id of Object.keys(models)){
    const path=folder+'/'+id+'.glb'
    const {errors,warnings,infos,hints,messages}=await validate(path)
    const {status,issues,bounds,features}=JSON.parse(execFileSync(exe,[path]))
    assert.equal(errors+warnings+issues.length,0,path+' '+JSON.stringify({issues,messages:messages.slice(0,3)}))
    assert.equal(status,'ok')
    assert.equal(features.normalPrimitives,features.primitives)
    const b=readFileSync(path)
    const doc=JSON.parse(b.toString('utf8',20,20+b.readUInt32LE(12)))
    for(const primitive of doc.meshes.flatMap(m=>m.primitives)){
      if(doc.materials[primitive.material].normalTexture)
        assert(Number.isInteger(primitive.attributes.TANGENT),path+' · missing tangent frame')
    }
    files.add(path)
    for(const p of sidecars(path,path))files.add(p)
    objects[id]={bounds,materials:features.materials,tangents:features.tangentPrimitives,
      status,errors,warnings,infos,hints,notes:[...new Set(messages.map(m=>m.code))]}
  }
  const payload=readdirSync(folder,{recursive:true}).filter(x=>/\.(png|glb)$/.test(x))
  assert.deepEqual([...files].sort(),payload.map(x=>join(folder,x)).sort())
  const setup=runInNewContext(readFileSync('dist/game.js','utf8'))
  const views=names.map((name,i)=>{
    const rows=contents(setup,22+i)
    if(i%2){
      const previous=contents(setup,21+i)
      assert.deepEqual(rows.filter(r=>r.op!==6),previous.filter(r=>r.op!==6))
      assert.notDeepEqual(rows.find(r=>r.op===6),previous.find(r=>r.op===6))
    }
    const points=rows.filter(r=>r.op===33).length,spots=rows.filter(r=>r.op===34).length
    const lights=rows.filter(r=>r.op===33||r.op===34).map(r=>r.id)
    const sun=rows.find(r=>r.op===4).row[14]
    const objectsPlaced=rows.filter(r=>r.op===5).length
    assert.equal(sun===0,i>=2)
    const shadows=rows.filter(r=>r.shadow).map(r=>({id:r.id,faces:r.op===33?6:1,offset:r.offset}))
    assert.deepEqual([points,spots],i<2?[0,0]:[6,12])
    assert.deepEqual(shadows.map(s=>s.faces),i<2?[]:[1,1,6,1,6,1])
    assert.equal(new Set(lights).size,lights.length)
    const camera=rows.filter(r=>r.op===6)
    assert.equal(camera.length,1)
    const checks=i%2?[]:contacts(rows,objects)
    return {name,slot:22+i,objectsPlaced,lights,points,spots,shadows,sun,camera:camera[0].row,checks}
  })
  files.add('assets/nature/pine.glb')
  return {objects,views,assets:Object.fromEntries([...files].sort().map(p=>[p,hash(p)]))}
}
if(import.meta.main){
  const {objects,views,assets}=await inspect(process.argv[2]||'target/release/examples/model_check')
  console.log(Object.keys(objects).length+' GLBs · '+Object.keys(assets).length+' files with pine')
  for(const v of views)console.log(v.name,v.objectsPlaced,v.points,v.spots,v.checks.length)
}
