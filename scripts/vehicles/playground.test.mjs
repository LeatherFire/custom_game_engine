import assert from 'node:assert/strict'
import {test} from 'node:test'
import {existsSync} from 'node:fs'
import {join} from 'node:path'
import {engine} from '../projects/project.mjs'
import {bodyAssets} from './breakaway.mjs'
import {labAssets,labFiles,playground} from './playground.mjs'

const scenes=playground()
const cars={main:'regent',vela:'coupe',kora:'kora'}
function station(car,key){
  const scene=scenes[key===undefined?car:car==='main'?key:car+'-'+key]
  const nodes=new Map(scene.nodes.map(n=>[n.id,n]))
  assert.equal(nodes.size,scene.nodes.length)
  assert.equal(scene.nodes.filter(n=>n.vehicle).length,1)
  assert(nodes.get(cars[car]).vehicle.damage.panels.length>0)
  for(const n of nodes.values())if(n.parent)assert(nodes.has(n.parent))
  return nodes
}

for(const car of Object.keys(cars)){
  test(car+' · W ve S hattı, iki yanda başlangıçta açık ve çıkışta temas eden ray',()=>{
    const field=station(car)
    const width=field.get(cars[car]).vehicle.size[0]
    assert.equal(field.get('front-stop').transform.position[2],-84)
    assert.equal(field.get('rear').transform.rotation[1],Math.PI)
    assert.equal(field.get('rear-stop').transform.position[2],-31)
    assert(field.get('post-stop').body.boxSize)
    for(const [key,s] of [['left',-1],['right',1]]){
      const section=station(car,key)
      const rail=section.get(key+'-rail')
      assert.deepEqual(rail,field.get(key+'-rail'))
      assert.equal(section.get(key).transform.position[0],0)
      const yaw=rail.transform.rotation[1]
      const [w,,length]=rail.body.boxSize
      const mid=rail.transform.position[0]*s-w/2*Math.cos(yaw)
      const offset=length/2*Math.sin(yaw)*s
      assert(mid+offset>width/2+.25 && mid-offset<width/2-.2)
    }
  })

  test(car+' · yükler ve yandan vuruş için tetiksiz düşüş, zemine oturan rampa',()=>{
    for(const key of ['side','roof','glass']){
      const nodes=station(car,key)
      const moving=[...nodes.values()].filter(n=>n.body?.dynamic)
      assert.equal(moving.length,1)
      const [{transform:{position:[x,y,z],scale:[w,h,d]},mesh}]=moving
      assert.equal(mesh,key==='roof'?'box':'sphere')
      if(mesh==='sphere')assert(w===h && h===d)
      if(key==='side'){
        const ramp=nodes.get('ramp')
        const {rotation:[,,angle],position:[a,b,c],scale:[length,t]}=ramp.transform
        const lowX=a-t/2*Math.sin(angle)+length/2*Math.cos(angle)
        const lowY=b+t/2*Math.cos(angle)+length/2*Math.sin(angle)
        assert(ramp.body && !ramp.body.dynamic)
        assert(Math.abs(lowY)<1e-8 && x<lowX && lowX<0 && c===z)
        assert((y-lowY)*Math.cos(angle)-(x-lowX)*Math.sin(angle)>w/2)
      }else{
        assert.equal(x,0)
        assert(y-h/2>3)
        assert(key==='glass'?z<-.65:Math.abs(z)<.25)
      }
    }
  })
  test(car+' · 10 numaralı bariyer ve ayarlanabilir soğutma dayanımı',()=>{
    const nodes=station(car,'mechanics')
    const vehicle=nodes.get(cars[car]).vehicle
    const normal=station(car).get(cars[car]).vehicle
    assert.deepEqual({...vehicle.damage,mechanics:normal.damage.mechanics,smokeAt:normal.damage.smokeAt},
      {...normal.damage,smokeAt:normal.damage.smokeAt})
    assert.equal(vehicle.damage.mechanics.cooling,.4)
    assert.equal(vehicle.damage.smokeAt,.72)
    const wall=nodes.get('mechanics-stop')
    const [w,h,d]=wall.body.boxSize
    const [x,y,z]=wall.transform.position
    const run=-z-(vehicle.size[2]+d)/2
    assert(w>2*vehicle.size[0] && y===h/2 && x===0)
    assert(!wall.body.dynamic && run>=6 && run<=14)
    assert.equal(nodes.get('mechanics-lane').body,undefined)
  })
  test(car+' · çoklu darbede her iki yönde dört ayrı temas hattı',()=>{
    const nodes=station(car,'multi')
    const {size:[,,length],wheels}=nodes.get(cars[car]).vehicle
    assert.equal([...nodes.values()].filter(n=>n.body?.dynamic).length,8)
    for(const parent of ['left-bank','right-bank']){
      const {position:[,rise],rotation:[,yaw]}=nodes.get(parent).transform
      assert.equal(yaw,parent==='left-bank'?0:Math.PI)
      const ramp=nodes.get(parent+'-ramp')
      const [run,thickness,width]=ramp.body.boxSize
      const {position:[a,b],rotation:[,,angle]}=ramp.transform
      const lowX=a-thickness/2*Math.sin(angle)+run/2*Math.cos(angle)
      const lowY=b+thickness/2*Math.cos(angle)+run/2*Math.sin(angle)
      assert(lowX<-4 && Math.abs(lowY)<1e-8)
      if(car==='kora'){
        const exit=nodes.get(parent+'-exit')
        const {position:[x,y],scale:[w,h,d]}=exit.transform
        assert(exit.parent===parent && exit.body && !exit.body.dynamic)
        assert(Math.abs(x-w/2-lowX)<1e-8 && Math.abs(y+h/2-lowY)<1e-8)
        assert.equal(d,width)
        assert.equal(y-h/2,-rise)
        for(const wheel of wheels){
          assert(x+w/2 < -Math.abs(wheel.center[0])-wheel.radius)
          assert(rise>wheel.radius)
        }
      }else assert.equal(rise,0)
      const balls=[...nodes.values()].filter(n=>n.parent===parent && n.body?.dynamic)
      assert.equal(balls.length,4)
      for(const [i,ball] of balls.entries()){
        assert.equal(ball.mesh,'sphere')
        const {position:[x,y,z],scale:[w,h,d]}=ball.transform
        assert.equal(w,h)
        assert.equal(w,d)
        const clearance=(y-lowY)*Math.cos(angle)-(x-lowX)*Math.sin(angle)-w/2
        assert(clearance>0 && clearance<.1)
        const along=(x-lowX)*Math.cos(angle)+(y-lowY)*Math.sin(angle)
        assert(along<0 && along>-run)
        assert(Math.abs(z)+w/2<width/2 && Math.abs(z)<length/2-.25)
        if(i)assert(x<balls[i-1].transform.position[0]-2)
        for(const other of balls.slice(0,i)){
          assert(Math.abs(z-other.transform.position[2])>(w+other.transform.scale[0])/2)
        }
      }
    }
  })
}

test('Model ve ses listesinde üretilen ve mevcut dosyalar eksiksiz',()=>{
  const paths=new Set(labFiles(scenes))
  const generated=new Map([...bodyAssets(),...labAssets()])
  for(const path of paths)assert(generated.has(path)||existsSync(join(engine,path)),path)
  for(const [path,data] of generated){
    assert(paths.has(path),path)
    assert.equal(data.readUInt32LE(0),0x46546c67)
    assert.equal(data.readUInt32LE(8),data.length)
  }
})
