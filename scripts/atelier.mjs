// Rebuild the glassmaker's bench using only Node built-ins. All geometry,
// ornament and maps are original and generated locally in glTF metres.
import { addCloth } from './atelier-cloth.mjs'
import { surfaces } from './atelier-surfaces.mjs'
import { mkdirSync, writeFileSync } from 'node:fs'
import { crc32, deflateSync } from 'node:zlib'

const { sin, cos, abs, max, min, hypot, atan2, PI, floor } = Math
const tau = 2 * PI
const clamp = t => min(1, max(0, t))
const mix = (a,b,t) => a + t * (b - a)
const smooth = t => t*t*(3-2*t)
const mul = (p,s) => p.map(x => x*s)
const add = (p,q) => p.map((x,i) => x + q[i])
const unit = p => mul(p,1/hypot(...p))
const cross = ([x,y,z],[i,j,k]) => [y*k-z*j,z*i-x*k,x*j-y*i]
const X = [1,0,0], Y = [0,1,0], Z = [0,0,1]

const batches = []
const doc = {
  asset: { version: '2.0', generator: 'Luma • Glass workshop' },
  scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
  meshes: [{ primitives: [] }], materials: [], textures: [], images: [],
  extensionsUsed: ['KHR_materials_ior','KHR_materials_transmission','KHR_materials_volume','KHR_materials_clearcoat'],
  accessors: [], bufferViews: [], buffers: [],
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

function material(name, color, metal, rough, extensions) {
  const pbr = {baseColorFactor: [...color,1], metallicFactor: metal, roughnessFactor: rough}
  const material = doc.materials.push({name, pbrMetallicRoughness: pbr, extensions})-1
  const batch = {material, p: [], n: [], uv: [], idx: []}
  batches.push(batch)
  return batch
}

// Periodic value noise. Repeat identical fields in each PBR channel.
function hash(x,y) {
  let m = Math.imul(45289+x,19349663) ^ Math.imul(1523+y,73856093)
  m = Math.imul(m^(m>>>16),0x45d9f3b)
  return ((m^(m>>>16))>>>0)/4294967296
}
function noise(u,v,w,h=w) {
  const x = w*(u-floor(u)), y = h*(v-floor(v))
  const i = floor(x), j = floor(y), k=(i+1)%w, l=(j+1)%h
  const t = smooth(x-i)
  return mix(mix(hash(i,j),hash(k,j),t),mix(hash(i,l),hash(k,l),t),smooth(y-j))
}
function mapped(name, size, strength, sample) {
  const batch = material(name,[1,1,1],1,1)
  const albedo = new Uint8ClampedArray(3*size*size)
  const orm = new Uint8ClampedArray(albedo.length)
  const normal = new Uint8ClampedArray(albedo.length)
  let coat
  const height = new Float32Array(size*size)
  for (let i=0; i<height.length; ++i) {
    const x = i%size, y = floor(i/size)
    const [rgb,rough,metal,bump,occlusion=1,weight,varnish] = sample(x/size,y/size,hash(x,y))
    if (weight!==undefined) {
      coat ??= new Uint8ClampedArray(albedo.length)
      coat.set([255*weight,255*varnish,0],i*3)
    }
    albedo.set(rgb,i*3)
    orm.set(mul([occlusion,rough,metal],255),i*3)
    height[i] = bump
  }
  const at = (x,y) => height[((y+size)%size)*size + (x+size)%size]
  for (let i=0; i<height.length; ++i) {
    const x = i%size, y = floor(i/size)
    const n = unit([at(x-1,y)-at(x+1,y),at(x,y-1)-at(x,y+1),2/strength])
    normal.set(n.map(v=>127.5+127.5*v),i*3)
  }
  const mat = doc.materials[batch.material]
  mat.pbrMetallicRoughness.baseColorTexture = png(size,albedo)
  mat.pbrMetallicRoughness.metallicRoughnessTexture = mat.occlusionTexture = png(size,orm)
  mat.normalTexture = png(size,normal)
  if (coat) {
    const mask = png(size,coat)
    mat.extensions = {KHR_materials_clearcoat: {
      clearcoatFactor:1,clearcoatRoughnessFactor:1,
      clearcoatTexture:mask,clearcoatRoughnessTexture:mask,
    }}
  }
  return batch
}

const {walnut,brass,tile,turquoise,porcelain}=surfaces({mapped,noise,hash})
const gold = material('Burnished gold',[.79,.53,.217],.94,.24)
const iron = material('Blued steel',[.041,.052,.061],.72,.28)
const ebony = material('Lacquered wood',[.044,.018,.011],.08,.29)
const jade = material('Peacock glaze',[.009,.05,.063],.15,.23)
const ivory = material('Aged ivory',[.62,.47,.29],0,.53)
const plaster = material('Limewash',[.47,.35,.24],0,.84)

function point(mesh,p,n,u,v,shade=1) {
  // Paint soft occlusion into joins and vary stock without duplicating textures.
  if(shade!==1 && !mesh.tint) mesh.tint = Array(mesh.p.length/3*4).fill(255)
  if(mesh.tint) {
    const k=Math.round(255*clamp(shade))
    mesh.tint.push(k,k,k,255)
  }
  mesh.p.push(...p)
  mesh.n.push(...n)
  mesh.uv.push(u,v)
}
function box(m,center,extents,axes=[X,Y,Z],scale=1) {
  const seed=m.p.length
  const offset=m===walnut ? [hash(seed,76),hash(seed,129)] : [0,0]
  const tint=m===walnut ? .63+.37*hash(seed,902) : 1
  for (let face=0; face<3; ++face) {
    const a=face===1 ? 0 : (face+1)%3, b=3-a-face
    for (const sign of [-1,1]) {
      const n = mul(axes[face],sign)
      const o = add(center,mul(n,extents[face]/2))
      const u = mul(axes[a],extents[a])
      const v = mul(cross(n,axes[a]),extents[b])
      const i=m.p.length/3
      for (const t of [-.5,.5]) for (const s of [-.5,.5]) {
        const p=add(o,add(mul(u,s),mul(v,t)))
        point(m,p,n,(s+.5)*extents[a]/scale+offset[0],(t+.5)*extents[b]/scale+offset[1],tint)
      }
      m.idx.push(i,i+1,i+2,i+2,i+1,i+3)
    }
  }
}

// A lathe cut, specified from the bottom upwards in (radius, height).
function turn(m,origin,profile,count=48,axis=Y,pot=false) {
  const tangent = axis===X ? Z : X
  const radial = cross(tangent,axis)
  const row=(j,start,end,v)=>{
    const [r,h]=profile[j]
    const [r0,h0]=profile[start], [r1,h1]=profile[end]
    const index=m.p.length/3
    const shade=pot ? .58+.42*smooth(clamp(h/(.22*pot))) : 1
    for(let i=0; i<=count; i++){
      const q=tau*(i%count)/count
      const d=add(mul(tangent,sin(q)),mul(radial,cos(q)))
      const n=unit(add(mul(d,h1-h0),mul(axis,r0-r1)))
      point(m,add(origin,add(mul(d,r),mul(axis,h))),n,i/count,pot?h/pot:v,shade)
    }
    return index
  }
  // Lathe cuts need separate normals. Ceramic rings share one smooth row.
  let distance=0, previous
  for(let j=1;j<profile.length;j++){
    const [r0,h0]=profile[j-1], [r1,h1]=profile[j]
    const bottom=pot && j>1 ? previous : row(j-1,j-1,j,distance)
    distance+=hypot(h1-h0,r1-r0)
    const upper=row(j,j-1,pot ? min(j+1,profile.length-1) : j,distance)
    for(let i=0;i<count;i++){
      const a=bottom+i, b=upper+i
      if(r0>0) m.idx.push(a,a+1,b)
      if(r1>0) m.idx.push(b,a+1,b+1)
    }
    previous=upper
  }
}

function sphere(m,center,r,w=112,h=72) {
  for(let j=0; j<=h; ++j) {
    const a=PI*j/h
    const f=(j===0 || j===h) ? 0 : sin(a)
    for(let i=0; i<=w; ++i) {
      const t=tau*(i%w)/w
      const n=[sin(t)*f,cos(a),cos(t)*f]
      const k=m.p.length/3, l=k+w+1
      point(m,add(center,mul(n,r)),n,i/w,j/h)
      if(i<w && j<h) {
        if(j>0) m.idx.push(k,l,k+1)
        if(j+1<h) m.idx.push(l,l+1,k+1)
      }
    }
  }
}

function band(m,o,r,width,height,axis=Y,count=96) {
  const t=height/2, b=r-width, d=min(width,height)*.18
  turn(m,o,[[b,-t],[r-d,-t],[r,-t+d],[r,t-d],[r-d,t],[b,t],[b,-t]],count,axis)
}
function dial(origin,r,slots,axis=Z) {
  band(brass,origin,r,.095*r,.057*r,axis)
  for (const sign of [1,-1]) {
    const p=add(origin,mul(axis,sign*.029*r))
    for (const radius of [.919,.991]) band(gold,p,r*radius,.006*r,.009*r,axis)
  }
  const field=add(origin,mul(axis,.029*r))
  for (let i=0; i<slots; ++i) {
    const a=tau*i/slots
    const d=[sin(a),axis===Y ? 0 : -cos(a),axis===Y ? cos(a) : 0]
    const major=i%6===0
    const len=major ? .060 : i%3===0 ? .043 : .021
    const location=add(field,mul(d,(.928+len/2)*r))
    box(major?gold:ebony,location,mul([major?.012:.006,len,.006],r),[cross(d,axis),d,axis])
  }
}

const top=.9
function crystal(name,x,z,r,elevation,attenuation) {
  const y=top+elevation+r
  const glass=material(name,[1,1,1],0,.047,{
    KHR_materials_transmission: { transmissionFactor: 1 },
    KHR_materials_ior: { ior: 1.51 },
    KHR_materials_volume: { thicknessFactor: 1.54*r, attenuationDistance: 1.23*r,
      attenuationColor: attenuation },
  })
  sphere(glass,[x,y,z],r)
  // Nested ebony foot, brass collar, beaded knurling and a hollow cup
  // whose lip meets the sphere at 60 degrees from vertical.
  const base=[x,top,z]
  const shape = (m,points)=>turn(m,base,points.map(([a,b])=>[a*r,b*elevation]),72)
  shape(ebony,[[0,0],[.743,0],[.766,.05],[.774,.13],[.756,.19],[.681,.23],
    [.66,.31],[.63,.38],[.62,.44],[.61,.53],[.5,.59],[0,.59]])
  shape(brass,[[.586,.49],[.59,.53],[.6,.58],[.59,.62],[.408,.74],[.34,.81],
    [.314,.88],[.322,1.0],[.415,1.11],[.48,1.15],[0,1.15]])
  for(const [a,b] of [[.777,.083],[.711,.221],[.648,.365],[.614,.53],[.331,.94]]) {
    band(gold,[x,top+elevation*b,z],r*a,r*.026,.014,Y,64)
  }
  for (let i=0;i<40;++i) {
    const a=tau*i/40
    sphere(brass,[x+.629*r*sin(a),top+.445*elevation,z+.629*r*cos(a)],r*.027,8,5)
  }
  const cup=[x,y-r,z]
  turn(brass,cup,[[.24,-.03],[.38,.026],[.562,.113],[.601,.173],[.585,.196],
    [.55,.20],[.515,.148],[.425,.097],[.21,.01],[.24,-.03]].map(p=>mul(p,r)),80)
  band(gold,[x,y-r*.83,z],r*.611,r*.035,.018)
}

// The graduated circle is set into a pedestal just behind the centre orb.
crystal('Beryl',0,.05,.735,.316,[.321,.887,.968])
crystal('Amber',-1.43,.30,.483,.19,[1,.619,.241])
crystal('Garnet',1.236,.423,.364,.157,[.983,.328,.388])
const circle=[-.167,1.921,-.80]
dial(circle,.995,216)
for (let i=0; i<12; ++i) {
  const a=tau*i/12
  const radial=[sin(a),cos(a),0]
  const p=add(circle,mul(radial,.948))
  const q=add(p,[0,0,.04])
  const axes=[cross(radial,Z),radial,Z]
  box(brass,q,[.068,.135,.037],axes)
  sphere(gold,add(q,[0,0,.029]),.034,16,8)
  sphere(jade,add(q,[0,0,.043]),.027,16,8)
}
turn(brass,[circle[0],top,circle[2]],[[0,0],[.373,0],[.373,.038],[.349,.052],[.183,.088],[0,.088]])
turn(brass,add(circle,[0,1,0]),[[.043,-.022],[.046,.03],[.022,.058],[.025,.093],[0,.096]],24)
band(brass,add(circle,[0,.157,0]),.091,.016,.03,Z,48)
// Side pivots carry the central glass in the meridian ring.
for(const sign of [-1,1]) {
  const x=circle[0]+sign*.948
  const p=[sign*.866,1.951,.05]
  const dir=unit([p[0]-x,.03,.788])
  const center=mul(add(p,[x,1.921,-.738]),.5)
  box(brass,center,[.053,.071,hypot(p[0]-x,.03,.788)],
    [unit(cross(Y,dir)),cross(dir,unit(cross(Y,dir))),dir])
  turn(brass,p,[[.049,-.041],[.053,.036],[.047,.056],[.033,.066],[0,.066]],32,Z)
  sphere(jade,add(p,[0,0,.061]),.023,16,8)
  const pivot=[[0,.731],[.084,.731],[.096,.744],[.093,.758],[.069,.769],[.047,.774],
    [.032,.791],[.031,.866],[0,.866]].map(([r,h])=>[r,h*sign])
  turn(gold,[0,1.951,.05],sign>0?pivot:pivot.reverse(),40,X)
}

// Narrow rolled edges catch the side light. Board-level patina gradients
// and staggered cuts break repetition without generating a full table atlas.
for(let i=-4;i<=4;++i) {
  const z=i*.321
  const width=.1585
  box(walnut,[i*.24,top-.066,z],[7,.108,.317],undefined,1.45)
  const profile=[[-width,-.012],[-width+.001,-.006],[-width+.004,-.002],
    [-width+.009,0],[width-.009,0],[width-.004,-.002],[width-.001,-.006],[width,-.012]]
  const trim=[.32,.61,.94,1,1,.94,.61,.32]
  const base=walnut.p.length/3
  const start=hash(13,i), crosscut=hash(47,i)
  for(let k=0;k<profile.length;k++){
    const [dz,dy]=profile[k]
    const a=profile[max(0,k-1)], b=profile[min(profile.length-1,k+1)]
    const normal=unit([0,b[0]-a[0],a[1]-b[1]])
    for(let j=0;j<=24;j++){
      const x=i*.24+7*(j/24-.5)
      const shade=trim[k]*(.73+.22*hash(i,71)+.05*hash(i,j))
      point(walnut,[x,top+dy,z+dz],normal,x/1.64+start,-dz/1.64+crosscut,shade)
      const q=base+k*25+j
      if(j<24 && k<profile.length-1) walnut.idx.push(q,q+25,q+1,q+1,q+25,q+26)
    }
  }
  for(const x of [-1.92,1.92]) {
    turn(brass,[x,top,z],[[.027,0],[.023,.005],[0,.005]],16)
    box(ebony,[x,top+.005,z],[.028,.001,.004])
  }
}
for (const z of [-1.434,1.434]) box(brass,[0,top-.03,z],[6,.062,.024])
for (const x of [-2.2,2.2]) for (const z of [-1,1]) box(ebony,[x,.38,z],[.25,.78,.25])

// Divided light in the north wall and hand-painted tile dado.
box(walnut,[0,-.09,0],[12,.18,12])
box(plaster,[0,5.44,0],[12,.24,12])
box(plaster,[5.65,2.7,0],[.24,5.4,12])
box(plaster,[-4.78,.5,0],[.24,1,12])
box(plaster,[0,.6,5.62],[12,1.2,.24])
for(const x of [-4.78,-4,-3.22,-2.44,-1.66,-.88,-.1,.68,1.46,2.24,3.02,3.8,4.58,5.36]) {
  box(ebony,[x,3.1,5.6],[.102,4.2,.18])
}
for(let i=0;i<9;i++) box(ebony,[-4.79,3.1,-2.176+i*1.12],[.18,4.2,i%3===0?.592:.158])
for (const y of [1.4,2.0,3.53,4.6]) {
  box(ebony,[-4.79,y,.92],[.18,.183,9])
  box(ebony,[0,y,5.61],[12,.107,.18])
}
box(tile,[0,.61,-2.83],[11.4,1.22,.26],undefined,.413)
box(tile,[2,3.35,-2.83],[7.6,4.26,.26],undefined,.413)
box(plaster,[-3.74,5.08,-2.83],[3.88,.62,.26])
box(ebony,[0,1.232,-2.68],[11.4,.11,.34])
box(brass,[0,1.266,-2.50],[11.4,.019,.026])
for(let i=0;i<=5;++i) {
  const x=-1.802-.76*i
  const width=i===0 ? .205 : i%2===0 ? .105 : .053
  box(ebony,[x,3,-2.711],[width,3.6,.224])
  box(brass,[x,3,-2.59],[width*.27,3.6,.026])
}
for(let i=0; i<5; ++i) for(let j=0; j<4; j++) {
  const o=[-2.178-i*.76,1.688+j*.74,-2.88]
  band(iron,o,.363,.015,.032,Z,48)
  band(iron,o,.067,.014,.031,Z,24)
  for(const sign of [-1,1]) {
    const d=unit([1,sign,0])
    box(iron,o,[.015,1.05,.024],[cross(d,Z),d,Z])
  }
}
for (let i=1;i<=6;++i) {
  const y=1.243+i*.587
  box(ebony,[-3.7,y,-2.71],[3.8,i%3===0?.124:.043,.145])
}
for (const x of [-1.708,.761,3.23]) {
  box(ebony,[x,3.012,-2.615],[.146,4.72,.216])
  box(brass,[x,3.012,-2.499],[.022,4.72,.021])
}

// Tall apothecary drawers to the right, each with a little brass pull.
box(ebony,[2.29,1.85,-2.34],[3.02,3.7,.6])
for (let row=0; row<8; ++row) for (let col=0;col<4;++col) {
  const x=1.076+col*.627, y=1.054+row*.318
  box(walnut,[x,y,-2.014],[.605,.295,.087],undefined,1.3+hash(col,row))
  box(ebony,[x,y,-1.962],[.548,.231,.024])
  box(walnut,[x,y,-1.938],[.524,.206,.026],undefined,.91+hash(row,col))
  box(brass,[x,y,-1.913],[.203,.105,.036])
  box(ivory,[x,y+.012,-1.89],[.151,.044,.012])
  for(let j=0;j<13;++j) {
    const h=hash(row*4+col,j)
    if(h>.25) box(ebony,[x-.049+j*.008,y+.012,-1.883],[.004,.021*h,.002])
  }
  turn(gold,[x,y-.041,-1.889],[[.027,0],[.017,.032],[.039,.053],[.035,.067],[0,.07]],18,Z)
}
for (const y of [1.246,2.186,3.478]) {
  box(ebony,[2.13,y-.026,-2.032],[2.926,.051,.382])
  box(brass,[2.13,y-.026,-1.833],[2.92,.015,.022])
}

// Knob-lidded jars on the workbench and window sill.
function jar(x,y,z,s,m) {
  const profile=(body,points)=>turn(body,[x,y,z],points.map(p=>mul(p,s)),s>.6?64:32)
  let clay=[[.18,0],[.19,.06],[.171,.092],[.23,.18],[.283,.37],[.292,.56],[.278,.68],
    [.232,.76],[.16,.82],[.14,.878],[.149,.95],[.15,.99]]
  // Two corner cuts on the clay profile avoid straight bands at the shoulder.
  for(let pass=0;pass<2;pass++) {
    const refined=[clay[0]]
    for(let i=1;i<clay.length;i++) for(const f of [.25,.75]) {
      refined.push(clay[i].map((v,j)=>mix(clay[i-1][j],v,f)))
    }
    clay=[...refined,clay.at(-1)]
  }
  turn(m,[x,y,z],clay.map(p=>mul(p,s)),s>.59?88:40,Y,s)
  profile(brass,[[.18,.94],[.18,1.01],[.127,1.042],[.044,1.05],[.054,1.11],[0,1.14]])
  for (const [r,h] of [[.201,.126],[.273,.693],[.248,.74],[.151,.881]]) {
    band(gold,[x,y+s*h,z],r*s,.014*s,.014*s,Y,36)
  }
}
jar(1.906,top,-.631,1.125,turquoise)
jar(1.416,top,-.803,.798,ebony)
jar(2.288,top,-.52,.63,porcelain)
for(const [x,s,m] of [[-3.4,.67,ebony],[-2.89,.864,jade],[-2.46,.454,ivory],[-2.119,.704,ebony]]) {
  jar(x,1.289,-2.608,s,m)
}

// A pocket chart and open brass dividers suggest work in progress.
function planisphere(x,z,r) {
  const o=[x,top+.042,z]
  turn(ebony,o,[[0,-.042],[r,-.042],[r,-.014],[0,-.014]],64)
  turn(jade,o,[[.93*r,-.014],[.93*r,.002],[0,.002]],64)
  dial(o,r,120,Y)
  for(const radius of [.172,.45,.726,.81]) {
    band(gold,add(o,[0,.004,0]),radius*r,.004,.002,Y,72)
  }
  for (let i=0;i<16;++i) {
    const a=tau*i/16
    const d=[sin(a),0,cos(a)]
    const major=i%4===0
    const l=major?.76:i%2===0?.63:.39
    const tip=add(o,mul(d,r*l))
    const delta=mul(cross(Y,d),major?.04:.022)
    const rise=[0,.006,0]
    const root=add(o,rise)
    const mat=major?gold:ivory
    const k=mat.p.length/3
    point(mat,add(root,delta),Y,0,0)
    point(mat,add(root,mul(delta,-1)),Y,1,0)
    point(mat,add(tip,rise),Y,.5,1)
    mat.idx.push(k,k+1,k+2)
  }
  sphere(gold,add(o,[0,.017,0]),.039,16,8)
}
planisphere(-.978,1.065,.319)
const pivot=[1.361,top+.024,1.039]
for (const a of [-1.753,-1.266]) {
  const forward=[sin(a),0,cos(a)]
  const axes=[cross(Y,forward),Y,forward]
  const arm=(m,t,width,height,len)=>box(m,add(pivot,mul(forward,t)),[width,height,len],axes)
  arm(brass,.331,.057,.043,.611)
  arm(iron,.713,.022,.021,.171)
  arm(gold,.59,.062,.047,.041)
}
turn(brass,pivot,[[.078,-.024],[.078,.041],[.068,.052],[0,.052]],36)
turn(iron,pivot,[[.04,.052],[.035,.06],[0,.06]],36)
box(gold,add(pivot,[0,.061,0]),[.044,.003,.007])

// An old ephemeris, hand-drawn orbits on a loose folio, dried fronds.
function yaw(a) {
  const side=[cos(a),0,-sin(a)]
  return [side,Y,cross(side,Y)]
}
const oxblood=material('Oxblood binding',[.12,.018,.009],0,.59)
const paper=mapped('Vellum',256,.17,(u,v,t) => {
  const stain=.43*noise(u,v,7)+.29*noise(u,v,37)+.28*t
  return [mul([219,195,139],.71+stain*.41),.77,0,.17*t]
})
for (let i=0;i<3;++i) {
  const axes=yaw(.48-.22*i), origin=[-2.21,top+.146*i,-.672]
  const c=i===0?oxblood:i===1?jade:ebony
  for(const y of [0,.128]) box(c,add(origin,[0,y+.009,0]),[.903,.018,.623],axes)
  box(paper,add(origin,[0,.072,0]),[.866,.119,.591],axes)
  const spine=add(add(origin,[0,.073,0]),mul(axes[2],.301))
  box(c,spine,[.903,.128,.04],axes)
  for (const x of [-.391,-.355,-.177,.177,.355,.391]) {
    box(brass,add(spine,mul(axes[0],x)),[.011,.145,.048],axes)
  }
}
const page=[.119,top+.004,1.116]
box(paper,page,[.904,.008,.542],yaw(.186))
for (const [a,b,r] of [[0,0,.213],[-.051,0,.142],[-.067,.061,.079],[-.059,.078,.111],[.23,0,.107]]) {
  band(ebony,add(page,[a,.004,b]),r,.002,.001,Y,48)
}
for(let j=0;j<13;++j) {
  for (const x of [-.299,.324]) {
    const offset=mul(yaw(.186)[2],.124-j*.024)
    const p=add(page,add(offset,mul(yaw(.186)[0],x)))
    box(ebony,add(p,[0,.004,0]),[.084+.041*hash(3,j),.001,.002],yaw(.186))
  }
}

const straw=material('Dried grass',[.47,.287,.084],0,.78)
function stem(a,b,width,depth=width) {
  const dir=add(b,mul(a,-1))
  const h=unit(dir), right=unit(cross(h,Z))
  box(straw,mul(add(a,b),.5),[width,hypot(...dir),depth],[right,h,cross(right,h)])
}
jar(-2.302,top+.438,-.663,.443,turquoise)
for(let i=0;i<11;++i) {
  const origin=[-2.301,top+.929,-.663]
  const bend=hash(i,92)-.5
  const height=.613+hash(i,3)*.629
  const pos=t=>add(origin,[bend*t**1.5*1.31,t*height,(hash(i,61)-.5)*t])
  for(let j=0;j<12;++j) {
    const p=pos(j/12)
    stem(p,pos((j+1)/12),.005)
    if(j<5) continue
    const sign=j%2===0?1:-1
    const l=hash(j,i)*.13+.051
    const q=add(p,[l*(bend+.66*sign),l*.89,.029])
    stem(p,q,.004)
    for(let k=0;k<4;++k) {
      const tip=add(q,[l*(bend+sign*(k-2)*.22),l*(.78+.39*hash(i,k)),k*.013])
      stem(q,tip,.007)
      sphere(straw,tip,.012,5,3)
    }
  }
}

// Emit one indexed batch per material. Luma reconstructs tangents from UVs.
function accessor(values,width,bounds=false) {
  // Reserve the restart index in the glTF index stream.
  const compact=width===1 && values.every(i=>i<65535)
  const data=width!==1 ? new Float32Array(values) :
    compact ? new Uint16Array(values) : new Uint32Array(values)
  if (!data.every(Number.isFinite)) throw Error('Non-finite vertex')
  const a={bufferView:view(Buffer.from(data.buffer)), componentType:width!==1?5126:compact?5123:5125,
    count:data.length/width,type:width===1?'SCALAR':'VEC'+width}
  if(bounds) {
    a.min = [Infinity,Infinity,Infinity]
    a.max = mul(a.min,-1)
    for(let i=0; i<data.length; ++i) {
      a.min[i%3]=min(a.min[i%3],data[i])
      a.max[i%3]=max(a.max[i%3],data[i])
    }
  }
  return doc.accessors.push(a)-1
}
addCloth({mapped,point,noise,top})

for (const {material,p,n,uv,idx,tint} of batches) {
  if (!idx.length || !idx.every(i=>i>=0 && i<p.length/3)) throw Error('Invalid primitive')
  const attributes={POSITION:accessor(p,3,true),NORMAL:accessor(n,3)}
  if (doc.materials[material].pbrMetallicRoughness.baseColorTexture) {
    attributes.TEXCOORD_0=accessor(uv,2)
  }
  if(tint){
    if(tint.length!==p.length/3*4) throw Error('Missing vertex color')
    attributes.COLOR_0=doc.accessors.push({bufferView:view(Buffer.from(tint)),componentType:5121,
      normalized:true,count:p.length/3,type:'VEC4'})-1
  }
  doc.meshes[0].primitives.push({material,attributes,indices:accessor(idx,1)})
}
doc.buffers.push({byteLength:length})
const json=Buffer.from(JSON.stringify(doc))
const text=Buffer.concat([json,Buffer.alloc(-json.length&3,32)])
const glb=Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+length+text.length),
  u32(text.length),Buffer.from('JSON'),text,u32(length),Buffer.from('BIN\0'),...bytes])
const out=new URL('../assets/atelier/',import.meta.url)
mkdirSync(out,{recursive:true})
writeFileSync(new URL('still-life.glb',out),glb)
console.log('Atelier',glb.length,'bytes,',batches.reduce((n,b)=>n+b.idx.length/3,0),'triangles')
