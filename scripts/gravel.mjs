// Wash lines around the alpine lake. All pebbles share a single draw and
// opaque material. The renderer adds the specular wet rim at water level.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { ease, field, sample, valleySeed, xs, zs } from '../game/valley-field.ts'
import { gridSurface } from './ground-check.mjs'
import { coloredMesh, rgbPng } from './land-image.mjs'

const {sin,cos,atan2,hypot,min,max,abs,PI,fround} = Math
const {height,noise} = field(valleySeed)
const ground = (x,z) => sample(height,x,z)
const check = process.argv.includes('--check')
const surface = check ? gridSurface('valley',xs,zs) : ground
let state = valleySeed ^ 0xded0
const rand = () => (state=(Math.imul(state,1664525)+1013904223)>>>0)/4294967296
const signed = () => 2*rand()-1
const stones = []

function slope(x,z,d) {
  return [(ground(x+d,z)-ground(x-d,z))/(2*d),(ground(x,z+d)-ground(x,z-d))/(2*d)]
}

// Break the deposits into irregular pockets along the local contour.
// Leave the steep shelves and most of the deeper sand exposed.
function bank(left,right,back,front,count) {
  const end = stones.length+count
  for (let attempt=0; stones.length<end; attempt++) {
    assert(attempt<5000,'Not enough usable shoreline')
    const u=left+rand()*(right-left), v=back+rand()*(front-back), h=ground(u,v)
    if (h<-.25 || h>.34 || noise(.8*u,.63*v)<-.49) continue
    const [gx,gz]=slope(u,v,.24)
    const angle=atan2(-gx,gz)+.48*signed(), c=cos(angle), s=sin(angle)
    const spread=.16+.69*rand(), samples=3+rand()*36
    for (let k=0;k<samples && stones.length<end;k++) {
      const along=spread*signed(), across=spread*(.15+.56*rand())*signed()
      const x=u+c*along-s*across, z=v+s*along+c*across, y=ground(x,z)
      if (rand() > ease((y+.29)/.25)*ease((.38-y)/.23)) continue
      const r=.012+.102*rand()**2.45
      const [dx,dz]=slope(x,z,r)
      if (hypot(dx,dz)>.48 || stones.some(p=>(p.x-x)**2+(p.z-z)**2 < (1.09*(r+p.r))**2)) continue
      stones.push({x,y,z,r,dx,dz})
    }
  }
}

bank(2.2,8.1,16,19,355)
bank(8,13.8,8,16,545)
bank(-7,7,16,20.4,185)
bank(10,16,-7,8,150)
bank(-19,-5,-7,16,145)

// A single mineral sample, roughly half a metre across. Bend the fine
// mineral seams through cooler bands, then add dark and pale inclusions.
function minerals(n) {
  const pixels=new Uint8ClampedArray(n*n*3)
  for(let j=0;j<n;j++) for(let i=0;i<n;i++) {
    const u=i/n, v=j/n
    const warp=.043*noise(9*u,8*v)+.008*noise(37*u,41*v)+.002*noise(87*u,96*v)
    const x=u+.38*v+warp, z=v-.16*u+.34*warp
    const band=noise(11*x,5*z)+.52*noise(26*x,11*z)
    const grain=noise(71*x,50*z)+.78*noise(121*u,144*v)+.49*noise(272*u,248*v)
    const vein=ease(1-14*abs(noise(7*x,4*z)+.31*band))
    const dark=ease((-grain-.61)*2.5)
    const pale=ease((grain-.54)*2)
    const shade=221+14*band+18*grain+12*noise(i,j)+vein*40+pale*21-dark*49
    const iron=7*noise(22*x,13*z)+5*band
    const k=(j*n+i)*3
    pixels[k]=shade+iron; pixels[k+1]=shade; pixels[k+2]=shade-iron
  }
  return rgbPng(n,pixels)
}

const positions=[], normals=[], colors=[], indices=[], uvs=[]
let cover=Infinity, exposure=Infinity, submerged=0, crossing=0
for (const {x,y,z,r,dx,dz} of stones) {
  const [rings,sides]=r<.038 ? [3,6] : r<.075 ? [3,8] : [4,10]
  const angle=PI*rand(), c=cos(angle), s=sin(angle)
  const ry=r*(.32+.37*rand()), rz=r*(.56+.43*rand()), sink=.1+.28*rand()
  const phase=2*PI*rand(), tint=signed(), tone=16+114*rand()**2
  const thickness=max(.5*r,ry)
  const room=.46-1.78*(.71*r+1.94*thickness)
  const tx=.5+room*sin(x*89+z*23), tz=.5+room*cos(z*97+x*17)
  const base=positions.length/3, start=indices.length, gaps=[]
  let low=Infinity, high=-Infinity, crest=-Infinity, bottom=Infinity
  // Closed staggered rings with a smooth ellipsoid normal. Shear in the
  // local slope direction and transform the normals by its inverse transpose.
  for (let j=0;j<=rings+1;j++) {
    const b=PI*(j/(rings+1)-.5), v=sin(b)
    const width=j===0 || j===rings+1 ? 1 : sides
    for (let i=0;i<width;i++) {
      const a=2*PI*(i+.23*j)/sides, u=cos(a)*cos(b), w=sin(a)*cos(b)
      const q=1+.07*sin(3*a+phase)*cos(b)+.045*signed()
      const du=(c*r*u-s*rz*w)*q, dw=(s*r*u+c*rz*w)*q
      const px=fround(x+du), pz=fround(z+dw)
      const py=fround(y+dx*du+dz*dw+ry*(q*v-sink))
      positions.push(px,py,pz)
      // Radial cap projection. Unroll the rounded sides in proportion to
      // thickness. Keep the only UV fold beneath the buried bottom ring.
      const arc=width===1 ? 0 : thickness*(PI/2-b-cos(b))
      uvs.push(tx+1.78*(r*u+arc*cos(a)),tz+1.78*(rz*w+arc*sin(a)))
      const ny=v/ry, nx=c*u/r-s*w/rz-dx*ny, nz=s*u/r+c*w/rz-dz*ny
      const n=hypot(nx,ny,nz)
      normals.push(nx/n,ny/n,nz/n)
      const grain=.91+.09*sin(6*u+2*v+phase)+.045*signed()
      // Restore average linear reflectance after multiplying the sRGB map.
      const light=1.32*tone*grain*(.78+.22*ease((py+.07)/.28))*(.84+.16*v)
      colors.push(light*(1.1+.27*tint),light*(1+.036*tint),light*(.93-.26*tint),255)
      const gap=py-surface(px,pz)
      gaps.push(gap)
      low=min(low,gap); high=max(high,gap)
      crest=max(crest,py); bottom=min(bottom,py)
    }
  }
  for (let i=0;i<sides;i++) {
    let a=base+1+i, b=base+1+(i+1)%sides
    indices.push(base,a,b)
    for (let k=1;k<rings;k++) {
      indices.push(a,a+sides,b, b,a+sides,b+sides)
      a+=sides; b+=sides
    }
    indices.push(a,base+1+rings*sides,b)
  }
  // Require an indexed edge with opposite signs on the actual float32
  // surface. In --check mode the heights come from the shipped valley GLB.
  let contact=false
  for (let k=start;k<indices.length && !contact;k+=3) {
    const a=gaps[indices[k]-base], b=gaps[indices[k+1]-base], d=gaps[indices[k+2]-base]
    contact=min(a,b,d)<0 && max(a,b,d)>0
  }
  assert(contact && low<-.001 && high>.001, 'Missing ground intersection')
  cover=min(cover,-low); exposure=min(exposure,high)
  if (crest<0) submerged++
  else if (bottom<0) crossing++
}

assert(uvs.every(t=>t>0 && t<1))
const material={name:'Alpine shingle',pbrMetallicRoughness:{metallicFactor:0,roughnessFactor:.78}}
const glb=coloredMesh('Shore pebbles',[{positions,normals,colors,indices,material,uvs,image:minerals(512)}])
const file=new URL('../assets/nature/gravel.glb',import.meta.url)
if (check) {
  assert(glb.equals(readFileSync(file)), 'Run node scripts/gravel.mjs')
} else writeFileSync(file,glb)
console.log('pebbles',stones.length,'triangles',indices.length/3,'vertices',positions.length/3,'bytes',glb.length,
  'submerged',submerged,'waterline',crossing,'above',stones.length-crossing-submerged,
  'min_embed_m',cover.toFixed(6),'min_exposure_m',exposure.toFixed(6))
