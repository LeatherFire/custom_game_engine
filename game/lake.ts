import type { Scene } from '../ts/engine'

const { sin, cos, abs, min, max, hypot, exp, floor } = Math
const bell = (x: number, z: number) => exp(-x*x - z*z)
const ridge = (u: number, v: number) => 1 - 2*abs(noise(u, v))
const slope = (v: number) => {
  const t = max(0, min(1, v))
  return t*t*(3 - 2*t)
}

function hash(x: number, z: number) {
  let h = Math.imul(x, 73856093) ^ Math.imul(z, 19349663)
  h = Math.imul(h ^ (h >>> 16), 0x45d9f3b)
  return ((h ^ (h >>> 16)) >>> 0) / 2147483648 - 1
}

function noise(x: number, z: number) {
  const i = floor(x), j = floor(z), tx = slope(x - i), tz = slope(z - j)
  const a = (1 - tx) * hash(i, j) + tx * hash(i + 1, j)
  const b = (1 - tx) * hash(i, j+1) + tx * hash(i + 1, j+1)
  return a + tz * (b-a)
}

// Shared with scripts/lake-land.mjs. The two tree-covered points give the
// view overlapping shorelines and break up the curve of the basin.
export function lakeHeight(x: number, z: number) {
  const r = hypot(x * 1.12, z)
  const bank = r - 25 + 1.75*sin(.28*x)*cos(.32*z) + .78*sin(.64*x + .42*z)
    + .8 * bell(x/3.7, (z-25)/3)
    + 10.8 * bell((x-15)/6, (z-14)/6.5)
    + 11.9 * bell((x+14)/7, (z-4)/8)
    + 7.6 * bell((x-11)/8, (z+13)/5)
  const gravel = .041*noise(1.68*x, 1.68*z) + .088*noise(.85*x, .85*z)
  if (bank < 0) return max(-5, .125*bank - .037*bank*bank) + gravel
  const rise = slope(bank/8) * (1 - bell(x/6, (z-29)/5))
  const valley = 1 - .75*bell((x+14)/20, (z+51)/26)
  const wood = max(.1*bank, .23*bank + 1.3*noise(x*.14, z*.14) + 2.4*noise(x*.06, z*.06))
  const shore = gravel + (1-rise)*bank*.15 + rise*wood*valley
  if (r <= 55) return shore
  const peaks = 35*bell((x-43)/42, (z+123)/20) + 26*bell((x+70)/45, (z+91)/26)
    + 33*bell((x+18)/45, (z+184)/24)
  const u = x + .39*z + 2*noise(x*.17, z*.12)
  const rock = 9*noise(x*.04, z*.034) + 5*ridge(.095*u,z*.096)
    + 3*ridge(.22*u,z*.18) + 1.35*ridge(.48*u,z*.36) + .64*noise(1.26*x,1.31*z)
  const crags = max(3, 5 + peaks + rock)
  return shore + slope((r - 55)/50) * (crags - wood*valley)
}

// Preserve 14 cm detail near the shore with coarser mountain silhouettes.
function axis(start: number, ...bands: [number, number][]) {
  const points = [start]
  for (const [stop,n] of bands) {
    for (let i=1; i<=n; i++) points.push(start + (stop-start)*i/n)
    start = stop
  }
  return points
}
export const gridX = axis(-210, [-40,39], [-6,42], [6,88], [40,42], [210,39])
export const gridZ = axis(-235, [-41,71], [16,74], [29,88], [46,14], [115,12])
export const mountainRow = gridZ.findIndex(z => z >= -95)

// Match the actual triangle under each object. On distant ridges the
// continuous height field can differ from the mesh by over a metre.
export function groundAt(x: number, z: number) {
  const i = gridX.findIndex(t => t >= x), j = gridZ.findIndex(t => t >= z)
  if (i <= 0 || j <= mountainRow) throw new RangeError('Outside the lake placement grid')
  const l = gridX[i-1]!, r = gridX[i]!, b = gridZ[j-1]!, t = gridZ[j]!
  const u = (x-l)/(r-l), v = (z-b)/(t-b)
  const a = lakeHeight(r,b), c = lakeHeight(l,t)
  return u+v <= 1 ? (1-u-v)*lakeHeight(l,b) + u*a + v*c
    : (u+v-1)*lakeHeight(r,t) + (1-v)*a + (1-u)*c
}

export default function lake(scene: Scene) {
  let seed = 0x7e33
  const between = (a: number, b: number) => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0
    return a + (b-a) * (seed / 4294967296)
  }
  function place(name: string, x: number, z: number, size: number, sink = 0) {
    scene.model('assets/nature/' + name + '.glb', {
      position: [x, groundAt(x,z) - sink, z], size, yaw: between(0, 2*Math.PI),
    })
  }

  scene.model('assets/nature/lakebed.glb')
  scene.camera({ position: [0, 1.72, 29.1], target: [0, .9, 16], fov: 46 })
  // Aim through the saddle so the sun's reflection falls in open water
  // between the two clusters of foreground rocks.
  scene.sun({ direction: [-.24, .245, -1], intensity: 1.12 })

  // A few old trees framing the shore and the two rocky promontories.
  for (const [x,z,size] of [
    [-2.3, 25.95, 1.23], [2.9, 25.4, .97], [3.7, 25.85, 1.16],
    [-5.1, 25.75, .89], [6.4, 25.6, .92],
    [12.7, 14.6, .54], [14.15, 15.4, .73], [15.4, 16.1, .59],
    [-12.4, 4, .78], [-13.9, 5.7, .96], [-15.3, 4.5, .71],
  ] as const) {
    if (lakeHeight(x,z) > 0) place('pine',x,z,size,.06)
  }

  // Vary age in groups. Leave a notch in the far treeline to reveal the
  // cool ridges beyond the lake between the two stands of sunlit pines.
  for (let i=0; i<310; i++) {
    const a = between(-Math.PI, Math.PI)
    const radius = between(24.6, 43)
    const x = .89*radius*sin(a), z = radius*cos(a)
    if (lakeHeight(x,z) < .12 || (z > 23 && abs(x) < 6.8)) continue
    const gap = .55*bell((x+9)/9, (z+30)/17)
    const age = .83 + .22*cos(.31*x + .33*z) - gap
    place('pine', x,z, between(.46, .94)*age, .17)
  }
  for (let i=0; i<230; i++) {
    const z = between(-84, -37)
    const x = between(-.82, .82)*(29-z)
    place('pine', x,z, between(.19,.52), .18)
  }

  for (const [x,z,size] of [
    [-2.2,25.3,.86], [-1.38,24.7,.59], [2.32,24.25,1.24], [.95,24.72,.21],
    [2.85,22.8,.85], [-4.6,21.7,1.41], [-5.5,23.4,1.78],
    [10.9,14.5,1.46], [11.85,14.75,2.1], [-11.7,4.2,1.62], [-12.2,5.4,1.04],
  ] as const) place('stone', x,z, size, .15*size)
  for (let i=0; i<48; i++) {
    const a = between(-2.58, 2.58)
    const r = between(23.4, 27.2)
    const x = .89*r*sin(a), z = -r*cos(a)
    if (lakeHeight(x,z) > -.6) place('stone', x,z, between(.64,2.3), .21)
  }

  // Reeds wrap the banks without crossing the narrow opening to the water.
  for (let i=0; i<150; i++) {
    const x = between(-5,5), z = between(23.2,26.85)
    if (abs(x) < .95 || lakeHeight(x,z) < .01) continue
    place(i % 3 ? 'grass' : 'fern', x,z, between(.84,2.1), .025)
  }
  for (let i=0; i<65; i++) {
    const x = between(-3,3), z = between(24.4,26.5)
    if (abs(x) < 1.25 || lakeHeight(x,z) < .07) continue
    place('flower', x,z, between(.87,1.74), .02)
  }
}
