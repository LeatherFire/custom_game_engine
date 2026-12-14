import type { Scene } from '../ts/engine'

const { sin, cos, abs, min, max, exp, floor } = Math
const bell = (x: number) => exp(-x*x)
export function ease(t: number) {
  t = min(1, max(0,t))
  return t*t*(3-2*t)
}

function hash(i: number, j: number) {
  let h = Math.imul(i, 15485863) ^ Math.imul(j, 32452843)
  h = Math.imul(h ^ (h >>> 16), 0x45d9f3b)
  return ((h ^ (h >>> 16)) >>> 0) / 2147483648 - 1
}
export function noise(x: number, z: number) {
  const i = floor(x), j = floor(z), u = ease(x-i), v = ease(z-j)
  return (1-v)*((1-u)*hash(i,j)+u*hash(i+1,j)) + v*((1-u)*hash(i,j+1)+u*hash(i+1,j+1))
}

// Shared with the offline flow bake. The lower reach is a still pool.
export const level = (z: number) => 3.6*ease(-z/36)
export const center = (z: number) => 2.34*sin(.22*z)+.81*sin(.346*z+1.18)
export const radius = (z: number) => 3.42 + 1.32*bell((z-3)/6)
  + .66*sin(.38*z+.4) + .34*cos(.81*z-1.5) + .2*noise(12,z*.8)
export const bank = (x: number, z: number) => abs(x-center(z))-radius(z)
  + .32*noise(.67*x,.45*z) + .11*noise(1.6*x,1.4*z)

export function terrain(x: number, z: number) {
  const d = bank(x,z)
  const base = level(z) + .061*noise(x*.86,z*.92) + .026*noise(x*2.9,z*2.7)
  // Hide the ends under steep banks beyond the visible bends.
  const ends = ease((-z-42)/6)+ease((z-18)/6)
  if (d < 0) {
    // Gravel shoals keep even the deeper pool boulders in contact with the bed.
    let depth = d*.24*(1-.54*ease(-z/9))
    for (const [rx,rz,size] of rocks) {
      if (abs(z-rz)<2*size) depth=max(depth,-size*(.145+.35*ease(Math.hypot(x-rx,z-rz)/size-1)))
    }
    return base + depth + 3*ends
  }
  const wood = .36*d + .87*noise(x*.29,z*.21)+2.6*noise(x*.1,z*.08)
  const saddle = bell((x+7.2)/7)*bell((z+21)/12)
  const slopes = base + (1-.72*saddle)*max(d*.14,d*.215 + ease(d/7)*(wood-d*.215)) + 3*ends
  const far = ease((Math.hypot(x,z)-41)/48)
  if (!far) return slopes
  const crest = 48*bell((x+56)/34)*bell((z+131)/29)
    + 32*bell((x-36)/28)*bell((z+148)/20) + 23*bell((x+3)/34)*bell((z+175)/39)
  const ridge = (k:number) => 1-2*abs(noise((x+z*.3)*k,z*k))
  const rock = 9*ridge(.045) + 3.5*ridge(.15) + 1.7*ridge(.35)+.8*ridge(.84)
  return slopes*(1-far) + far*max(7,10 + .19*abs(x) + crest + rock)
}

function axis(start:number,...bands:[number,number][]) {
  const points=[start]
  for(const [stop,n] of bands){
    for(let i=1;i<=n;i++) points.push(start+(stop-start)*i/n)
    start=stop
  }
  return points
}
export const gridX = axis(-190,[-32,23],[-8,31],[8,120],[32,31],[190,23])
export const gridZ = axis(-85,[-42,24],[-14,55],[10,156],[30,25],[115,24])

// Use exactly the same diagonal as the terrain triangles, including on steep banks.
export function groundAt(x:number,z:number) {
  const i=gridX.findIndex(t=>t>=x), j=gridZ.findIndex(t=>t>=z)
  if(i<=0 || j<=0) throw new RangeError('Outside river grid')
  const l=gridX[i-1]!, r=gridX[i]!, b=gridZ[j-1]!, t=gridZ[j]!
  const u=(x-l)/(r-l), v=(z-b)/(t-b)
  const a=terrain(r,b), c=terrain(l,t)
  return u+v<=1 ? (1-u-v)*terrain(l,b)+u*a+v*c
    : (u+v-1)*terrain(r,t)+(1-v)*a+(1-u)*c
}

// x, z, scale, yaw. The generator cuts these exact stone meshes at water level.
export const rocks = [
  [-1.9,-1.9,1.18,.67], [-2.45,-6.4,1.24,-.21], [-4.37,-8.7,.99,-1.42],
  [1.9,-2.72,1.29,-1.21], [4.75,1.3,1.21,2.45], [-.83,2.74,.86,.87],
  [-.42,-10.2,1.14,1.97], [-1.96,-13.3,1.56,-1.08], [1.32,-16.51,1.6,.86],
  [4.1,-18.9,1.44,-.41], [1.46,-20.31,1.8,.32], [2.94,-23.1,1.27,1.61],
  [-.3,-26.86,1.77,.78], [.85,-30.13,1.25,2.3], [-2.1,-32.54,1.6,.13],
  [-3.3,-36.74,1.57,2.94], [-.68,-39.07,1.81,.67], [.12,-42.52,2.85,-1.3],
  [1.05,8.52,1.45,1.8], [2.16,14.1,1.89,.33],
] as const
// Sink the downstream lip of each cluster into the sloping bed.
export function stoneY(z:number,size:number) {
  const fall = level(z)-level(z+size)
  return level(z)-size*.168-.78*fall
}

export default function river(scene:Scene) {
  scene.model('assets/nature/riverbed.glb')
  scene.camera({position:[2.7,1.85,4.8],target:[-1.5,.41,-6.4],fov:48})
  scene.sun({direction:[-.47,.425,-1],intensity:1.23})
  for(const [x,z,size,yaw] of rocks)
    scene.model('assets/nature/stone.glb',{position:[x,stoneY(z,size),z],size,yaw})

  let seed = 84723
  const rand = (a:number,b:number) => {
    seed = (Math.imul(seed,1664525)+1013904223) >>> 0
    return a + (b-a)*seed/4294967296
  }
  function place(name:string,x:number,z:number,size:number,sink:number) {
    let floor=groundAt(x,z)
    // Ground the entire cluster rather than suspending the downhill stones.
    if(name==='stone') {
      for(let i=0;i<8;i++) {
        const a=i*Math.PI/4
        floor=min(floor,groundAt(x+.9*size*sin(a),z+.9*size*cos(a)))
      }
    }
    scene.model('assets/nature/'+name+'.glb',{
      position:[x,floor-sink,z],size,yaw:rand(0,Math.PI*2),
    })
  }

  for(const [x,z,size] of [
    [-4.57,1.36,1.02],[7.92,1.87,1.08],[-6.24,-2.3,.85],[4.82,-3.02,1.25],
    [-8.14,-8.83,1.12],[1.03,-7.69,.72],[6.62,-12.86,1.17],
  ] as const) place('pine',x,z,size,.1)
  for(let i=0;i<395;i++){
    const z=rand(-77,29), side=i%2 ? -1 : 1
    const x=center(z) + side*(radius(z)+rand(.47,1.08)+rand(0,1)**1.56*33)
    if(z>-33 && Math.abs(x+.47*(4.8-z)-2.7)<2.64) continue
    const size=rand(.43,1.04)*(.85+.17*cos(.68*x-.27*z))
    place('pine',x,z,size,.16)
  }
  for(let i=0;i<70;i++){
    const z=rand(-64,-44),x=rand(-23,17)
    place('pine',x,z,rand(.33,.79),.13)
  }
  for(let i=0;i<72;i++){
    const z=rand(-42,16), size=rand(.38,1.58)
    const x=center(z)+(i%2?1:-1)*(radius(z)+.83*size+rand(0,2.8))
    place('stone',x,z,size,.13*size)
  }
  place('stump',3.51,-4.15,1.6,.08)
  for(let i=0;i<95;i++){
    const z=rand(-6,2.8), x=center(z)+radius(z)+rand(.21,1.9)
    if(groundAt(x,z)>level(z)+.06) place(i%2?'fern':'grass',x,z,rand(.72,1.56),.03)
  }
  for(let i=0;i<305;i++){
    const z=rand(-17,9)
    const x=center(z)+(i%2?1:-1)*(radius(z)+rand(-.18,2.8))
    if(groundAt(x,z)-level(z)<.02)continue
    place(i%9===0?'flower':i%3===0?'fern':'grass',x,z,rand(.74,2.14),.023)
  }
}
