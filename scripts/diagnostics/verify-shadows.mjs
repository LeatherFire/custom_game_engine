// L09 · exercise real scene packets, diagnostics and an independent MCP client.
// No mock shadow textures. Every sample is from frame 32 of a new TS scene.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {connect} from '../mcp/client.mjs'
import {create,json} from '../projects/project.mjs'
import {prepare} from './hosts.mjs'
import {session} from './session.mjs'
import {sha} from './compile.mjs'
import {captureLights} from './rust-lights.mjs'

const check=process.argv.includes('--check')
const systems=['metal','web']
const faces={px:[1,0,0],nx:[-1,0,0],py:[0,1,0],ny:[0,-1,0],pz:[0,0,1],nz:[0,0,-1]}
const cases=['plain',...Object.keys(faces),'spot-plain','spot','seam-plain','seam','far',
  'shift','blocker','uncover','partial','erase','relight','animate','switch-off','switch-on','reuse','cone','pressure','released','inactive']
function source(name) {
  const seam=name.startsWith('seam')
  const d=faces[name]??faces.nz
  const side=d[0]?[0,0,1]:[1,0,0]
  const x=name==='far'?100000.0005:0
  const p=(dist,dx=0)=>[x,2,0].map((a,i)=>a+d[i]*dist+side[i]*dx)
  const target=p(4,seam?4:.76)
  const blocker=p(2,seam?2:.38)
  const size=d.map(v=>v?.2:12)
  const spot=name.startsWith('spot')||name==='cone'
  const initial=!name.endsWith('plain')&&name!=='switch-on'
  const settings={position:p(0),intensity:seam?56:28,range:10,color:'#fff5e1',
    ...initial?{shadow:true}:{},...spot?{angle:32,target}:{}}
  const changes={
    shift:'light.set({position:'+JSON.stringify(p(0,-1.8))+'})',
    blocker:'box.set({position:'+JSON.stringify(p(2,-1.8))+'})',
    uncover:'box.remove()',
    partial:'box.set({position:'+JSON.stringify(p(2,-.8))+'})',
    erase:'box.remove()',
    relight:'light.set({intensity:30,color:"#ffcc88"})',
    animate:'light.set({position:'+JSON.stringify(p(0,.2))+'})',
    'switch-off':'light.set({shadow:false})',
    'switch-on':'light.set({shadow:true})',
    reuse:'light.set({intensity:19})',
    cone:'light.set({angle:38})',
    released:'other.remove()',
    inactive:'light.set({intensity:0})',
  }
  const lines=[
    "import type {Scene} from 'luma'",
    'export default function start(s:Scene){',
    's.camera('+JSON.stringify({position:seam?p(1.4):p(.22,-2.65),target,fov:44})+')',
    's.sun({direction:[0,-1,0],intensity:0})',
    's.box('+JSON.stringify({position:p(4.1,seam?4:0),size,color:'#cccccc',roughness:.81})+')',
    'const box=s.box('+JSON.stringify({position:blocker,size:.63,color:'#6886af',roughness:.45})+')',
    'const light=s.'+(spot?'spotLight':'pointLight')+'('+JSON.stringify(settings)+')',
  ]
  if(['pressure','released'].includes(name)){
    // 2 points, a 3rd point that cannot fit, 4 spots and a last overflow.
    // The farthest 3 are excluded before competing for any atlas slots.
    lines.push('const other=s.pointLight({position:[15,2,0],range:1,shadow:true})',
      's.pointLight({position:[16,2,0],range:1,shadow:true})',
      'for(let i=0;i<5;i++)s.spotLight({position:[20+i,2,0],range:1,shadow:true})',
      'for(let i=0;i<59;i++)s.pointLight({position:[40+i,2,0],range:1,shadow:i>=56})')
  }
  if(changes[name]){
    const at=['relight','animate','cone','switch-on','reuse','partial','erase'].includes(name)?32:4
    lines.push('let tick=0','s.onUpdate(()=>{if(++tick==='+at+'){'+changes[name]+'}})')
  }
  return lines.join('\n')+'\n}\n'
}

function pixels(file){
  const b=execFileSync('ffmpeg',['-nostdin','-v','error','-i',file,'-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:2*1024*1024})
  assert.equal(b.length,768*512*3)
  // The centre ray hits the wall behind the cube, not the cube itself.
  function patch(x,y,half=9){
    let sum=0,peak=0
    for(let j=y-half;j<y+half;j++)for(let i=x-half;i<x+half;i++){
      const at=(j*768+i)*3
      const rgb=(b[at]+b[at+1]+b[at+2])/3
      peak=Math.max(peak,rgb)
      sum+=rgb
    }
    return [+(sum/(4*half*half)).toFixed(3),+peak.toFixed(3)]
  }
  const [center,peak]=patch(384,256)
  const around=[[152,256],[616,256],[384,70],[384,442]].map(([x,y])=>patch(x,y)[0])
  return {center,peak,around}
}

async function run(){
  if(!process.argv.includes('--built'))prepare(systems)
  mkdirSync('output/playwright',{recursive:true})
  const work=mkdtempSync(resolve('output/playwright/l09-cases-'))
  const out=join(work,'review')
  mkdirSync(out)
  console.log('L09 ·',out)
  const {root,game}=create(join(work,'Gölge'),'ts',undefined,{starterCharacter:false})
  const entry='src/main.ts'
  const dir=join(root,'.luma','diagnostics','session-Shadow')
  const live=session({root,entry,dir,project:game,platforms:systems,steps:32})
  const rows=[]
  let client
  try {
    for(const name of cases){
      writeFileSync(join(root,entry),source(name))
      const pair=await live.run()
      client??=await connect(['--project',root])
      for(const platform of systems){
        const {displayed,attempt,stale}=pair[platform]
        assert(!stale&&displayed,JSON.stringify(attempt.issues))
        const snap=await client.call('snapshot',{platform,image:true})
        assert.equal(snap.status,attempt.status)
        assert(!snap.stale)
        assert.equal(snap.frame.id,displayed.id)
        assert.equal(snap.frame.shadowFaceLimit,16)
        assert.equal(snap.frame.lightLimit,64)
        const {pin}=snap
        const image=await client.call('image',{pin})
        assert.equal(sha(image.bytes),displayed.sha256)
        const report=await client.call('items',{pin,group:'issues'})
        const issues=report.items.map(({code,lightIds})=>({code,lightIds}))
        assert.deepEqual(issues,attempt.issues.map(({code,lightIds})=>({code,lightIds})))
        const lamps=[]
        let offset=0
        do {
          const page=await client.call('items',{pin,group:'lights',offset,limit:50})
          lamps.push(...page.items)
          offset=page.next
        }while(offset!==null)
        assert.deepEqual(lamps,displayed.inventory.lights)
        if(name==='spot'){
          const point=await client.call('type',{pin,name:'PointLightOptions'})
          const spot=await client.call('type',{pin,name:'SpotLightOptions'})
          assert.deepEqual(spot.type.extends,['PointLightOptions'])
          assert.equal(point.type.members.shadow.signature,'shadow?: boolean')
        }
        const dest=join(out,platform+'-'+name+'.png')
        writeFileSync(dest,image.bytes)
        const first=lamps[0]
        const row={name,platform,sha256:displayed.sha256,source:sha(source(name)),issues,
          active:lamps.filter(l=>l.active).length,slots:lamps.filter(l=>l.shadowFaces).map(l=>[l.id,l.shadowFaces,l.shadowFacesUpdated]),
          first:{id:first.id,position:first.position,shadow:first.shadow,active:first.active},...pixels(dest)}
        rows.push(row)
        console.log(platform,name,row.center,row.peak,JSON.stringify(row.slots),JSON.stringify(row.issues))
      }
      writeFileSync(join(out,'cases.json'),json(rows))
    }
  }finally{await client?.close();await live.close()}
  return out
}

async function rust(){
  const names=['plain','point','spot'],file='scripts/diagnostics/shadows.rs'
  const analyze=path=>({...pixels(path),sha256:sha(readFileSync(path))})
  const dir=check?'output/local-shadows/rust':
    await captureLights(analyze,{file,names,target:'shadows',id:'L09'})
  const data=JSON.parse(readFileSync(join(dir,'rust.json')))
  assert.equal(data.source,sha(readFileSync(file)))
  assert.equal(data.frames.length,6)
  for(const name of names)for(const side of systems){
    const r=data.frames.find(t=>t.name===name&&t.side===side)
    const path=join(dir,'rust-'+side+'-'+name+'.png')
    assert.equal(r.sha256,sha(readFileSync(path)))
    if(process.argv.includes('--pixels'))assert.deepEqual({name,side,...analyze(path)},r)
    assert(name==='plain'?r.center>100:r.peak<8)
    assert(r.around[0]>70)
    assert(name!=='spot'||r.around[0]<data.frames.find(t=>t.name==='point'&&t.side===side).around[0]-10)
  }
  console.log('L09 · Rust · two targets, three states at 100 km')
}
if(process.argv.includes('--rust-only')) {await rust();process.exit(0)}
const out=check?'output/local-shadows/cases':await run()
const rows=JSON.parse(readFileSync(join(out,'cases.json')))
assert.equal(rows.length,cases.length*systems.length)
for(const name of cases){
  const pair=systems.map(platform=>rows.find(r=>r.name===name && r.platform===platform))
  for(const r of pair){
    assert.equal(sha(source(name)),r.source)
    const file=join(out,r.platform+'-'+r.name+'.png')
    assert.equal(sha(readFileSync(file)),r.sha256)
    if(process.argv.includes('--pixels'))assert.deepEqual(pixels(file),{center:r.center,peak:r.peak,around:r.around})
    assert.equal(r.first.id,1)
    if(name==='far')assert(Math.abs(100000.0005-r.first.position[0])<1e-7)
    if(name==='pressure'||name==='released'){
      assert.equal(r.active,64)
      const full=name==='pressure'
      assert.deepEqual(r.issues,[{code:'LOCAL_LIGHT_LIMIT',lightIds:full?[65,66,67]:[66,67]},
        {code:'LOCAL_SHADOW_LIMIT',lightIds:full?[3,8]:[8,65]}])
      assert.deepEqual(r.slots,[[1,6,0],[full?2:3,6,0],...[4,5,6,7].map(id=>[id,1,0])])
    } else {
      assert.deepEqual(r.issues,[])
      const inactive=name==='inactive'
      const requested=!name.endsWith('plain')&&name!=='switch-off'
      const redraw=['animate','cone','switch-on'].includes(name)
      const size=name==='spot'||name==='cone'?1:6
      assert.equal(r.first.shadow,requested)
      assert.equal(r.first.active,!inactive)
      assert.equal(r.active,inactive?0:1)
      const one=['partial','erase'].includes(name)
      assert.deepEqual(r.slots,requested&&!inactive?[[1,size,one?1:redraw?size:0]]:[],name)
    }
  }
  assert.deepEqual(pair[0].slots,pair[1].slots)
  for(const r of pair){
    const lit=name.endsWith('plain')||['shift','blocker','uncover','switch-off'].includes(name)
    // The last-tick change is sampled without a settling period.
    // Moving the box keeps the central patch in shadow. Deleting it must light the patch.
    if(name==='partial')assert(r.peak<12)
    else if(name==='erase')assert(r.center>100)
    else assert(lit?r.center>80:r.peak<5,name+' · '+r.platform+' · '+r.center+' / '+r.peak)
    assert(name==='inactive'?Math.max(...r.around)<5:Math.max(...r.around)>60,name)
  }
  for(const area of ['center','peak'])assert(Math.abs(pair[0][area]-pair[1][area])<3,name)
  for(let i=0;i<4;i++)assert(Math.abs(pair[0].around[i]-pair[1].around[i])<5,name)
}
console.log('L09 · TS · '+rows.length+' frames, six faces, seam, 64 lights, 16 tiles, MCP and AI02')
if(!process.argv.includes('--ts'))await rust()
