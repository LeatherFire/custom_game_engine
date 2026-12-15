import type { Scene } from '../ts/engine'
import { field, valleySeed } from './valley-field'
import { cachedSurface, grade, seat, type Cover } from './valley-contact'

export default function valley(scene: Scene) {
  const {height, noise} = field(valleySeed)
  const ground = cachedSurface(height)
  let state = valleySeed
  const between = (lo:number, hi:number) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0
    return lo + (hi-lo)*(state/4294967296)
  }
  scene.model('assets/nature/valley.glb')
  scene.camera({position:[0,9.5,30], target:[0,8.65,8], fov:52})
  scene.sun({direction:[-1,.45,.41],intensity:1.53})

  const rocks: [number, number, number][] = []
  function place(name:Exclude<Cover,'shrub'>,x:number,z:number,size:number) {
    // One random draw per original candidate. A rejected placement must
    // not reshuffle the rest of the forest during hot reload.
    const angle=between(-Math.PI,Math.PI)
    const stone=name==='stone', pine=name==='pine'
    const herb=!pine && !stone
    // Try four orientations in place, then follow a bounded spiral.
    // Keep the open approach to the beach clear of large boulders.
    for(let i=0;i<144;i++) {
      const offset=angle+i*2.39996323
      const radius=i<4 ? 0 : (pine ? .72 : stone ? .69 : .43)*Math.sqrt(i-3)
      const u=x+radius*Math.sin(offset), v=z+radius*Math.cos(offset)
      const y=ground(u,v)
      if (stone && (y<-.45 || y>2.6 || (Math.abs(u)<1.5 && v>18 && v<23) || rocks.some(([a,b,r])=>
          (u-a)**2+(v-b)**2 < (.51*(r+size))**2))) continue
      if (herb && (y<.075 || grade(ground,u,v,.2*size)>.5)) continue
      const fit=seat(ground,name,u,v,size,angle+i*1.327)
      if(!fit) continue
      if(stone) rocks.push([u,v,size])
      scene.model('assets/nature/'+name+'.glb',fit)
      return
    }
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
    place('pine',x,z,age)
  }
  for (const [x,z,size] of [
    [-7.5,22,.9],[-8.6,19,.81],[-10.2,20,.78],[-11.8,15,.7],
    [10.5,17,.66],[11.3,15,.47],[12.9,20,.78],[7,22,.46],
  ] as const) place('pine',x,z,size)
  // Small stands along the projecting spur. The grouping follows
  // the shoreline instead of drawing a uniform band around the pool.
  for(const [cx,cz,r,n] of [[13,-4,4.8,23],[19,3,5.3,14],[-14,-7,5,16],[-14,7,5,13],[10,-30,6,13]] as const) {
    for(let k=0;k<n;k++) {
      const x=cx+between(-r,r), z=cz+between(-r,r)
      if(ground(x,z)>.34) place('pine',x,z,between(.19,.55))
    }
  }
  for (let i=0;i<160;i++) {
    const x=between(-23,24), z=between(-44,28), y=ground(x,z)
    if (y<-.45 || y>2.6) continue
    place('stone',x,z,between(.47,2.6))
  }
  for (let i=0;i<210;i++) {
    const x=between(-11,11), z=between(16,31)
    if (ground(x,z)<.1) continue
    place(i%7===0 ? 'fern' : i%5===0 ? 'flower' : 'grass',x,z,between(.7,2.1))
  }
  // Pockets of damp cover above the gravel line, broken up by bare rock.
  // Ferns prefer the shaded, sheltered pockets. Leave the shallows open.
  scene.model('assets/nature/gravel.glb')
  for (let i=0;i<2490;i++) {
    const x=between(-18.5,17.5), z=between(-9,21)
    const y=ground(x,z)
    if(y<.085 || y>1.75) continue
    const shelter=noise(x*.39,z*.43)+.32*noise(x*1.47,z*1.32)
    if(shelter<-.18 || grade(ground,x,z,.31)>.52) continue
    if(rocks.some(([a,b,r])=>(x-a)**2+(z-b)**2 < (.84*r)**2)) continue
    const kind=y>.24 && shelter>.1 && between(0,1)<.53 ? 'shrub'
      : y>.14 && shelter>.18 ? 'fern' : 'grass'
    const fit=seat(ground,kind,x,z,between(.75,1.85),between(-Math.PI,Math.PI))
    if(fit) scene.model('assets/nature/'+kind+'.glb',fit)
  }
}
