// A controlled replay of the previous TypeScript camera. Rebuild only
// game.js in an isolated copy. Keep the shipped WebGPU engine, controller,
// document, scene assets, camera offsets and sequence of inputs unchanged.
import assert from 'node:assert/strict'
import {cpSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {bundle,writeBundle} from '../projects/build.mjs'
import {captureSeat,compareSeat} from './seat.mjs'

function predicted(source){
  const start=source.indexOf('    if (camera === 2) {')
  const end=source.indexOf('    const chase =',start)
  assert(start>0 && end>start)
  const cabin=source.slice(start,end)
  assert(cabin.includes('vehicle:sedan,'))
  const lead='    const lead = Math.min(dt, .1) - 1/120\n    const [x,y,z] = t.position.map((p,i) => p+lead*t.velocity[i]!) as [number,number,number]\n'
  // Transform eye and target by the last simulated orientation. As in the
  // old project, extrapolate by a frame minus one 120 Hz physics step.
  const project=`      const [i,j,k,w]=t.rotation
      const local = (a:number,b:number,c:number): Vec3 => [
        x+(1-2*(j*j+k*k))*a+2*(i*j-w*k)*b-t.forward[0]*c,
        y+2*(i*j+w*k)*a+(1-2*(i*i+k*k))*b-t.forward[1]*c,
        z+2*(i*k-w*j)*a+2*(j*k+w*i)*b-t.forward[2]*c,
      ]
`
  const camera=cabin.replace('      scene.camera({',project+'      scene.camera({')
    .replace('vehicle:sedan,',"controls:'manual',")
    .replace(/(position|target):\[([^\]]+)\]/g,'$1:local($2)')
  assert.equal(camera.match(/:local\(/g)?.length,2)
  return (source.slice(0,start)+lead+camera+source.slice(end))
    .replace('lens(t: VehicleTelemetry)', 'lens(t: VehicleTelemetry, dt:number)')
    .replace('({input})', '({input,dt})').replace('if (camera) lens(t)', 'if (camera) lens(t,dt)')
}

export async function prediction(work,proof=join(work,'proof')){
  const root=join(work,'ts')
  const source=readFileSync(join(root,'src/main.ts'),'utf8')
  assert.equal(source,readFileSync(new URL('regent.ts',import.meta.url),'utf8'))
  const test=mkdtempSync(join(work,'predicted-'))
  try{
    const web=join(test,'dist/web')
    mkdirSync(join(test,'src'))
    // The compiler reads the manifest to inline project documents.
    for(const file of ['Game.json','tsconfig.json','src/main.ts','src/hints.ts','scenes/main.luma.scene.json','scenes/impact.luma.scene.json'])
      cpSync(join(root,file),join(test,file))
    cpSync(join(root,'dist/web'),web,{recursive:true})
    cpSync(join(web,'assets'),join(test,'assets'),{recursive:true})
    assert((await bundle(test))===readFileSync(join(web,'game.js'),'utf8'),'Copy does not reproduce the shipped script')
    writeFileSync(join(test,'src/main.ts'),predicted(source))
    writeBundle(web,await bundle(test),'web')
    const result=await captureSeat(test,proof,'ts','predicted-seat')
    return compareSeat(result,JSON.parse(readFileSync(join(proof,'ts-seat.json'),'utf8')))
  }finally{
    rmSync(test,{recursive:true,force:true})
  }
}

if(import.meta.main)await prediction(resolve(process.argv[2]))
