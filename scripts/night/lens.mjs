// A second, generated game with no dependency on the Night Shift assets.
// An intentionally red irradiance chart makes stale lighting easy to spot.
// Two instances of one mesh swap places during an ordinary game update.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {prepare} from '../diagnostics/hosts.mjs'
import {session} from '../diagnostics/session.mjs'
import {create,json} from '../projects/project.mjs'
import {resources} from '../projects/resources.mjs'
import {hash} from '../interiors/inspect.mjs'
import {builder} from '../interiors/geometry.mjs'
import {png} from '../mesh-kit.mjs'
import {pack,record} from '../bake/atlas.mjs'

const platforms=['metal','web']
const cases=['initial','moved','returned','distant','natural','bright','near','stopped','far','pull','hdr','linear','reset']
const local='assets/marker.glb',distant='assets/far.glb'
const hdr='assets/high.glb',linear='assets/linear.glb'
const refraction=['uncovered','window']
function facade(){
  const g=builder('Distant test pattern',(file,key)=>{
    const m=file.material(key,[.01,.01,.01],0,.98)
    file.doc.materials[m.material].emissiveFactor=key==='red'?[.94,.015,.01]:[.02,.76,.93]
    m.tile=1
    return m
  })
  for(let i=-13;i<=13;i++)g.box(i%2?'red':'blue',[i*.855,0,-16],[.855,16,.16])
  return g.file.encode({explicit:true})
}
function windowpane(){
  const g=builder('Monolithic pane',file=>{
    const m=file.material('Clear glass',[.993,1,1],0,.02,{
      KHR_materials_transmission:{transmissionFactor:1},
      KHR_materials_volume:{thicknessFactor:.32},KHR_materials_ior:{ior:1.52}
    })
    file.doc.extensionsUsed=Object.keys(file.doc.materials[m.material].extensions)
    m.tile=1
    return m
  })
  g.box('clear',[0,0,0],[5.8,3.4,.32])
  return g.file.encode({explicit:true})
}
function outside(name){
  return `import type {Scene} from 'luma'
export default function setup(s: Scene){
  s.sun({direction:[0,-1,0],intensity:0})
  s.camera({position:[0,0,2.8],target:[0,0,0],fov:39,look:'natural'})
  s.model('assets/facade.glb')
  ${name==='window'?"s.model('assets/window.glb',{yaw:.48})":''}
}`
}
function marker(x,field,range){
  const g=builder('Marker',file=>Object.assign(file.material('Clay',[.48,.48,.48],0,.88),{charts:[],tile:1}))
  // The batch must be the one registered by meshFile, including its chart list.
  g.box('clay',[0,0,0],[.78,.78,.4],.035)
  const mesh=g.file
  pack([{mesh}],256)
  const matrix=[1,0,0,0,0,1,0,0,0,0,1,0,x-.5,0,0,1]
  return mesh.encode({explicit:true,finish:ctx=>record(ctx,field,matrix,range)})
}
function setup(test) {
  const offset=test==='distant'?100000:0
  const natural=['natural','bright','near','stopped','far','pull','reset'].includes(test)
  const dof=['near','stopped','far','pull','reset'].includes(test)
  const path=offset?distant:test==='hdr'?hdr:test==='linear'?linear:local
  const opts={
    position:[offset,0,2.8],target:[offset,0,0],fov:39,
    ...(test==='initial'?{}:{controls:'manual'}),
    ...(natural?{look:'natural'}:{}),
    ...(test==='bright'?{exposureEV:1}:{}),
    ...(dof?{focusDistance:['near','stopped','pull'].includes(test)?.75:2.6,fStop:test==='stopped'?16:1.5}:{}),
  }
  const pos=(x,z=0)=>JSON.stringify([offset+x,0,z])
  return `import type {Scene} from 'luma'
export default function setup(s: Scene){
  s.sun({direction:[.5,-1,-.2],intensity:0})
  s.camera(${JSON.stringify(opts)})
  const a=s.model('${path}',{position:${pos(-.5)}})
  const b=s.model('${path}',{position:${pos(.5)}})
  s.pointLight({position:[${offset},.95,1.38],color:'#e8f0ff',range:4,intensity:2.4})
  for(let i=0;i<19;i++)s.box({position:[${offset}+(i-9)*.21,.01,-.8],size:[.064,2.5,.05],
      color:i%2?'#969693':'#343642'})
  s.sphere({position:[${offset},-.166,2.044],size:.105,color:'#319987'})
  let i=0
  s.onUpdate(()=>{
    i++
    ${['moved','returned'].includes(test)?'if(i===4){a.set({position:'+pos(.5)+'});b.set({position:'+pos(-.5)+'})}':''}
    ${test==='returned'?'if(i===8){a.set({position:'+pos(-.5)+'});b.set({position:'+pos(.5)+'})}':''}
    ${test==='pull'?'s.camera({...'+JSON.stringify(opts)+' as const,focusDistance:1/((1-i/32)/.75+(i/32)/2.6)})':''}
    ${test==='reset'?'if(i===4)s.camera({position:[0,0,2.8],target:[0,0,0],fov:39})':''}
  })
}`
}
function measure(path){
  const img=execFileSync('ffmpeg',['-nostdin','-v','error','-i',path,'-pix_fmt','rgb24','-f','rawvideo','pipe:1'],
    {maxBuffer:2*1024*1024})
  assert.equal(img.length,768*512*3)
  const box=(x,y,width,height)=>{
    const rgb=[0,0,0]
    let gradient=0
    for(let i=x;i<x+width;i++)for(let j=y;j<y+height;j++){
      const p=3*(768*j+i)
      for(let c=0;c<3;c++){
        rgb[c]+=img[p+c]
        // RMS differences distinguish a sharp edge from the same change
        // spread across multiple pixels by a defocused lens.
        gradient+=(img[p+c]-img[p+c+3])**2
      }
    }
    return {rgb:rgb.map(v=>+(v/(width*height)).toFixed(3)),dx:+Math.sqrt(gradient/(width*height*3)).toFixed(3)}
  }
  return {left:box(221,232,52,48).rgb,right:box(497,232,52,48).rgb,
    background:box(240,48,288,72).dx,foreground:box(313,363,142,103).dx}
}
function bands(path){
  // The unobstructed pattern is more than twice the near march length away.
  const pixels=execFileSync('ffmpeg',['-v','error','-i',path,'-vf','crop=512:1:128:256',
    '-f','rawvideo','-pix_fmt','rgb24','pipe:1'])
  const edges=[]
  let bright=0,side
  for(let i=0;i<512;i++){
    const d=pixels[i*3]-pixels[i*3+2]
    if(Math.abs(d)<30)continue
    bright++
    if(side!==undefined&&side!==(d>0))edges.push(i)
    side=d>0
  }
  return {bright,edges}
}
async function capture(){
  if(!process.argv.includes('--built'))prepare(platforms)
  mkdirSync('output/playwright',{recursive:true})
  const work=mkdtempSync(resolve('output/playwright/i02-optics-'))
  const out=join(work,'review')
  mkdirSync(out)
  console.log('I02 ·',out)
  const {root,game}=create(join(work,'Lens'),'ts',undefined,{starterCharacter:false})
  const entry='src/main.ts', license='licenses/marker.md'
  // Matched controls. The red channel exceeds 4 in both HDR fixtures.
  // One stores the reciprocal scale as alpha, the other uses a larger
  // constant range and no alpha. They should give the same radiance.
  const tint=[132,19,8],divisor=48
  for(const [path,x] of [[local,0],[distant,100000],[hdr,0],[linear,0]]){
    game.assets.push({path,license})
    writeFileSync(join(root,path),marker(x,path===hdr?'hdr.png':'field.png',path===linear?4*255/divisor:4))
  }
  for(const [path,mesh] of [['assets/facade.glb',facade()],['assets/window.glb',windowpane()]]){
    writeFileSync(join(root,path),mesh)
    game.assets.push({path,license})
  }
  writeFileSync(join(root,license),'Synthetic validation fixture, MPL 2.0\n')
  writeFileSync(join(root,'Game.json'),json(game))
  const rgb=Buffer.alloc(3*256*256)
  for(let i=0;i<rgb.length;i+=3)rgb.set(tint,i)
  writeFileSync(join(root,'assets/field.png'),png(256,rgb))
  const rgba=Buffer.alloc(4*256*256)
  for(let i=0;i<rgba.length;i+=4)rgba.set([...tint,divisor],i)
  writeFileSync(join(root,'assets/hdr.png'),png(256,rgba))
  resources(root,game)
  const dir=join(root,'.luma/diagnostics/session-Optics')
  const check=session({root,entry,dir,project:game,platforms,steps:32})
  const results={}
  try {
    for(const name of [...cases,...refraction]){
      const glass=refraction.includes(name)
      writeFileSync(join(root,entry),glass?outside(name):setup(name))
      const pair=await check.run()
      for(const platform of platforms){
        const {attempt,displayed,stale}=pair[platform]
        assert(!stale&&displayed&&!attempt.issues.length,JSON.stringify(attempt.issues))
        const {camera,objects,models}=displayed.inventory
        assert.equal(models.length,name==='window'?2:1)
        const charts=objects.filter(o=>o.lightmap).map(o=>o.lightmap.anchored)
        const key=platform+'-'+name,path=join(out,key+'.png')
        copyFileSync(join(dir,platform,displayed.png),path)
        results[key]={camera,charts,...(glass?bands(path):measure(path)),sha256:displayed.sha256}
        console.log(key,JSON.stringify(results[key]).split(',"sha256"')[0])
      }
    }
  }finally{await check.close()}
  writeFileSync(join(out,'results.json'),json(results))
  return out
}

const out=process.argv.includes('--check')?'output/night/optics':await capture()
const rows=JSON.parse(readFileSync(join(out,'results.json')))
for(const target of platforms) {
  const row=name=>rows[target+'-'+name]
  for(const name of cases) {
    const {charts,camera,left,right,sha256}=row(name)
    assert.equal(hash(join(out,target+'-'+name+'.png')),sha256)
    assert.deepEqual(charts,name==='moved'?[0,1]:[1,0])
    assert(left[0]>left[2]+30&&right[0]<right[2]+15,name+' '+JSON.stringify({left,right}))
    assert.equal(camera.controls,['reset','initial'].includes(name)?undefined:'manual')
    assert.equal(camera.look,['near','stopped','far','pull','bright','natural'].includes(name)?'natural':undefined)
    assert.equal(camera.exposureEV,name==='bright'?1:undefined)
    assert.equal(camera.fStop,name==='stopped'?16:['near','far','pull'].includes(name)?1.5:undefined)
    if(camera.fStop)assert(Math.abs(camera.focusDistance-(['near','stopped'].includes(name)?.75:2.6))<1e-5)
    else assert.equal(camera.focusDistance,undefined)
  }
  for(const name of refraction){
    assert.equal(hash(join(out,target+'-'+name+'.png')),row(name).sha256)
    assert(row(name).bright>455)
    assert(row(name).edges.length>=13&&row(name).edges.length<=17)
  }
  const off=row('uncovered').edges,on=row('window').edges
  const middle=edges=>edges.filter(x=>x>132&&x<380)
  assert(middle(on).every(x=>Math.min(...off.map(y=>Math.abs(x-y)))>=1))
  assert(row('bright').right[1]>row('natural').right[1]+10)
  assert(row('near').background<row('far').background*.8)
  assert(row('near').foreground>row('far').foreground)
  assert(row('near').background<row('stopped').background*.8)
  assert(row('pull').background>row('near').background)
  assert(row('hdr').left[1]>row('initial').left[1]+20)
  for(const key of ['left','right']){
    for(const [test,ref] of [['hdr','linear'],['moved','initial'],['returned','initial'],['distant','initial'],['reset','initial']]){
      assert(row(test)[key].every((v,i)=>Math.abs(v-row(ref)[key][i])<1),test+' vs '+ref+' · '+key)
    }
  }
}
console.log('I02 · optics, chart anchoring and live fallback on both platforms')
