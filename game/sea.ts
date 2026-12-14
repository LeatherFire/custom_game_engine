import type { Scene } from '../ts/engine'

const { floor, sin, cos, exp, min, max, abs } = Math
const hill = (x: number, z: number) => exp(-x*x - z*z)
export function ease(t: number) {
  t = min(1, max(0,t))
  return t*t*(3-2*t)
}
function hash(x: number, z: number) {
  let h = Math.imul(x, 73856093) ^ Math.imul(z, 19349663)
  h = Math.imul(h ^ (h >>> 16), 0x45d9f3b)
  return ((h ^ (h >>> 16)) >>> 0) / 2147483648 - 1
}
export function noise(x: number, z: number) {
  const i = floor(x), j = floor(z), u = ease(x-i), v = ease(z-j)
  return (1-v)*((1-u)*hash(i,j)+u*hash(i+1,j)) + v*((1-u)*hash(i,j+1)+u*hash(i+1,j+1))
}

// Shared by the glTF generator and placement. The central shore slopes
// towards -Z. Keep the deep boundary open across the whole solver.
export function shore(x: number) {
  return 1.12*sin(.187*x) + .32*sin(.45*x) + .15*cos(1.13*x)
}
export function terrain(x: number, z: number) {
  const q = z - shore(x)
  const d = .117*q + .012*noise(1.26*x,1.3*z) + .043*noise(x*.35,z*.44)
    + .014*sin(2.04*z + .46*x + .38*sin(.93*x))
  const beach = max(-7, d - 4*ease((-z-14)/23))
  // A low gravel bar left of the central swash, then two rock coves.
  const bar = .44*hill((x+8.7)/3.1,(z+6.2)/2.45)
  const cape = 5.6*hill((x+17)/7.1,(z+4.1)/6.4)
    + 6.1*hill((x-13)/6.7,(z+1.25)/5.6)
    + 5.9*hill((x+7)/20,(z-18)/6.7)
  const cliff = 1.15*noise(x*.28,z*.31) + .59*noise(x*.71,z*.72)
    + .36*noise(x*1.9,z*1.56) + .18*noise(x*3.45,z*4)
  const local = beach + bar + (cape + cliff*ease(cape*.7))
    * ease((abs(x)-5.3)/3.3 + ease((z-5)/4)) * ease((z+18)/5)
  if (z > -18 && abs(x) < 24) return local

  // Cool distant promontories frame an uninterrupted channel to the sky.
  const rock = 14*hill((x+49)/24,(z+23)/29)
    + 12.5*hill((x+42)/20,(z+57)/21)
    + 26*hill((x-56)/22,(z+33)/42)
    + 13*hill((x-43)/20,(z+65)/30)
    + 21*hill((x+95)/41,(z+142)/38)
    + 24*hill((x-77)/39,(z+149)/52)
    + 17*hill((x+157)/65,(z+197)/55)
  const ridge = (k: number) => .7-abs(noise(k*x,k*z))
  const strata = 4.7*ridge(.073) + 1.87*ridge(.142) + .69*ridge(.31)
  const frame = ease(max((abs(x)-24)/8,(-z-18)/10))
  return local + frame*(rock + strata*ease(rock/7))
}

function axis(start: number, ...bands: [number,number][]) {
  const points = [start]
  for (const [stop,n] of bands) {
    for (let i=1; i<=n; i++) points.push(start+(stop-start)*i/n)
    start=stop
  }
  return points
}
export const gridX = axis(-224,[-68,31],[-24,40],[24,384],[68,40],[224,31])
export const gridZ = axis(-245,[-86,37],[-18,52],[12,240],[23,15],[86,18])

// Interpolate the actual terrain triangle. Roots and stone clusters
// must not float on steep banks even where the mesh gets coarser.
export function groundAt(x: number,z: number) {
  const i=gridX.findIndex(t=>t>=x), j=gridZ.findIndex(t=>t>=z)
  if (i<=0 || j<=0) throw new RangeError('Outside cove')
  const l=gridX[i-1]!, r=gridX[i]!, b=gridZ[j-1]!, t=gridZ[j]!
  const u=(x-l)/(r-l), v=(z-b)/(t-b)
  const a=terrain(r,b), c=terrain(l,t)
  return u+v<=1 ? (1-u-v)*terrain(l,b)+u*a+v*c
    : (u+v-1)*terrain(r,t)+(1-v)*a+(1-u)*c
}

export function randomStream(seed: number) {
  return (a: number,b: number) => {
    seed = (Math.imul(seed,1664525) + 1013904223) >>> 0
    return a + (b-a)*seed/4294967296
  }
}

// Shoreline obstacles and dry boulders share the same rasterization pass.
export function boulders() {
  const random = randomStream(4217)
  const stones: [number,number,number,number][] = [
    [-3.7,-1.35,1.56,-.77], [-5.37,-.63,.89,.31],
    [3.60,.28,1.04,2.17], [3.04,.92,.39,-.46],
    [-8.23,-6.08,2.84,1.24], [-9.48,-4.63,2.17,-.1],
    [-6.17,-4.76,.94,1.8], [-7.23,-2.28,.72,.5],
    [5.42,-3.44,1.69,-.42], [6.77,-4.21,2.49,2.73],
    [5.71,-.41,1.74,-2.17], [6.57,-1.65,2.05,.42],
  ]
  for (let i=0;i<73;i++) {
    const x = i%2 ? random(-19,-9) : random(7.3,17.4)
    const z = random(-10,4.25)
    if (groundAt(x,z) > -.76) stones.push([x,z,random(.58,2.5),random(-3,3)])
  }
  return stones.map(([x,z,size,yaw]) => {
    // Seat each cluster near the bottom of its footprint on the slope.
    let y = groundAt(x,z)
    for (let i=0;i<10;i++) {
      const a = i*Math.PI*.2
      y = min(y,groundAt(x+.85*size*sin(a),z+.85*size*cos(a)))
    }
    return {x, y: y-size*.046, z, size, yaw}
  })
}

export default function sea(scene: Scene) {
  scene.model('assets/nature/seabed.glb')
  scene.camera({position:[2.25,1.60,4.65],target:[-1.9,.08,-6.6],fov:51})
  scene.sun({direction:[-.19,.211,-1], intensity:1.33})
  for (const {x,y,z,size,yaw} of boulders())
    scene.model('assets/nature/stone.glb',{position:[x,y,z],size,yaw})

  const random = randomStream(413)
  function plant(name: string,x: number,z: number,size: number,sink: number) {
    const y=groundAt(x,z)
    if (y<.45) return
    scene.model('assets/nature/'+name+'.glb',{
      position:[x,y-sink,z],size,yaw:random(0,Math.PI*2),
    })
  }
  for (const [x,z,size] of [
    [-10.3,-4.75,.79],[-13,-7.06,.58],[-15,-5.41,.72],[-10.7,1.3,.85],
    [8.96,-4.62,.71],[9.83,-3.4,.96],[7.1,2.22,.68],
  ] as const) plant('pine',x,z,size,.13)
  for (let i=0;i<185;i++) {
    const x=i%2 ? random(-22,-8.5) : random(8,20)
    const z=random(-9.7,12)
    plant('pine',x,z,random(.34,.73),.19)
  }
  for (let i=0;i<330;i++) {
    const x=i%2 ? random(-60,-26) : random(26,54)
    const z=random(-70,-12)
    plant('pine',x,z,random(.1,.25),.22)
  }
  for (let i=0;i<97;i++) {
    const x=random(-18,18), z=random(8.3,22)
    plant('pine',x,z,random(.43,.91),.13)
  }
  for (let i=0;i<220;i++) {
    const x=i%2 ? random(-11,-6.7) : random(5.5,10.3)
    plant(i%13===0?'flower':i%4===0?'fern':'grass',x,random(-5,8),random(.83,2.34),.038)
  }
}
