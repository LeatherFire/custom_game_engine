// Run with Node 25. One shared vertex grid, a contiguous index range per
// patch, a separate reference differing only in the number of ranges.
import {mkdirSync,writeFileSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
import {field, ease, valleySeed, tileCells, xs, zs} from '../game/valley-field.ts'
import {u32,rgbPng} from './land-image.mjs'

const {sin,cos,max,min,abs,hypot,PI} = Math
const stride=xs.length
const count=xs.length*zs.length
const lake = [30,48]
const tileTriangles = 2*tileCells*tileCells
const mix = (a,b,t) => a + (b-a)*t

// Tileable PBR detail. Wrap the sample derivatives at both edges to avoid
// introducing a seam through the normal map or the first mip level.
function maps(n) {
  const color = new Uint8ClampedArray(n*n*3), normal = new Uint8ClampedArray(n*n*3)
  const h = new Float32Array(n*n)
  let state = 2541
  const next = () => (state = (Math.imul(state,1664525)+1013904223)>>>0)/4294967296
  for (let j=0;j<n;j++) for(let i=0;i<n;i++) {
    const x = 2*PI*i/n, z = 2*PI*j/n, k = n*j+i
    const warp = .7*cos(2*z-x)+.44*sin(4*x+5*z)+.21*cos(11*x-z)
    const layer = sin(5*x-8*z+warp)+.5*cos(8*x+4*z-warp)+.19*sin(39*x+23*z+warp*7)
    const split = max(0,1-12*abs(layer))
    const grain = sin(67*x-z+9*warp)*cos(32*z+13*x)+.54*cos(81*z-4*x)
    const dust = next()-.5
    h[k] = .41*layer-.82*split+.19*grain+.57*dust
    const grey = 222+4*layer-24*split+8*grain+46*dust
    color.fill(grey,k*3,k*3+3)
  }
  for(let j=0;j<n;j++) for(let i=0;i<n;i++){
    const dx=h[n*j+(i+n-1)%n]-h[n*j+(i+1)%n]
    const dz=h[n*((j+n-1)%n)+i]-h[n*((j+1)%n)+i]
    const s=127/hypot(dx,dz,1)
    normal.set([128+s*dx,128+s*dz,128+s],3*(j*n+i))
  }
  return [rgbPng(n,color),rgbPng(n,normal)]
}

export function grid(seed) {
  const {height,noise}=field(seed)
  const ys=new Float32Array(count)
  for (let j=0;j<zs.length;j++) for (let i=0;i<xs.length;i++) {
    const y=height(xs[i],zs[j])
    if (!Number.isFinite(y) || (y<=0 && (abs(xs[i])>=lake[0] || abs(zs[j]+22)>=lake[1]))) {
      throw Error('Invalid height or unbounded lake at '+i+' '+j)
    }
    ys[j*stride+i]=y
  }
  return {ys,noise}
}

export function attributes({ys,noise},i,j) {
  const k = j*stride+i, x=xs[i], z=zs[j], y=ys[k]
  const l=max(0,i-1), r=min(stride-1,i+1), b=max(0,j-1), t=min(zs.length-1,j+1)
  const dx=(ys[j*stride+r]-ys[j*stride+l])/(xs[r]-xs[l])
  const dz=(ys[t*stride+i]-ys[b*stride+i])/(zs[t]-zs[b])
  const slope=hypot(dx,dz), d=hypot(dx,1,dz), tang=hypot(1,dx)
  const normal=[-dx/d,1/d,-dz/d]
  const tangent=[1/tang,dx/tang,0,-1]
  const uv=[.53*x+.22*sin(.59*z)+.14*noise(.61*x,.32*z),.57*z+.13*cos(.61*x)+.14*noise(.45*x,.58*z)]
  // Snow collects on gentle shelves and in steep sheltered gullies.
  const streak=noise(.28*x+.11*y,.15*z)+.5*noise(x*.76,z*.28)
  const patch=noise(.09*x,.083*z)+.47*noise(x*.34,z*.33)
  const wet=ease((.86-y)*1.3)
  const bare=ease((slope-.52+.29*patch)*1.86 + max(0,(y-15)/20))
  const snow=ease((y-30+6*patch+3*streak)/15)*ease((1.64-slope+.56*streak)*1.5)
  const sun = .92 + .29*patch+.19*streak+.12*noise(x*2,z*2)
  const bedding = cos(1.18*y+.23*x+.15*z+streak)
  const fissure = ease(1-5*abs(noise(.39*x+.09*y,.47*z+.13*y)))
  const stone = max(7,(35 + 17*bedding + 15*streak + 13*noise(1.2*x,.8*z)) * sun*(1-.52*fissure))
  const grass = [24+10*patch,39+13*patch,9+3*patch]
  const shore = [88,79,60], rock=[1.08,1,.94], ice=[242,247,255]
  const color = grass.map((v,c)=>mix(mix(mix(v*sun,shore[c]*sun,wet),stone*rock[c],bare),ice[c],snow))
  return {position:[x,y,z],normal,tangent,uv,color:[...color,255]}
}

export function indices() {
  const result=new Uint32Array((xs.length-1)*(zs.length-1)*6)
  let cursor=0
  for (let j=0;j<zs.length-1;j+=tileCells) for(let i=0;i<stride-1;i+=tileCells) {
    for(let v=j;v<j+tileCells;v++) for(let u=i;u<i+tileCells;u++) {
      const a=v*stride+u,c=a+stride
      result.set([a,c,a+1,a+1,c,c+1],cursor)
      cursor+=6
    }
  }
  return result
}

export function bake(seed) {
  const surface=grid(seed)
  const positions=new Float32Array(count*3), normals=new Float32Array(count*3)
  const tangents=new Float32Array(count*4), uvs=new Float32Array(count*2)
  const colors=new Uint8ClampedArray(count*4)
  let low=Infinity, high=-Infinity
  for(let j=0;j<zs.length;j++) for(let i=0;i<stride;i++) {
    const k=j*stride+i
    const {position,normal,tangent,uv,color}=attributes(surface,i,j)
    positions.set(position,3*k)
    normals.set(normal,3*k)
    tangents.set(tangent,4*k)
    uvs.set(uv,2*k)
    colors.set(color,4*k)
    low=min(low,position[1])
    high=max(high,position[1])
  }

  const bufferViews=[], accessors=[], blocks=[]
  let offset=0
  function view(bytes) {
    const data=Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength)
    const pad=-data.length & 3
    const entry={buffer:0,byteLength:data.length,byteOffset:offset}
    blocks.push(data,Buffer.alloc(pad))
    offset+=data.length+pad
    return bufferViews.push(entry)-1
  }
  function entry(bytes,size,componentType=5126,props={}) {
    return accessors.push({bufferView:view(bytes),componentType,count:bytes.length/size,
      type:size===1?'SCALAR':'VEC'+size,...props})-1
  }
  const attributes0={
    POSITION:entry(positions,3,5126,{min:[xs[0],low,zs[0]],max:[xs.at(-1),high,zs.at(-1)]}),
    NORMAL:entry(normals,3),TANGENT:entry(tangents,4),TEXCOORD_0:entry(uvs,2),
    COLOR_0:entry(colors,4,5121,{normalized:true}),
  }
  const tris=indices()
  const primitive={attributes:attributes0,indices:entry(tris,1,5125),material:0}
  const images=maps(512).map(data=>({mimeType:'image/png',bufferView:view(data)}))
  const material={name:'Alpine rock and turf',pbrMetallicRoughness:{
    baseColorTexture:{index:0},metallicFactor:0,roughnessFactor:.86},normalTexture:{index:1,scale:.39}}
  return function pack(chunk) {
    const doc={
      asset:{version:'2.0',generator:'Luma · Dağ Vadisi',extras:{seed}},
      scene:0,scenes:[{nodes:[0,1]}],extensionsUsed:['LUMA_terrain'],
      nodes:[{mesh:0,name:'Valley',extensions:{LUMA_terrain:{trianglesPerTile:chunk}}},
        {name:'LumaLake',translation:[0,0,-22],scale:[lake[0],1,lake[1]]}],
      meshes:[{primitives:[primitive]}],materials:[material],textures:[{source:0},{source:1}],images,
      accessors,bufferViews,buffers:[{byteLength:offset}],
    }
    const json=Buffer.from(JSON.stringify(doc))
    const text=Buffer.concat([json,Buffer.alloc(-json.length & 3,32)])
    return Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+text.length+offset),
      u32(text.length),Buffer.from('JSON'),text,u32(offset),Buffer.from('BIN\0'),...blocks])
  }
}

if(process.argv[1]===fileURLToPath(import.meta.url)) {
  const start=performance.now()
  const pack=bake(valleySeed)
  const tiled=pack(tileTriangles)
  const build=performance.now()-start
  const triangles=(xs.length-1)*(zs.length-1)*2
  mkdirSync('.tools/valley',{recursive:true})
  writeFileSync('.tools/valley/single.glb',pack(triangles))
  writeFileSync('assets/nature/valley.glb',tiled)
  console.log('seed',valleySeed,'vertices',count,'triangles',triangles,'tiles',triangles/tileTriangles,
    'bytes',tiled.length,'build_ms',build.toFixed(2))
}
