// Run with Node 25 from the project root. Reuse the CC0 Forest Ground 04
// PBR maps in floor.glb. Geometry, vertex tints and gravel are original.
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { terrain, groundAt, gridX as X, gridZ as Z, center, radius, level, rocks, stoneY, ease, noise, bank } from '../game/river.ts'
const divide = 0

const { sin, cos, hypot, min, max, PI } = Math
const clamp = t => min(1, max(0,t))
const unit = v => v.map(x => x/hypot(...v))
const source = readFileSync('assets/nature/floor.glb')
const end = 20 + source.readUInt32LE(12)
const original = JSON.parse(source.toString('utf8', 20, end))
const maps = original.bufferViews.slice(0,3)
// The mountain material is tinted directly with linear vertex colors.
original.materials.push({name: 'Granite and snow', pbrMetallicRoughness: {
  metallicFactor: 0, roughnessFactor: .86,
}})
const mesh = {primitives: []}
const doc = {
  asset: {version: '2.0', generator: 'Luma river valley'},
  extensionsUsed:['LUMA_river'], scene: 0, scenes: [{nodes: [0,1]}],
  nodes: [
    {mesh: 0, name: 'River bank'},
    {mesh: 1, name: 'LumaRiver', extensions: {LUMA_river:{rise:3.6,run:36}}},
  ],
  meshes: [mesh], images: original.images, textures: original.textures,
  materials: original.materials, buffers: [], bufferViews: maps, accessors: [],
}
let offset = original.bufferViews[3].byteOffset
const blocks = [source.subarray(end+8, end+8+offset)]

function accessor(array, type, count, componentType) {
  const block = Buffer.from(array.buffer)
  const view = {buffer: 0, byteOffset: offset, byteLength: block.length}
  const padding = -block.length & 3
  blocks.push(block, Buffer.alloc(padding))
  offset += block.length + padding
  const item = {bufferView: doc.bufferViews.push(view)-1, count, componentType, type}
  if (componentType === 5121) item.normalized = true
  return doc.accessors.push(item)-1
}

function primitive({positions, normals, colors, texcoords, indices}, material = 0) {
  const count = positions.length/3
  if (count > 65535 || indices.some(i => i < 0 || i >= count)) throw new Error('Index overflow')
  if (!positions.every(Number.isFinite) || !normals.every(Number.isFinite)) {
    throw new Error('Invalid terrain coordinates')
  }
  const p = new Float32Array(positions)
  const item = {
    POSITION: accessor(p, 'VEC3', count, 5126),
    NORMAL: accessor(new Float32Array(normals), 'VEC3', count, 5126),
    TEXCOORD_0: accessor(new Float32Array(texcoords), 'VEC2', count, 5126),
    COLOR_0: accessor(new Uint8ClampedArray(colors), 'VEC4', count, 5121),
  }
  const bounds = doc.accessors[item.POSITION]
  bounds.min = [Infinity, Infinity, Infinity]
  bounds.max = [-Infinity,-Infinity,-Infinity]
  p.forEach((x,i) => {
    bounds.min[i%3] = min(x, bounds.min[i%3])
    bounds.max[i%3] = max(x, bounds.max[i%3])
  })
  doc.meshes.at(-1).primitives.push({
    attributes: item,
    indices: accessor(new Uint16Array(indices), 'SCALAR', indices.length, 5123),
    material,
  })
}

// Preserve the same vertices on the shared edge. Spread the dense
// central grid over the skyline and concentrate rows on the ridges.
const mountainZ = Array.from({length: 145}, (_, i) => i < 14 ? -235 + 30*i/14
  : i < 49 ? -205 + (i-14) : i < 63 ? -170 + 30*(i-49)/14
  : -140 + (Z[divide]+140)*(i-63)/81)
const mountainX = axis => {
  const t = axis * 2/(X.length-1) - 1
  return 68*t + 50*t**3 + 92*t**13
}
// Trim isolated needles on exposed ridges. Preserve the valleys and
// secondary outcrops, and leave the edge shared with the forest untouched.
function crest(x,z) {
  const h = terrain(x,z)
  if (h < 16 || z >= Z[divide]-1) return h
  const nearby = .25*(terrain(x-1.25,z)+terrain(x+1.25,z)
    + terrain(x,z-1.1)+terrain(x,z+1.1))
  return h - .76*clamp((h-16)/4)*max(0,h-nearby-.2)
}
function generateTerrain(mountains) {
  const positions = [], normals = [], colors = [], texcoords = [], indices = []
  const rows = mountains ? mountainZ : Z.slice(divide)
  const height = mountains ? crest : terrain
  for (const [j,z] of rows.entries()) {
    const blend = clamp((Z[divide]-z)/9)
    for (const [i,originalX] of X.entries()) {
      const x = originalX + blend*(mountainX(i)-originalX)
      const y = height(x,z)
      const e = mountains ? .28 : .4*min(3, (X[i+1] ?? x+3)-x, (rows[j+1] ?? z+3)-z)
      const normal = unit([height(x-e,z)-height(x+e,z), 2*e,
        height(x,z-e)-height(x,z+e)])
      positions.push(x,y,z)
      normals.push(...normal)
      texcoords.push(.42*x + .07*cos(.76*z), .42*z + .083*sin(1.1*x))

      // Olive ground on the wooded slopes, cooler exposed stone on the peaks.
      const h = y - level(z)
      const rock = clamp((h - 9) / 12 + (1 - normal[1]) * 1.4)
      const moss = clamp((h + .12) * 1.15) * (1-rock)
      const tint = .9 + .08*cos(.62*z-.75*x) + .07*cos(1.31*z+.28*x)
      if (mountains) {
        const slope = normal[1]
        const snow = clamp((y - 28 + 2*cos(.81*x + z))/9) * clamp((slope-.43)*2.3)
        const granite = (17 + 33*slope) * tint
        colors.push(granite + 146*snow, .91*granite + 158*snow, .85*granite + 169*snow, 255)
      } else {
        colors.push((255-117*moss-115*rock)*tint, (255-42*moss-79*rock)*tint,
          (250-144*moss+4*rock)*tint, 255)
      }
      if (i && j) {
        const d = j * X.length + i, c = d-1, b = d-X.length, a = b-1
        indices.push(a,c,b, b,c,d)
      }
    }
  }
  primitive({positions,normals,colors,texcoords,indices}, mountains ? 1 : 0)
}

// Irregular low, round pebbles in the shallows. The buried half closes
// each shell. Normals follow the ellipsoid, not the polygon edges.
function generateGravel() {
  const positions = [], normals = [], colors = [], texcoords = [], indices = []
  let seed = 709
  const random = () => (seed = (Math.imul(seed,1664525)+1013904223) >>> 0) / 4294967296
  const pick = () => random()*2 - 1
  const sides = 8
  for (let k=0; k<1024; k++) {
    const z = -5 + pick()*11, x = center(z) + pick()*(radius(z)+.35)
    const y = groundAt(x,z)
    if (y-level(z) > .26) continue
    const scale = .02 + .143*random()**3
    const a = 2*PI*random(), c = cos(a), s = sin(a)
    const sx = scale, sy = (.24 + .49*random()) * scale, sz = (.55 + .42*random()) * scale
    const offset = positions.length/3
    const tone = .44 + .56*random()
    const hue = pick()
    for (let row=0; row<=5; row++) {
      const b = (row/5 - .5)*PI
      const width = (row===0 || row===5) ? 1 : sides
      for (let i=0; i<width; i++) {
        const angle = ((i + .19*row)/sides)*2*PI
        const u = cos(angle)*cos(b), v = sin(b), w = sin(angle)*cos(b)
        const irregular = 1 + .085*pick()
        const dx = sx*u*irregular, dz = sz*w*irregular
        positions.push(x + c*dx - s*dz, y + sy*(v*irregular-.04), z + s*dx + c*dz)
        normals.push(...unit([c*u/sx-s*w/sz, v/sy, s*u/sx+c*w/sz]))
        texcoords.push(x + .42*u, z + .42*w)
        colors.push((190+59*hue)*tone, 217*tone, (198-54*hue)*tone, 255)
      }
    }
    for (let i=0; i<sides; i++) {
      let a = offset + 1 + i, b = offset + 1 + (i+1)%sides
      indices.push(offset, a,b)
      for (let r=0; r<3; r++) {
        indices.push(a,a+sides,b, b,a+sides,b+sides)
        a += sides
        b += sides
      }
      indices.push(a, offset+1+4*sides, b)
    }
  }
  primitive({positions,normals,colors,texcoords,indices})
}

// A Cartesian 12.5 cm field provides uniform distances round a bend.
// The final grid follows the channel and only stores the active ribbon.
const N=8, W=20*N+1, H=72*N+1
const Xat=i=>i/N-10, Zat=j=>j/N-48
const field=()=>new Float32Array(W*H)
const solid = new Uint8Array(W*H)

// Rasterize the actual stone.glb triangles that emerge from the water.
// Respect both the original node transform and the scene's outer yaw.
function markRocks() {
  const file=readFileSync('assets/nature/stone.glb')
  const offset=20+file.readUInt32LE(12)
  const model=JSON.parse(file.toString('utf8',20,offset))
  function read(id) {
    const a=model.accessors[id], view=model.bufferViews[a.bufferView]
    const p=file.byteOffset+offset+8+(view.byteOffset??0)+(a.byteOffset??0)
    assert(!view.byteStride)
    if(a.componentType===5126) return new Float32Array(file.buffer,p,3*a.count)
    assert(a.componentType===5123)
    return new Uint16Array(file.buffer,p,a.count)
  }
  rocks.forEach(([x,z,s,yaw],k)=>{
    const y=stoneY(z,s)
    const c=cos(yaw)*s, t=sin(yaw)*s
    for(const node of model.nodes) {
      const primitive=model.meshes[node.mesh].primitives[0]
      const pts=read(primitive.attributes.POSITION)
      const indices=read(primitive.indices)
      const [px,py,pz]=node.translation
      const [sx,sy,sz]=node.scale
      const angle=2*Math.atan2(node.rotation[1],node.rotation[3])
      const v=[]
      for(let i=0;i<pts.length;i+=3) {
        const a=px+cos(angle)*sx*pts[i]+sin(angle)*sz*pts[i+2]
        const b=pz-sin(angle)*sx*pts[i]+cos(angle)*sz*pts[i+2]
        const u=x+c*a+t*b, w=z-t*a+c*b
        v.push([(u+10)*N,(w+48)*N,y+s*(py+sy*pts[i+1])])
      }
      for(let n=0;n<indices.length;n+=3) {
        const [a,b,h]=v[indices[n]], [d,e,g]=v[indices[n+1]], [l,m,f]=v[indices[n+2]]
        const det=(d-a)*(m-b)-(l-a)*(e-b)
        if(Math.abs(det)<1e-9) continue
        for(let j=Math.ceil(min(b,e,m)); j<=max(b,e,m); j++) {
          for(let i=Math.ceil(min(a,d,l)); i<=max(a,d,l); i++) {
            const r=((i-a)*(m-b)-(j-b)*(l-a))/det
            const q=((j-b)*(d-a)-(i-a)*(e-b))/det
            if(r>=0 && q>=0 && q+r<=1 && (1-q-r)*h+r*g+q*f>=level(Zat(j))) {
              solid[j*W+i]=k+1
            }
          }
        }
      }
    }
    assert(solid.includes(k+1),'Submerged boulder '+k)
  })
}

// Solve a steady stream function. Fix its value on every solid boundary.
// The perpendicular gradient gives a tangent velocity on either side of
// each boulder. This is an offline approximation with no runtime fluid grid.
function flowField() {
  markRocks()
  const psi=field(), wet=new Uint8Array(W*H), open=[]
  const boundary=rocks.map(([x,z,s])=>{
    const u=(x-center(z))/radius(z)
    return .5+.5*(bank(x,z)>-.89*s ? Math.sign(u) : u)
  })
  for(let j=0;j<H;j++) for(let i=0;i<W;i++){
    const x=Xat(i),z=Zat(j),k=j*W+i
    const u=(x-center(z))/radius(z)
    if(bank(x,z)>0) psi[k]=u<0?0:1
    else if(solid[k]) psi[k]=boundary[solid[k]-1]
    else {
      psi[k]=clamp(.5+.5*u)
      if(j && j<H-1) { wet[k]=1;open.push(k) }
    }
  }
  for(let pass=0;pass<200;pass++) {
    for(let i=0;i<open.length;i++){
      const k=open[i]
      const mean=.25*(psi[k-1]+psi[k+1]+psi[k-W]+psi[k+W])
      psi[k]+=1.82*(mean-psi[k])
    }
  }
  const vx=field(),vz=field(),froth=field(),chop=field()
  for(const k of open){
    const z=Zat(Math.floor(k/W)),x=Xat(k%W)
    const slope=ease(-z/10)*ease((z+42)/10)
    const q=1.72+9.2*slope
    const a=(psi[k-W]-psi[k+W])*N*q*.5
    const b=(psi[k+1]-psi[k-1])*N*q*.5
    const clip=min(1,(.58+1.92*slope)/max(.0001,hypot(a,b)))
    const u=vx[k]=a*clip, v=vz[k]=b*clip
    const fast=clamp(hypot(u,v)/2.2)
    let contact=0
    for(let dj=-2;dj<=2;dj++) for(let di=-2;di<=2;di++){
      if(solid[k+dj*W+di]) contact=max(contact,1.48-.48*hypot(di,dj))
    }
    const eddy=.5+.5*noise(x*2.13,z*1.37)
    chop[k]=clamp(.05+fast*.72+contact*.7+eddy*.17*slope)
    froth[k]=clamp(contact*(.28+.77*fast)+.62*ease((fast-.68)*3.1)*eddy)
  }
  // Transport foam sources a short distance downstream, with decay.
  for(let pass=0;pass<22;pass++){
    for(let n=open.length-1;n>=0;n--){
      const k=open[n],u=vx[k],v=vz[k],len=hypot(u,v)
      if(len<.05)continue
      const a=Math.abs(u/len),b=Math.abs(v/len)
      const i=k-Math.sign(u),j=k-W*Math.sign(v)
      const carried=(1-b)*((1-a)*froth[k]+a*froth[i])+b*((1-a)*froth[j]+a*froth[j+i-k])
      froth[k]=max(froth[k], carried*(.85+.11*clamp(len/2)))
    }
  }
  return {vx,vz,froth,chop,wet}
}

function generateSurface() {
  const {vx,vz,froth,chop,wet}=flowField()
  const positions=[],normals=[],colors=[],texcoords=[],indices=[]
  const cols=109
  assert(cols*H<=65535)
  let calm=0, calmCount=0, against=0, forward=0, shore=0, water=0
  let still=0,swift=0,turned=0,covered=0,spray=0,peaks=0
  for(let j=0;j<H;j++){
    const z=Zat(j), y=level(z)
    for(let i=0;i<cols;i++){
      const x=center(z)+(2*i/(cols-1)-1)*(radius(z)+1.2)
      const gx=(x+10)*N,l=Math.floor(gx),r=gx-l,k=j*W+l
      const sample=a=>(1-r)*a[k]+r*a[k+1]
      const near=j*W+Math.round(gx)
      const u=solid[near]?0:sample(vx),v=solid[near]?0:sample(vz)
      const speed=hypot(u,v)
      const edge=1-ease(-bank(x,z)/.72)
      assert(Math.abs(x)<10 && speed<=2.501)
      for(const signal of [edge, sample(froth), sample(chop)]) assert(signal>=0 && signal<=1)
      assert(Number.isFinite(y) && y>=0 && y<=3.6)
      if(z>=0) assert(y===0)
      if(z<=-36) assert(y===3.6)
      if(solid[near]) {assert(speed===0);covered++}
      else if(wet[near]){
        if(edge>.9) shore++
        if(edge===0) water++
        if(v<-.1) against++
        if(v>.1) forward++
        if(z>0 && z<18 && speed>.02){ calm+=speed; calmCount++ }
        if(z>0 && speed>.1 && speed<.48)still++
        if(z<0 && speed>1 && v>0)swift++
        if(Math.abs(u)>.28 && sample(froth)>.3)turned++
        if(sample(froth)>.4)spray++
        if(sample(chop)>.5)peaks++
      }
      if(!i || i===cols-1 || !j || j===H-1) {
        assert(groundAt(x,z)>y,'Ribbon edge exposed at '+x+','+z)
      }
      positions.push(x,y,z)
      normals.push(0,1,0)
      texcoords.push(u,v)
      colors.push(255*sample(froth),255*sample(chop),255*edge,255)
      if(i && j) {
        const d=j*cols+i,b=d-cols
        indices.push(b-1,d-1,b, b,d-1,d)
      }
    }
  }
  assert(still>2000 && swift>2500 && turned>100 && spray>100 && peaks>800 && covered>200)
  assert(shore>500 && water>10000 && forward>20*against)
  const calmSpeed=calm/calmCount
  assert(calmSpeed>.17 && calmSpeed<.35)
  doc.meshes.push({primitives:[]})
  original.materials.push({name:'River current',pbrMetallicRoughness:{metallicFactor:0,roughnessFactor:.15}})
  primitive({positions,normals,colors,texcoords,indices},2)
  console.log({still,swift,turned,covered,spray,peaks,shore,water,forward,against,calmSpeed})
}


generateTerrain(false)
generateTerrain(true)
generateGravel()
generateSurface()
doc.buffers.push({byteLength: offset})
const json = Buffer.from(JSON.stringify(doc))
const text = Buffer.concat([json, Buffer.alloc(-json.length & 3, 32)])
const u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b }
const file = Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+text.length+offset),
  u32(text.length),Buffer.from('JSON'),text,u32(offset),Buffer.from('BIN\0'), ...blocks])
const target = 'assets/nature/riverbed.glb'
if (process.argv.includes('--check')) {
  assert(file.equals(readFileSync(target)), 'Stale river bed or flow. Run node scripts/river-land.mjs')
  console.log('riverbed.glb matches the terrain and flow bake, bytes',file.length)
} else {
  writeFileSync(target, file)
}
