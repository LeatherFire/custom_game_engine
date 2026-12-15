import { footprints } from './footprints'
import { sample } from './valley-field'

type Surface = (x:number,z:number)=>number
export type Cover = keyof typeof footprints | 'shrub'
export type Placement = {position:[number,number,number],size:number,yaw:number}

// The terrain sampler evaluates the same small set of grid vertices repeatedly
// while testing nearby roots. Keep only the vertices touched during setup.
export function cachedSurface(height:Surface): Surface {
  const rows=new Map<number, Map<number,number>>()
  function vertex(x:number,z:number) {
    let row=rows.get(z)
    if(!row) rows.set(z,row=new Map())
    let y=row.get(x)
    if(y===undefined) row.set(x,y=height(x,z))
    return y
  }
  return (x,z)=>sample(vertex,x,z)
}

export function grade(ground:Surface,x:number,z:number,r:number) {
  const h=ground(x,z)
  const dx=Math.max(Math.abs(ground(x+r,z)-h),Math.abs(ground(x-r,z)-h))
  const dz=Math.max(Math.abs(ground(x,z+r)-h),Math.abs(ground(x,z-r)-h))
  return Math.hypot(dx,dz)/r
}

// Intersect the vertical placement intervals of all the nodes. For a pine
// every root tip must reach ground. For each rigid rock require several
// separate contacts and leave a visible crown on the high side.
export function seat(ground:Surface,kind:Cover,x:number,z:number,size:number,yaw:number): Placement | undefined {
  const base=ground(x,z)
  const tree=kind==='pine', rock=kind==='stone'
  if (kind==='shrub') {
    if (base<.17 || base>1.9 || grade(ground,x,z,size*.32)>.58) return
    return {position:[x,base-.025*size,z],size,yaw}
  }
  if (tree && (base<.3 || grade(ground,x,z,size*.64)>1.12)) return
  const c=Math.cos(yaw)*size, s=Math.sin(yaw)*size
  const at=(u:number,v:number)=>ground(x+c*u+s*v,z-s*u+c*v)
  let upper=base-size*(tree ? .14 : rock ? .105 : .016)
  let lower=base-size*(tree ? .56 : rock ? .27 : .12)
  for(const group of footprints[kind]) {
    const limits:number[]=[]
    for(const [u,h,v] of group.points) {
      const floor=at(u,v)
      if(!rock && floor<(tree ? .025 : .018)) return
      const limit=floor-h*size
      if(rock) limits.push(limit)
      else upper=Math.min(upper,limit-(tree ? .025 : .006)*size)
    }
    if(!tree) {
      const [u,top,v]=group.topPoint
      const exposed=(top-group.bottom)*(rock ? .2 : .28)
      lower=Math.max(lower,at(u,v)-(top-exposed)*size)
      if(rock) {
        // Overhang is natural on rounded stones. Limit its height and
        // anchor at least half of each base.
        limits.sort((a,b)=>a-b)
        upper=Math.min(upper,limits[0]!+.24*size,
          limits[limits.length>>1]!-.028*size)
      }
    }
    if(lower>upper) return
  }
  return {position:[x,upper,z],size,yaw}
}
