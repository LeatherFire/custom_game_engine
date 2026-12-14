// Rebuild from the project root with Node 25. Terrain, sand maps and
// beach pebbles are procedural. Only the obstacle bake reads stone.glb.
import { readFileSync, writeFileSync } from 'node:fs'
import { crc32, deflateSync } from 'node:zlib'
import assert from 'node:assert/strict'
import { boulders, terrain, groundAt, gridX as X, gridZ as Z, randomStream, noise, ease } from '../game/sea.ts'

const { sin,cos,hypot,abs,min,max,PI } = Math
const unit = p => {
  const length = hypot(...p)
  return p.map(v=>v/length)
}
const doc = {
  asset: {version:'2.0', generator:'Luma • Aegean cove'},
  scene:0, scenes:[{nodes:[0,1]}], extensionsUsed:['LUMA_sea'],
  nodes:[{mesh:0,name:'Beach and headlands'}, {mesh:1,name:'LumaSea',extensions:{LUMA_sea:{}}}],
  meshes:[{primitives:[]},{primitives:[]}], materials:[], textures:[], images:[],
  accessors:[], bufferViews:[], buffers:[],
}
const bytes = []
let length = 0
function view(data) {
  const pad = -data.length & 3
  const ref = { buffer: 0, byteOffset: length, byteLength: data.length }
  bytes.push(data, Buffer.alloc(pad))
  length += data.length + pad
  return doc.bufferViews.push(ref) - 1
}

function u32(n, big = false) {
  const b = Buffer.alloc(4)
  if (big) b.writeUInt32BE(n)
  else b.writeUInt32LE(n)
  return b
}
function png(n, rgb) {
  const chunk = (id, content) => {
    const payload = Buffer.concat([Buffer.from(id), content])
    return Buffer.concat([u32(content.length, true), payload, u32(crc32(payload), true)])
  }
  const header = Buffer.concat([u32(n,true), u32(n,true), Buffer.from([8,2,0,0,0])])
  const pixels = Buffer.alloc(n*(n*3+1))
  for (let i=0; i<n; ++i) {
    const start = i*(n*3+1)
    pixels[start] = 1 // PNG Sub
    for (let j=0; j<n*3; ++j) {
      const k = i*n*3+j
      pixels[start+j+1] = rgb[k] - (j<3 ? 0 : rgb[k-3])
    }
  }
  const image = Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),
    chunk('IHDR',header), chunk('IDAT',deflateSync(pixels,{level:9})), chunk('IEND',Buffer.alloc(0))])
  const source = doc.images.push({bufferView: view(image), mimeType: 'image/png'})-1
  return {index: doc.textures.push({source})-1}
}

// Periodic ripples with displaced crests over several scales of mineral
// grains. Differentiate the wrapping height samples for tangent normals.
function sandMaps(n) {
  const random = randomStream(342)
  const color = new Uint8ClampedArray(3*n*n)
  const normal = new Uint8ClampedArray(3*n*n)
  const heights = new Float32Array(n*n)
  for (let y=0;y<n;y++) {
    for (let x=0;x<n;x++) {
      const i=y*n+x
      const u=2*PI*x/n, v=2*PI*y/n
      const warp = .6*sin(2*u+v) + .42*sin(u-3*v) + .21*cos(5*u-v)
      const ridge = sin(13*v-3*u+warp*2) + .51*cos(17*v-4*u+warp) + .2*sin(27*v-6*u)
      const quartz = random(0,1)
      const glint = quartz<.017 ? -53 : quartz>.942 ? 22 : 0
      const sand = random(-16,16)+random(-16,16)+glint
      const hue = random(-9,9)
      const value = sand + 3.7*ridge + 4*cos(u+v*3+warp)
      color[3*i]=217+value
      color[3*i+1]=190+.89*value+hue*.51
      color[3*i+2]=153+.82*value+hue
      heights[i]=.27*ridge + sand*.0057 + random(-.099,.099)
    }
  }
  for (let y=0;y<n;y++) {
    for (let x=0;x<n;x++) {
      const i=y*n+x
      const dx=heights[y*n+(x+n-1)%n]-heights[y*n+(x+1)%n]
      const dy=heights[((y+n-1)%n)*n+x]-heights[((y+1)%n)*n+x]
      const d=127.5/hypot(dx,dy,1)
      normal[3*i]=127.5+d*dx
      normal[3*i+1]=127.5+d*dy
      normal[3*i+2]=127.5+d
    }
  }
  doc.materials.push({
    name:'Sunlit sand',
    pbrMetallicRoughness:{baseColorTexture:png(n,color),metallicFactor:0,roughnessFactor:.84},
    normalTexture:{...png(n,normal),scale:.74},
  },{name:'Shells and washed stone',pbrMetallicRoughness:{metallicFactor:0,roughnessFactor:.68}})
}

function accessor(array, type, components, componentType=5126) {
  assert(array.length%components===0 && array.every(Number.isFinite))
  const item = {bufferView:view(Buffer.from(array.buffer)), count:array.length/components,
    componentType,type}
  if (componentType===5121) item.normalized=true
  return doc.accessors.push(item)-1
}
function positions(points) {
  const p = new Float32Array(points)
  const attr = accessor(p,'VEC3',3)
  const lo = [Infinity,Infinity,Infinity], hi=lo.map(x=>-x)
  p.forEach((x,i)=>{
    lo[i%3]=min(x,lo[i%3])
    hi[i%3]=max(x,hi[i%3])
  })
  Object.assign(doc.accessors[attr],{min:lo,max:hi})
  return attr
}
function primitive(material,p,n,uv,rgb,indices) {
  const count=p.length/3
  assert.equal(n.length,3*count)
  assert.equal(uv.length,2*count)
  assert.equal(rgb.length,4*count)
  assert(indices.length%3===0 && indices.every(i=>i>=0 && i<count))
  const attributes = {
    POSITION:positions(p), NORMAL:accessor(new Float32Array(n),'VEC3',3),
    TEXCOORD_0:accessor(new Float32Array(uv),'VEC2',2),
    COLOR_0:accessor(new Uint8ClampedArray(rgb),'VEC4',4,5121),
  }
  const index = count>65535 ? accessor(new Uint32Array(indices),'SCALAR',1,5125)
    : accessor(new Uint16Array(indices),'SCALAR',1,5123)
  doc.meshes[0].primitives.push({attributes,indices:index,material})
}

function terrainMesh() {
  const p=[], n=[], uv=[], rgb=[], indices=[]
  const heights = Z.map(z=>Float32Array.from(X,x=>terrain(x,z)))
  for (const [j,z] of Z.entries()) {
    const lo=max(0,j-1), hi=min(Z.length-1,j+1)
    for (const [i,x] of X.entries()) {
      const left=max(0,i-1), right=min(i+1,X.length-1)
      const y=heights[j][i]
      const dx=(heights[j][left]-heights[j][right])/(X[right]-X[left])
      const dz=(heights[lo][i]-heights[hi][i])/(Z[hi]-Z[lo])
      const normal=unit([dx,1,dz])
      p.push(x,y,z)
      n.push(...normal)
      uv.push(.41*x+.084*sin(.86*z+.51*x), .41*z+.075*cos(.86*x+z*.41))

      // Keep shallow water light. Vegetation and bare limestone vary by
      // elevation and exposure. Blue-grey distant slopes catch the haze.
      const mottling=.95+.055*noise(x*.72,z*.54)+.054*noise(1.8*x,1.7*z)
      const ridge=ease((y-.3)/1.65)
      const rock=ease((.95-normal[1])/.43)
      const canopy=.63+.12*noise(.16*x,.31*z)+.29*noise(.53*x,.64*z)
      const light=mottling*(1-ridge*.27)
      const stone=.38+.36*rock+.08*noise(2.7*x,2.63*z)
      const forest=ridge*(1-rock)
      const sand=1-forest-rock
      const deep=ease((-y-1.12)/3.7)
      rgb.push(255*light*(.27*forest*canopy + stone*rock + sand*(1-.65*deep)),
        255*light*(.46*forest*canopy + 1.13*stone*rock + sand*(.976-.58*deep)),
        255*light*(.33*forest*canopy + 1.36*stone*rock + sand*(.94-.48*deep)),255)
      if (i && j) {
        const k=p.length/3-1
        indices.push(k-X.length-1,k-1,k-X.length, k-X.length,k-1,k)
      }
    }
  }
  primitive(0,p,n,uv,rgb,indices)
  console.log('Sand and headlands',p.length/3,'vertices',indices.length/3,'triangles')
}

// Closed, partially buried pebbles. These sit below the solver resolution.
function generateGravel() {
  const positions = [], normals = [], colors = [], texcoords = [], indices = []
  const rand=randomStream(739)
  const random=()=>rand(0,1)
  const pick = () => random()*2 - 1
  const sides = 8
  for (let k=0; k<935; k++) {
    const x=pick()*7.8, z=k%3 ? -.9+pick()*4.2 : .39+.24*x+.25*sin(2*x)+pick()*.53
    const y = groundAt(x,z)
    if (y>.62 || y<-.66) continue
    const scale=.009+random()**4*(.048+.043*ease((abs(x)-2)/2))
    const a = 2*PI*random(), c = cos(a), s = sin(a)
    const sx = scale, sy = (.24 + .49*random()) * scale, sz = (.55 + .42*random()) * scale
    const offset = positions.length/3
    const tone = .022 + .61*random()**3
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
        colors.push((192+68*hue)*tone, 158*tone, (134-51*hue)*tone, 255)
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
  primitive(1,positions,normals,texcoords,colors,indices)
}

// The solver needs the actual dry floor and highest rock at each point.
// Rasterize each projected triangle including the source node transform.
const W=385,H=241
function bakeStones(positions,stones) {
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
  stones.forEach(({x,y,z,size:s,yaw})=>{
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
        v.push([(u+24)*8,(w+18)*8,y+s*(py+sy*pts[i+1])])
      }
      for(let n=0;n<indices.length;n+=3) {
        const [a,b,h]=v[indices[n]], [d,e,g]=v[indices[n+1]], [l,m,f]=v[indices[n+2]]
        const det=(d-a)*(m-b)-(l-a)*(e-b)
        if(Math.abs(det)<1e-9) continue
        for(let j=max(0,Math.ceil(min(b,e,m))); j<=min(H-1,max(b,e,m)); j++) {
          for(let i=max(0,Math.ceil(min(a,d,l))); i<=min(W-1,max(a,d,l)); i++) {
            const r=((i-a)*(m-b)-(j-b)*(l-a))/det
            const q=((j-b)*(d-a)-(i-a)*(e-b))/det
            if(r>=0 && q>=0 && q+r<=1) {
              const index=3*(j*W+i)+1
              positions[index]=max(positions[index],(1-q-r)*h+r*g+q*f)
            }
          }
        }
      }
    }
  })
}

function bathymetry() {
  const points=new Float32Array(3*W*H)
  const startX=X.indexOf(-24), startZ=Z.indexOf(-18)
  for (let j=0;j<H;j++) {
    const z=-18+j/8
    assert.equal(Z[startZ+j],z)
    for (let i=0;i<W;i++) {
      const x=-24+i/8
      assert.equal(X[startX+i],x)
      points.set([x,terrain(x,z),z],3*(j*W+i))
    }
  }
  const stones=boulders()
  const ground=points.slice()
  bakeStones(points,stones)
  let blocked=0, lifted=0, wet=0, dry=0, deep=-Infinity
  for(let k=0;k<W*H;k++) {
    const bottom=ground[k*3+1], h=points[k*3+1]
    assert(h>=bottom)
    if (k<W) deep=max(deep,h)
    if (h>bottom) {
      lifted++
      if (bottom<0 && h>0) blocked++
    }
    if (h>0) dry++
    else wet++
  }
  assert(deep < -1.75 && wet>30000 && dry>30000 && blocked>100)
  const sample=(x,z)=>points[3*((z+18)*8*W+(x+24)*8)+1]
  assert(abs(sample(0,0))<.10 && sample(0,-13)<-1.32 && sample(0,7)>.6)
  assert(sample(-3.75,-1.375)>.10 && sample(3.625,.25)>.02)
  const attributes={POSITION:positions(points)}
  doc.meshes[1].primitives.push({attributes,mode:0})
  console.log('Shallow water floor', {width:W,height:H,step:.125,clusters:stones.length,wet,dry,lifted,blocked,deep})
}

bathymetry()
sandMaps(1024)
terrainMesh()
generateGravel()
doc.buffers.push({byteLength:length})
const json=Buffer.from(JSON.stringify(doc))
const text=Buffer.concat([json,Buffer.alloc(-json.length & 3,32)])
const glb=Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+text.length+length),
  u32(text.length),Buffer.from('JSON'),text,u32(length),Buffer.from('BIN\0'),...bytes])
writeFileSync('assets/nature/seabed.glb',glb)
console.log('LumaSea',glb.length,'bytes')
