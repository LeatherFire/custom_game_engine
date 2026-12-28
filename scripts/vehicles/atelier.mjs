// The game reads only the exported parts and numerical mounting points.
// Blender is an authoring dependency, never required by a player or editor.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync,readdirSync,mkdirSync,existsSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {coupe,dress} from './coupe.mjs'

const source=fileURLToPath(new URL('./atelier/',import.meta.url))
const assets=fileURLToPath(new URL('../../assets/vehicles/',import.meta.url))
const manifest=new URL('./kora-source.json',import.meta.url)
const rig=new URL('./kora.json',import.meta.url)
const files=['','-cv','-damper','-lower','-piston','-spring','-toe','-upper','-upright','-upright-alt','-wheel']
  .map(key=>'kora'+key+'.glb')
const sha=data=>createHash('sha256').update(data).digest('hex')
const load=url=>JSON.parse(readFileSync(url,'utf8'))
const rays=16

const bundle='/Applications/Blender.app/Contents/MacOS/Blender'
const blender=process.env.BLENDER || (existsSync(bundle)?bundle:'blender')
const authoring=['--background','--factory-startup','-t','4','--python-exit-code','1']
const vela=join(source,'..','vela')
const velaManifest=new URL('./vela-source.json',import.meta.url)
const sports=['coupe.glb','coupe-wheel.glb','coupe-brake.glb','coupe-brake-alt.glb']

function verifiedFit(fit,offroad){
  assert.equal(fit.poses,offroad?560:256)
  assert.equal(fit.contacts,0)
  assert.deepEqual(fit.steeringDeg,offroad?[-39,39]:[-35,35])
  assert.deepEqual(fit.travelMetres,offroad?[-.264,.189]:[-.118,.058])
  if(offroad){
    const [a,b]=fit.damperMetres
    assert(a>.565 && b<1.103 && b>a)
  }
  return fit
}

export function checkFit(spec,offroad){
  const fit=verifiedFit(load(offroad?manifest:velaManifest).fit,offroad)
  assert.deepEqual([-spec.maxSteerDeg,spec.maxSteerDeg],fit.steeringDeg)
  for(const wheel of spec.wheels){
    assert.deepEqual([-wheel.drop,wheel.raise],fit.travelMetres)
    if(offroad)assert.equal(wheel.links.length,10)
    else {
      assert.deepEqual(wheel.links,[{model:'assets/vehicles/kora-cv.glb',length:.64,steer:true,
        chassis:[Math.sign(wheel.center[0])*.324,-.23624,wheel.center[2]],hub:[Math.sign(wheel.center[0])*(-.06),0,0]}])
    }
  }
  return fit
}

function velaState(folder,version){
  const hash=createHash('sha256').update(fingerprint()).update(coupe())
  for (const name of readdirSync(vela).filter(s=>s.endsWith('.py')).sort())
    hash.update(name).update(readFileSync(join(vela,name)))
  hash.update(readFileSync(new URL('./coupe.mjs',import.meta.url)))
  return {blender:version,rays:16,source:hash.digest('hex'),files:Object.fromEntries(
    sports.map(name=>[name,sha(readFileSync(join(folder,name)))])
  )}
}

function buildVela(folder){
  if(existsSync(folder))throw Error('Use a new directory for the Blender build.')
  const version=execFileSync(blender,['--version'],{encoding:'utf8'}).split('\n')[0]
  mkdirSync(folder,{recursive:true})
  const base=coupe()
  writeFileSync(join(folder,'base.glb'),base)
  execFileSync(blender,[...authoring,'--python',join(vela,'build.py'),'--',folder,'--clearance','--ao'],{stdio:'inherit'})
  writeFileSync(join(folder,sports[0]),dress(readFileSync(join(folder,'arches.glb')),readFileSync(join(folder,'vela-gt.glb'))))
  writeFileSync(join(folder,sports[1]),readFileSync(join(folder,'vela-wheel.glb')))
  writeFileSync(join(folder,sports[2]),readFileSync(join(folder,'vela-caliper.glb')))
  writeFileSync(join(folder,sports[3]),readFileSync(join(folder,'vela-caliper-alt.glb')))
  execFileSync(blender,[...authoring,'--python',join(vela,'blend.py'),'--',folder],{stdio:'inherit'})
  writeFileSync(join(folder,'source.json'),JSON.stringify(velaState(folder,version),null,2)+'\n')
}

function installVela(folder){
  const state=load(join(folder,'source.json'))
  assert.deepEqual(velaState(folder,state.blender),state)
  state.fit=verifiedFit(load(join(folder,'fit.json')),false)
  for(const name of sports)writeFileSync(join(assets,name),readFileSync(join(folder,name)))
  writeFileSync(velaManifest,JSON.stringify(state,null,2)+'\n')
  checkVela()
}

export function checkVela(){
  const {fit,...previous}=load(velaManifest)
  verifiedFit(fit,false)
  assert.deepEqual(velaState(assets,previous.blender),previous,'Inspect and rebuild Vela GT')
  console.log('Vela GT · checked the source body, aero kit, wheel and upright.')
}

function fingerprint(){
  const hash=createHash('sha256')
  for(const name of readdirSync(source).filter(s=>s.endsWith('.py')).sort())
    hash.update(name).update('\0').update(readFileSync(join(source,name))).update('\0')
  return hash.digest('hex')
}

function snapshot(folder,settings,version){
  const wheels=load(settings)
  assert.equal(wheels.length,4)
  const used=new Set(['kora.glb','kora-wheel.glb'].map(f=>'assets/vehicles/'+f))
  for(const wheel of wheels){
    assert.equal(wheel.links.length,10)
    used.add(wheel.upright)
    for(const link of wheel.links) used.add(link.model)
  }
  assert.deepEqual([...used].sort(),files.map(f=>'assets/vehicles/'+f).sort())
  return {blender:version,rays,source:fingerprint(),rig:sha(readFileSync(settings)),
    files:Object.fromEntries(files.map(name=>{
      const data=readFileSync(join(folder,name))
      assert.equal(data.readUInt32LE(0),0x46546c67)
      assert.equal(data.readUInt32LE(8),data.length)
      const doc=JSON.parse(data.toString('utf8',20,20+data.readUInt32LE(12)))
      const triangles=doc.meshes.flatMap(m=>m.primitives).reduce((n,p)=>n+doc.accessors[p.indices].count/3,0)
      assert.ok(triangles>0 && doc.images?.every(i=>i.bufferView!=null)!==false)
      return [name,{sha256:sha(data),triangles,bytes:data.length}]
    }))}
}

export function checkKora(){
  const {fit,...previous}=load(manifest)
  verifiedFit(fit,true)
  assert.deepEqual(snapshot(assets,rig,previous.blender),previous,'Inspect and rebuild the Kora geometry')
  console.log('Kora · checked the body, wheel, paired uprights, seven interchangeable parts and 40 mounts.')
}

function build(folder){
  if(existsSync(folder))throw Error('Use a new directory for the Blender build.')
  const version=execFileSync(blender,['--version'],{encoding:'utf8'}).split('\n')[0]
  mkdirSync(folder,{recursive:true})
  const before=fingerprint()
  execFileSync(blender,[...authoring,
    '--python',join(source,'build.py'),'--',folder,'--ao',String(rays),'--clearance','--blend',
    '--views','front','back','profile','rear','top','detail','--samples','24','--size','1920'],{stdio:'inherit'})
  const state=snapshot(folder,join(folder,'rig.json'),version)
  assert.equal(before,state.source)
  writeFileSync(join(folder,'source.json'),JSON.stringify(state,null,2)+'\n')
}

function install(folder){
  const previous=load(join(folder,'source.json'))
  const settings=join(folder,'rig.json')
  assert.deepEqual(snapshot(folder,settings,previous.blender),previous)
  previous.fit=verifiedFit(load(join(folder,'fit.json')),true)
  for(const name of files)writeFileSync(join(assets,name),readFileSync(join(folder,name)))
  writeFileSync(rig,readFileSync(settings))
  writeFileSync(manifest,JSON.stringify(previous,null,2)+'\n')
  checkKora()
}
if(import.meta.main){
  const [mode,dir]=process.argv.slice(2)
  if(mode==='--build' && dir)build(resolve(dir))
  else if(mode==='--install' && dir)install(resolve(dir))
  else if(mode==='--build-vela' && dir)buildVela(resolve(dir))
  else if(mode==='--install-vela' && dir)installVela(resolve(dir))
  else if(mode==='--check'){checkKora();checkVela()}
  else throw Error('atelier.mjs --build[-vela] OUTPUT | --install[-vela] REVIEWED_OUTPUT | --check')
}
