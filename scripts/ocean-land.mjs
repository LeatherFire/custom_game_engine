// Run with Node 25 from the project root. All shapes and linear vertex
// colours come from this field. The empty node selects Luma's open water.
import {writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {noise, ease} from '../game/sea.ts'

const {abs, min, max, cos, sin, hypot} = Math
const unit = ([x,y,z]) => {
  const d = hypot(x,y,z)
  assert(d>0)
  return [x/d,y/d,z/d]
}

// Local X follows the outcrop, Y is elevation, Z crosses the arch.
// Tilted lava beds and near-vertical joints erode at different rates.
const bedding = (x,y,z) => y + .18*x + .09*z + .36*noise(.22*x,.24*z)
function field(x,y,z) {
  const layer = bedding(x,y,z)
  const dx = x-.102*y
  const joint = abs(noise(.64*dx,.59*z))
  const strata = noise(layer*1.43, .12*dx+.08*z)
  const ledge = noise(dx*.36,z*.34)
  const rough = .97*noise(.19*dx + .085*y,.26*z - .15*y)
    + .7*ledge + .49*joint + .18*strata + .26*noise(dx+.25*z,z*.8-.83*y)
  const u = dx + .74*noise(.32*z,.17*y) + .52*noise(.55*z,.53*y-.21*x)
  const v = z-.065*y + .65*noise(.14*x,.22*y)
  // Intersect bevelled columns. The foot flares below the wave notch.
  function stack(cx,cz,rx,rz,top,tilt = 0) {
    const a = abs(u-cx), b = abs(v-cz)
    const side = max(a-rx, b-rz, .78*a+.63*b-.86*rx-.38*rz)
    return max(side + max(0,y)*.094 - .95*ease((2.7-y)*.40), y-top-tilt*(u-cx))
  }
  const cliffs = min(
    stack(-14.4, 0, 5.9,5.7,17.4,.36),
    stack(-12.6,-.8,3.6,3.3,20.4,-.34),
    stack(-17.5,2.9,2.8,3.5,17.2,.84),
    stack(-20.4,-1.2,2.8,4.4,10.7,1.2),
    stack(-6.8, -.5,11.8,4.9,14.8,-.27),
    stack(2.8, -.2, 5.4,4.6,12.9,-.58),
    stack(5.7, 1.6, 2.6,3.3,7.5,-.83),
    stack(8.1, -.7, 1.9,2.4,3.6,-.27))
  const hole = max(abs(.95*(u+5.5)+.08*v)-6.18,
    hypot(u+5.65-.09*v, .64*(y-1.35)-.11*u)-6.85)
  const spires = min(
    stack(-24.6, 3.4,1.2,2.1,3.8,.63),
    stack(-28.1, .2,1.55,1.9,1.3,.68),
    stack(14.6,-7.6,2.7,3.2,12.1,.95),
    stack(17.7,-8.3,1.5,2.4,6.9,-.19),
    stack(21.1,-5.1,1.2,1.8,2.1,-.38),
    stack(24.6,-7.6,1.6,2.2,1.5,.65))
  return max(-4.8-y,min(max(cliffs,-hole),spires)-rough)
}

function colour(x,y,z,up) {
  const layer = bedding(x,y,z)
  const dry = ease((y-.85+.34*noise(.67*x,z*.73))/.92)
  const rust = noise(.23*layer,.36*z+.23*x)
  const cap = ease((up-.56)*3)*ease((y-4)*.3)
  const band = .82+.26*noise(layer*1.43,.12*x+.08*z)+.14*noise(1.95*x,.8*y+z)
  const value = 255*(.39+.61*dry)*band*(.93+.28*up)
  return [value*(.106+.042*rust+.105*cap),
    value*(.102+.022*rust+.067*cap), value*(.106+.013*cap), 255]
}

// Surface nets. Use one vertex per crossed cell, shared by the quads
// around sign-changing edges. A half-metre step is about 3 px at 1080p.
const step=.5, nx=133, ny=63, nz=63
const stride=[1,nx,nx*ny]
const volume = new Float32Array(nx*ny*nz)
const cells = new Int32Array(volume.length).fill(-1)
const coords = (i,j,k) => [i*step-33,j*step-6,k*step-16]
for (let k=0; k<nz; k++) for (let j=0; j<ny; j++) for (let i=0; i<nx; i++) {
  const value = field(...coords(i,j,k))
  if (!i || !j || !k || i===nx-1 || j===ny-1 || k===nz-1) assert(value>0)
  volume[i+j*nx+k*nx*ny]=value
}
// A checkerboard face would put four quads on the same edge. Erode
// the shallower solid corner. Only occupied samples can change, so
// each pass removes at least one corner until the ambiguity is gone.
let changed
do {
  changed=false
  for (let k=0;k<nz-1;k++) for (let j=0;j<ny-1;j++) for (let i=0;i<nx-1;i++) {
    const a=i+j*nx+k*nx*ny
    for (let axis=0;axis<3;axis++) {
      const b=a+stride[axis], c=a+stride[(axis+1)%3], d=b+c-a
      const solid=volume[a]<0
      if ((volume[b]<0)===solid || (volume[c]<0)===solid || (volume[d]<0)!==solid) continue
      const u=solid?a:b, v=solid?d:c
      volume[volume[u]>volume[v]?u:v]=.03
      changed=true
    }
  }
} while (changed)

// Retain only stone connected to the submerged base. Removing a joint
// can leave a few isolated rock samples suspended above the stacks.
const connected=new Uint8Array(volume.length)
const queue=[]
for (let i=0; i<volume.length; i++) {
  if (volume[i]<0 && Math.floor(i/nx)%ny===4) {
    connected[i]=1
    queue.push(i)
  }
}
for (const i of queue) for (const offset of stride) for (const j of [i-offset,i+offset]) {
  if (volume[j]<0 && !connected[j]) {
    connected[j]=1
    queue.push(j)
  }
}
for (let i=0; i<volume.length; i++) if (volume[i]<0 && !connected[i]) volume[i]=.03

const positions=[], normals=[], colours=[], indices=[]
const yaw=.472, c=cos(yaw), s=sin(yaw)
const rotate = (x,y,z) => [c*x+s*z,y,c*z-s*x]
const corners=Array.from({length:8},(_,i)=>[i&1,(i>>1)&1,i>>2])
const offsets=corners.map(([x,y,z])=>x+y*nx+z*nx*ny)
for (let k=0; k<nz-1; k++) for (let j=0; j<ny-1; j++) for (let i=0; i<nx-1; i++) {
  const base=i+j*nx+k*nx*ny
  const inside=volume[base]<0
  if (offsets.every(d=>(volume[base+d]<0)===inside)) continue
  const p=[0,0,0], grad=[0,0,0]
  let hits=0
  for (let v=0;v<8;v++) {
    const index=base+offsets[v], a=volume[index]
    for (let axis=0;axis<3;axis++) {
      if (corners[v][axis]) continue
      const b=volume[index+stride[axis]]
      grad[axis]+=b-a
      if ((a<0)===(b<0)) continue
      for (let n=0;n<3;n++) p[n]+=corners[v][n]
      p[axis]+=a/(a-b)
      hits++
    }
  }
  const [x,y,z]=coords(i,j,k).map((v,n)=>v+step*(.035+.93*p[n]/hits))
  const [wx,wy,wz]=rotate(x,y,z)
  const normal=unit(grad)
  const id=positions.length/3
  cells[base]=id
  positions.push(wx-70,wy,wz-127)
  normals.push(...rotate(...normal))
  colours.push(...colour(x,y,z,normal[1]))
  for (let a=0;a<3;a++) {
    if ((volume[base+stride[a]]<0)===inside) continue
    const b=stride[(a+1)%3], d=stride[(a+2)%3]
    const m=cells[base-b], n=cells[base-b-d], o=cells[base-d]
    assert(m>=0 && n>=0 && o>=0)
    if (inside) indices.push(id,m,n, id,n,o)
    else indices.push(id,o,n, id,n,m)
  }
}

const doc={
  asset:{version:'2.0',generator:'Luma • Basalt arch'},
  scene:0, scenes:[{nodes:[0,1]}], extensionsUsed:['LUMA_ocean'],
  nodes:[{mesh:0,name:'Basalt arch and stacks'},{name:'LumaOcean',extensions:{LUMA_ocean:{}}}],
  meshes:[{primitives:[]}],
  materials:[{name:'Weathered basalt',pbrMetallicRoughness:{roughnessFactor:.78,metallicFactor:0}}],
  buffers:[], bufferViews:[], accessors:[],
}
const bytes=[]
let length=0
function accessor(array, type, components, componentType=5126) {
  assert(array.every(Number.isFinite) && array.length%components===0)
  const data=Buffer.from(array.buffer)
  const bufferView=doc.bufferViews.push({buffer:0,byteOffset:length,byteLength:data.length})-1
  bytes.push(data)
  length+=data.length
  assert(length%4===0)
  const item={bufferView,type,componentType,count:array.length/components}
  if (componentType===5121) item.normalized=true
  return doc.accessors.push(item)-1
}
const points=new Float32Array(positions)
const attributes={
  POSITION:accessor(points,'VEC3',3),
  NORMAL:accessor(new Float32Array(normals),'VEC3',3),
  COLOR_0:accessor(new Uint8ClampedArray(colours),'VEC4',4,5121),
}
const lo=[Infinity,Infinity,Infinity], hi=lo.map(v=>-v)
points.forEach((v,i)=>{
  lo[i%3]=min(v,lo[i%3])
  hi[i%3]=max(v,hi[i%3])
})
assert(positions.length===normals.length && colours.length===4*points.length/3)
assert(indices.every(i=>i>=0 && i<points.length/3 && i<65535))
Object.assign(doc.accessors[attributes.POSITION],{min:lo,max:hi})
doc.meshes[0].primitives.push({attributes,material:0,indices:accessor(new Uint16Array(indices),'SCALAR',1,5123)})
doc.buffers.push({byteLength:length})
const u32=n=>{const b=Buffer.alloc(4); b.writeUInt32LE(n); return b}
const json=Buffer.from(JSON.stringify(doc))
const text=Buffer.concat([json,Buffer.alloc(-json.length & 3,32)])
const glb=Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+text.length+length),
  u32(text.length),Buffer.from('JSON'),text,u32(length),Buffer.from('BIN\0'),...bytes])
writeFileSync('assets/nature/ocean.glb',glb)
console.log('LumaOcean', {vertices:points.length/3,triangles:indices.length/3,bytes:glb.length,min:lo,max:hi})
