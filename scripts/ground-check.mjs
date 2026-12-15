import assert from 'node:assert/strict'
import {readNodes} from './footprint.mjs'

// Both meshes use rows of increasing x and z. Check the diagonal and the
// presence of both triangles in every cell, including re-ordered valley tiles.
export function gridSurface(name, xs, zs) {
  const {vertices,indices}=readNodes(name,0,0)[0]
  const x=xs.map(Math.fround), z=zs.map(Math.fround), w=x.length
  assert.equal(vertices.length,w*z.length)
  assert.equal(indices.length,6*(w-1)*(z.length-1))
  const heights=Float32Array.from(vertices,([u,h,v],i)=>{
    assert(u===x[i%w] && v===z[Math.floor(i/w)] && Number.isFinite(h))
    return h
  })
  const visited=new Uint8Array(vertices.length)
  for(let i=0;i<indices.length;i+=3) {
    const a=indices[i], b=indices[i+1], c=indices[i+2]
    const second=c===b+1, id=second?a-1:a, mask=second?2:1
    assert(id>=0 && id<vertices.length-w && id%w<w-1)
    assert(b===id+w && c===id+(second?w:0)+1)
    assert(!(visited[id]&mask))
    visited[id]|=mask
  }
  function cell(axis,t) {
    let lo=0, hi=axis.length-1
    assert(t>=axis[0] && t<=axis[hi], 'Sample outside '+name)
    while(hi-lo>1) {
      const mid=(lo+hi)>>>1
      if(t<axis[mid]) hi=mid
      else lo=mid
    }
    return lo
  }
  return (px,pz)=>{
    const i=cell(x,px), j=cell(z,pz), k=j*w+i
    const u=(px-x[i])/(x[i+1]-x[i]), v=(pz-z[j])/(z[j+1]-z[j])
    return u+v<=1 ? (1-u-v)*heights[k]+u*heights[k+1]+v*heights[k+w]
      : (u+v-1)*heights[k+w+1]+(1-v)*heights[k+1]+(1-u)*heights[k+w]
  }
}

export function inspectModel(name,ground,water=()=>0) {
  return inspectParts(readNodes(name),ground,water)
}

export function inspectParts(nodes,ground,water=()=>0) {
  const parts=nodes.map(node=>({...node,used:new Set(node.indices)}))
  return function inspect({position,size,yaw=0}) {
    const [x,y,z]=position.map(Math.fround), s=Math.fround(size)
    const c=Math.cos(Math.fround(yaw))*s, t=Math.sin(Math.fround(yaw))*s
    return parts.map(({vertices,indices,used})=>{
      let minGap=Infinity, maxGap=-Infinity, high=-Infinity, low=Infinity, aboveWater=-Infinity
      const gaps=new Float64Array(vertices.length)
      for(const i of used) {
        const [a,b,d]=vertices[i]
        const u=x+c*a+t*d, v=z-t*a+c*d, h=y+s*b
        const gap=gaps[i]=h-ground(u,v)
        minGap=Math.min(minGap,gap)
        maxGap=Math.max(maxGap,gap)
        low=Math.min(low,h)
        high=Math.max(high,h)
        aboveWater=Math.max(aboveWater,h-water(v))
      }
      // Opposite signs on an edge prove contact even for disconnected meshes.
      let crossing=false
      for(let i=0;i<indices.length && !crossing;i+=3) {
        const a=gaps[indices[i]], b=gaps[indices[i+1]], d=gaps[indices[i+2]]
        crossing=Math.min(a,b,d)<0 && Math.max(a,b,d)>0
      }
      // A vertical clearance relative to height, not a measure of visible area.
      return {minGap,maxGap,aboveWater,exposure:maxGap/(high-low),vertices:used.size,crossing}
    })
  }
}
