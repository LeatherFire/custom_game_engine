import type { Scene } from '../ts/engine'
import { field, sample, valleySeed } from './valley-field'

export default function valley(scene: Scene) {
  const {height, noise} = field(valleySeed)
  const ground = (x:number,z:number) => sample(height,x,z)
  let state = valleySeed
  const between = (lo:number, hi:number) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0
    return lo + (hi-lo)*(state/4294967296)
  }
  scene.model('assets/nature/valley.glb')
  scene.camera({position:[0,9.5,30], target:[0,8.65,8], fov:52})
  scene.sun({direction:[-1,.45,.41],intensity:1.53})

  function place(name:string,x:number,z:number,size:number,sink:number) {
    scene.model('assets/nature/'+name+'.glb', {
      position:[x,ground(x,z)-sink*size,z], size, yaw:between(-Math.PI,Math.PI),
    })
  }

  // The sheltered western bank carries old stands. Leave the exposed
  // buttresses clear, with scattered younger trees on the scree below.
  for (let i=0;i<1350;i++) {
    const x = between(-64,46), z = between(-110,31)
    if (z>10 && Math.abs(x)<12) continue
    const y = ground(x,z)
    if (y < .32 || y > 26 || Math.abs(ground(x+.8,z)-y)>.63 ||
        Math.abs(ground(x,z+.8)-y)>.67) continue
    const grove = noise(x*.091,z*.08)+.42*noise(x*.22,z*.24)
    if (grove < (x<-9 ? -.55 : .16) || (z>15 && x>0)) continue
    const age = Math.max(.22,1-y*.021)*between(.27,.64)
    place('pine',x,z,age,.3)
  }
  for (const [x,z,size] of [
    [-7.5,22,.9],[-8.6,19,.81],[-10.2,20,.78],[-11.8,15,.7],
    [10.5,17,.66],[11.3,15,.47],[12.9,20,.78],[7,22,.46],
  ] as const) place('pine',x,z,size,.24)
  // A pair of small stands along the projecting spur. The grouping follows
  // the shoreline instead of drawing a uniform band around the pool.
  for(const [cx,cz,r,n] of [[13,-4,4.8,23],[19,3,5.3,14],[-14,-7,5,16],[-14,7,5,13],[10,-30,6,13]] as const) {
    for(let k=0;k<n;k++) {
      const x=cx+between(-r,r), z=cz+between(-r,r)
      if(ground(x,z)>.34) place('pine',x,z,between(.19,.55),.22)
    }
  }
  for (let i=0;i<160;i++) {
    const x=between(-23,24), z=between(-44,28), y=ground(x,z)
    if (y<-.45 || y>2.6) continue
    place('stone',x,z,between(.47,2.6),.18)
  }
  for (let i=0;i<210;i++) {
    const x=between(-11,11), z=between(16,31)
    if (ground(x,z)<.1) continue
    place(i%7===0 ? 'fern' : i%5===0 ? 'flower' : 'grass',x,z,between(.7,2.1),.022)
  }
}
