// Offline authoring only. Work in a fresh directory, review, then install.
// The Blender project and the user's references never enter a game package.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync, copyFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {writeSedanAudio} from './audio.mjs'

const base=fileURLToPath(new URL('.',import.meta.url))
const assets=join(base,'../../assets/vehicles/regent')
const manifest=join(base,'regent-source.json')
const rig=join(base,'regent.json')
const blenderPath='/Applications/Blender.app/Contents/MacOS/Blender'
const blender=process.env.BLENDER || (existsSync(blenderPath)?blenderPath:'blender')
const json=path=>JSON.parse(readFileSync(path,'utf8'))
const sha=path=>createHash('sha256').update(readFileSync(path)).digest('hex')
const save=(path,data)=>writeFileSync(path,JSON.stringify(data,null,2)+'\n')
const rays=24
export const views=['hero','front','side','back','nose','right','tail','bay','room','plan','chassis',
  'open','luggage','rim','dial','door','lamps']

// Blender writes the absolute .blend path to tEXt even without a visible
// stamp. Remove metadata without re-encoding any color or image data.
export function studioPng(bytes){
  assert.equal(bytes.readBigUInt64BE(0),0x89504e470d0a1a0an)
  const keep=[bytes.subarray(0,8)]
  let type
  for(let i=8;i<bytes.length;){
    const end=i+12+bytes.readUInt32BE(i)
    assert(end<=bytes.length && type!=='IEND','Malformed studio PNG')
    type=bytes.toString('ascii',i+4,i+8)
    if(!['tEXt','zTXt','iTXt','eXIf','tIME'].includes(type))keep.push(bytes.subarray(i,end))
    i=end
  }
  assert.equal(type,'IEND')
  return Buffer.concat(keep)
}

function sourceHash(){
  const h=createHash('sha256')
  for(const dir of ['atelier','sedan']){
    for(const name of readdirSync(join(base,dir)).filter(f=>f.endsWith('.py')).sort()){
      h.update(dir+'/'+name+'\0').update(readFileSync(join(base,dir,name))).update('\0')
    }
  }
  return h.digest('hex')
}

export function filesFor(rig){
  const {steeringWheel,speedometer,selector}=rig.instruments
  const names=new Set([rig.chassis,steeringWheel.model,speedometer.model,selector.model,'assets/vehicles/regent/honeycomb.glb',
    ...rig.panels.flatMap(p=>[p.model,p.upperModel]).filter(Boolean),
    ...rig.wheels.flatMap(w=>[w.model,w.upright,...w.links.map(l=>l.model)])])
  assert.equal(names.size,29)
  return [...names].sort().map(path=>{
    const m=/^assets\/vehicles\/regent\/([a-z-]+\.glb)$/.exec(path)
    assert(m,path)
    return m[1]
  })
}

function snapshot(folder,file,blender){
  const spec=json(file)
  const names=[...filesFor(spec),'idle.wav','load.wav']
  writeSedanAudio(folder,true)
  assert.deepEqual(readdirSync(folder).filter(k=>/\.(wav|glb)$/.test(k)).sort(),names.slice().sort())
  return {blender,rays,source:sourceHash(),rig:sha(file),files:Object.fromEntries(names.map(n=>[n,sha(join(folder,n))]))}
}

function verified(spec,fit) {
  const joints=spec.panels.filter(p=>p.angleDeg)
  assert.deepEqual(joints.map(p=>p.id).sort(),['front-left','front-right','hood','rear-left','rear-right','trunk'])
  assert.equal(spec.panels.filter(p=>p.upperModel).length,4)
  assert.equal(spec.maxSteerDeg,30)
  assert.equal(spec.wheels.length,4)
  assert.equal(spec.wheels.filter(w=>w.driven).length,2)
  for(const w of spec.wheels) {
    assert.deepEqual([w.radius,w.width,w.raise,w.drop],[.371,.228,.075,.102])
    assert.equal(w.driven,w.axle===1)
    assert.equal(w.steer,1-w.axle)
  }
  assert.deepEqual(fit.trim,{
    'front-left-mirror':0,'front-right-mirror':0,'front-rail':0,'rear-rail':0,spindles:0,blades:0
  })
  assert.deepEqual(fit.cluster.steering,{poses:145,overlaps:0})
  assert.deepEqual(fit.cluster.speed,{poses:61,overlaps:0})
  assert.equal(fit.cluster.selectorMm.length,3)
  const {steeringWheel,speedometer,fullScaleMps,selector}=spec.instruments
  assert.deepEqual([steeringWheel.angleDeg,speedometer.angleDeg,fullScaleMps],[-540,-231.48,53.6448])
  for(const [i,key] of ['reverse','neutral','drive'].entries()){
    assert(Math.abs(fit.cluster.selectorMm[i]-selector[key][0]*1000)<.001)
  }
  assert.equal(fit.wheels.poses,704)
  assert.deepEqual(fit.wheels.byCorner,[341,341,11,11])
  assert.equal(fit.wheels.collisions,0)
  assert(fit.wheels.maxLockDeg>34)
  assert(fit.wheels.minSpringMm>380 && fit.wheels.maxSpringMm<584)
  for(const {id} of joints){
    const adjacent=id==='hood'||id==='trunk'?0:18
    assert.deepEqual(fit.hinges[id],{poses:101,adjacent,atRest:0,inMotion:0,atFull:0},id)
  }
}

function build(folder) {
  if(existsSync(folder))throw Error('Use a new directory for the Blender build')
  const version=execFileSync(blender,['--version'],{encoding:'utf8'}).split('\n')[0]
  const before=sourceHash()
  mkdirSync(folder,{recursive:true})
  execFileSync(blender,['--background','--factory-startup','-t','6','--python-exit-code','1',
    '--python',join(base,'sedan/build.py'),'--',folder,'--check','--assets','--rays',String(rays),'--save',
    '--views',...views,'--width','1536','--samples','48'],{stdio:'inherit'})
  assert.equal(sourceHash(),before,'The art changed during export')
  for(const view of views){
    const path=join(folder,view+'.png')
    writeFileSync(path,studioPng(readFileSync(path)))
  }
  writeSedanAudio(folder)
  verified(json(join(folder,'rig.json')),json(join(folder,'fit.json')))
  save(join(folder,'source.json'),snapshot(folder,join(folder,'rig.json'),version))
}

function install(folder) {
  const previous=json(join(folder,'source.json'))
  const spec=join(folder,'rig.json')
  const fit=json(join(folder,'fit.json'))
  assert.deepEqual(snapshot(folder,spec,previous.blender),previous)
  verified(json(spec),fit)
  for(const f of [...views.map(v=>v+'.png'),'Regent LX.blend'])assert(existsSync(join(folder,f)),f)
  execFileSync(blender,['--background','--factory-startup','-t','3','--disable-autoexec',
    join(folder,'Regent LX.blend'),'--python-exit-code','1','--python',join(base,'check-sedan.py'),
    '--',spec],{stdio:'inherit'})
  mkdirSync(assets,{recursive:true})
  for(const name of Object.keys(previous.files))copyFileSync(join(folder,name),join(assets,name))
  copyFileSync(spec,rig)
  save(manifest,{...previous,fit})
  checkSedan()
}

export function checkSedan() {
  const {fit,...previous}=json(manifest)
  verified(json(rig),fit)
  assert.deepEqual(snapshot(assets,rig,previous.blender),previous,'Review and rebuild Regent LX')
  console.log('Regent LX · 29 models, 2 loops, 704 wheel poses, 6 opening panels, 6 fixed trim checks, 3 instruments')
}

if(import.meta.main){
  const [mode,dir]=process.argv.slice(2)
  if(mode==='--build'&&dir)build(resolve(dir))
  else if(mode==='--install'&&dir)install(resolve(dir))
  else if(mode==='--check')checkSedan()
  else throw Error('sedan.mjs --build NEW_DIRECTORY | --install REVIEWED_DIRECTORY | --check')
}
