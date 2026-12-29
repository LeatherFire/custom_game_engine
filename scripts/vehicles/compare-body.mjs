// Same parked vehicle in a single GLB and as a set of detachable panels.
// The render target, ground, camera and exposure are identical in each pair.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,cpSync,mkdirSync,readdirSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {pixels} from '../preview/frames.mjs'
import {engine,json} from '../projects/project.mjs'
import {evidence} from '../scenes/report.mjs'
import {bodyAssets} from './breakaway.mjs'
import {circuit} from './create.mjs'

const cars=['coupe','kora']
const views=['back','front','profile','top']
const versions=['whole','panels']
const gallery='output/impact/reflection'

function capture(out){
  mkdirSync(out)
  const vehicleDir='assets/vehicles'
  mkdirSync(join(out,vehicleDir),{recursive:true})
  cpSync(join(vehicleDir,'audio'),join(out,vehicleDir,'audio'),{recursive:true})
  for(const name of readdirSync(vehicleDir)){
    if(/^(coupe|kora)(-.+)?\.glb$/.test(name)){
      const path=join(vehicleDir,name)
      copyFileSync(path,join(out,path))
    }
  }
  for(const [path,bytes] of bodyAssets())writeFileSync(join(out,path),bytes)
  execFileSync('cargo',['build','--release','--locked','--features','diagnostics,audio-check',
    '--example','vehicle_studio'],{cwd:engine,stdio:'inherit'})
  const exe=join(engine,'target/release/examples/vehicle_studio')
  for(const name of versions){
    const dir=join(out,name)
    mkdirSync(dir)
    const scene=join(dir,'scene.json')
    writeFileSync(scene,json(circuit(name==='panels')))
    for(const id of cars)execFileSync(exe,[dir,scene,id,'studio','large',...views],{
      cwd:out,stdio:'inherit',env:{...process.env,VEHICLE_STUDIO_EV:'0.11',VEHICLE_STUDIO_FRAMES:'40'}})
  }
  const rows={}
  for(const id of cars)for(const view of views){
    const key=id+'-'+view
    rows[key]=compare(versions.map(v=>join(out,v,key+'.png')))
  }
  writeFileSync(join(out,'angles.json'),json(rows))
  console.table(Object.fromEntries(Object.entries(rows).map(([k,v])=>[k,v.all])))
  return rows
}

function compare(files){
  const [a,b]=files.map(f=>pixels(f))
  const {width:w,height:h}=a
  assert.deepEqual([w,h,b.width,b.height],[2560,1440,2560,1440])
  const measure=(x,y,width,height)=>{
    let n=0,green=0,total=0,above20=0,max=0
    for(let j=Math.floor(y*h);j<Math.floor((y+height)*h);j++){
      for(let i=Math.floor(x*w);i<Math.floor((x+width)*w);i++){
        for(let c=0;c<3;c++){
          const k=(i+j*w)*3+c,d=Math.abs(a.rgb[k]-b.rgb[k])
          if(c===1)green+=d
          total+=d
          if(d>20)above20++
          max=Math.max(max,d)
        }
        n++
      }
    }
    const fixed=n=>Number(n.toFixed(4))
    return {pixels:n,meanRGB:fixed(total/(3*n)),meanGreen:fixed(green/n),above20,max}
  }
  const result={all:measure(0,0,1,1)}
  if(files.every(f=>f.endsWith('coupe-back.png')))result.window=measure(.635,.333,.075,.045)
  return result
}
const review=process.argv.includes('--reviewed')
const limit=rows=>{
  for(const id of cars)for(const v of views){
    const delta=rows[id+'-'+v]
    assert(delta.all.meanRGB<.15,id+' '+v+' · check colour, shadows and reflections')
  }
  assert(rows['coupe-back'].window.meanRGB<.25,'check the glazing')
}
if(process.argv[2]==='--capture'){
  assert(process.argv.length===4,'--capture NEW_DIRECTORY')
  limit(capture(resolve(process.argv[3])))
}else{
  const {picture,read,fingerprint}=evidence(gallery)
  const results={}
  for(const name of ['initial','reflection','sorted']){
    const pair=versions.map(v=>{
      const f=name+'-'+v+'-coupe-back'
      picture(f,[2560,1440])
      return join(gallery,f+'.png')
    })
    if(review||process.argv.includes('--pixels'))results[name]=compare(pair)
  }
  if(review)writeFileSync(join(gallery,'difference.json'),json(results))
  const delta=read('difference.json')
  if(process.argv.includes('--pixels'))assert.deepEqual(results,delta)
  assert(delta.initial.all.meanRGB>delta.reflection.all.meanRGB)
  assert(delta.reflection.window.meanRGB>delta.sorted.window.meanRGB)
  assert(delta.sorted.all.meanRGB<.05 && delta.sorted.window.meanRGB<.25)
  limit(read('angles.json'))
  fingerprint()
  console.log('R08 · Whole and separate panels · 2 vehicles × 4 views')
}
