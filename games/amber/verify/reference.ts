// İkinci dildeki bağımsız kabul oyunu. Yalnız denetimde paketlenir.
import {createScene, type Vec3} from '../../../ts/engine'

const positions=[[1.1,0],[2.65,-1.35],[0,-1.8],[-2.65,-.75],[-1.95,1.35]] as const
export function start(distance: number) {
  const at=(x:number,y:number,z:number):Vec3=>[distance*.6+x,y,-distance*.8+z]
  return createScene(scene=>{
    scene.ground({position:at(0,0,0),color:'#30585f',metallic:.18,roughness:.34})
    const ball=scene.sphere({position:at(0,.36,0),size:.72,color:'#e54926',metallic:.32,roughness:.19})
    scene.sun({direction:[-3.2,3.5,2]})
    scene.camera({position:at(0,6.4,8.6),target:at(0,0,-.2),fov:35})
    const place=()=>positions.map(([x,z])=>({x,z,id:scene.box({position:at(x,.28,z),size:[.36,.56,.36],yaw:.7,color:'#ffb634',metallic:.72,roughness:.23})}))
    let stones=place()
    for (const side of [-1,1]) {
      for(const [x,z,w,d] of [[side*3.85,0,.28,6],[0,side*2.9,7.5,.25]] as const) {
        scene.box({position:at(x,.12,z),size:[w,.24,d],color:'#dec7a5'})
        scene.box({position:at(x,.14,z),size:[Math.fround(w)+Math.fround(.012),.025,Math.fround(d)+Math.fround(.012)],color:'#dc9d40',metallic:.81,roughness:.28})
      }
    }
    for(let i=-4;i<=4;i++) scene.box({position:at(i*1.45,2.4,-4.2),size:[.38,4.8,.58],color:'#d3ae85'})
    scene.box({position:at(0,4.9,-4.2),size:[13,.3,1.1],color:'#8d4427'})
    let x=0,z=0,restart=Infinity
    scene.onUpdate(({time,dt,input})=>{
      if(time>=restart){x=z=0;stones=place();restart=Infinity}
      x=Math.max(-3.34,Math.min(3.34,x+input.move.x*3*dt))
      z=Math.max(-2.4,Math.min(2.4,z+input.move.y*3*dt))
      ball.set({position:at(x,.36,z)})
      stones=stones.filter(s=>{
        if(Math.hypot(s.x-x,s.z-z)>.46)return true
        s.id.remove()
        scene.sound('amber.wav',{follow:ball})
        return false
      })
      if(!stones.length && restart===Infinity) restart=time+1
    })
  },'{}')
}
