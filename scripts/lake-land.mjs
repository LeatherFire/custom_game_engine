// Run with Node 25 from the project root. Reuse the CC0 Forest Ground 04
// PBR maps in floor.glb. Geometry, vertex tints and gravel are original.
import { readFileSync, writeFileSync } from 'node:fs'
import { lakeHeight, groundAt, gridX as X, gridZ as Z, mountainRow as divide } from '../game/lake.ts'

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
  asset: {version: '2.0', generator: 'Luma forest lake'},
  scene: 0, scenes: [{nodes: [0,1]}],
  nodes: [
    {mesh: 0, name: 'Lake basin'},
    {name: 'LumaLake', translation: [0,0,0], scale: [32,1,32]},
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
  mesh.primitives.push({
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
  const h = lakeHeight(x,z)
  if (h < 16 || z >= Z[divide]-1) return h
  const nearby = .25*(lakeHeight(x-1.25,z)+lakeHeight(x+1.25,z)
    + lakeHeight(x,z-1.1)+lakeHeight(x,z+1.1))
  return h - .76*clamp((h-16)/4)*max(0,h-nearby-.2)
}
function generateTerrain(mountains) {
  const positions = [], normals = [], colors = [], texcoords = [], indices = []
  const rows = mountains ? mountainZ : Z.slice(divide)
  const height = mountains ? crest : lakeHeight
  for (const [j,z] of rows.entries()) {
    const blend = clamp((Z[divide]-z)/9)
    for (const [i,originalX] of X.entries()) {
      const x = originalX + blend*(mountainX(i)-originalX)
      const y = height(x,z)
      const [width, , depth] = doc.nodes[1].scale
      if (y <= 0 && (Math.abs(x) >= width || Math.abs(z) >= depth)) {
        throw new Error('Lake basin extends outside the water plane')
      }
      const e = mountains ? .28 : .4*min(3, (X[i+1] ?? x+3)-x, (rows[j+1] ?? z+3)-z)
      const normal = unit([height(x-e,z)-height(x+e,z), 2*e,
        height(x,z-e)-height(x,z+e)])
      positions.push(x,y,z)
      normals.push(...normal)
      texcoords.push(.42*x + .07*cos(.76*z), .42*z + .083*sin(1.1*x))

      // Olive ground on the wooded slopes, cooler exposed stone on the peaks.
      const rock = clamp((y - 9) / 12 + (1 - normal[1]) * 1.4)
      const moss = clamp((y + .12) * 1.15) * (1-rock)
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
    const x = pick()*6.4, z = 22.2 + pick()*3.6
    const y = groundAt(x,z)
    if (y < -1.3 || y > .26) continue
    const scale = .024 + .126*random()**3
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

generateTerrain(false)
generateTerrain(true)
generateGravel()
doc.buffers.push({byteLength: offset})
const json = Buffer.from(JSON.stringify(doc))
const text = Buffer.concat([json, Buffer.alloc(-json.length & 3, 32)])
const u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b }
const file = Buffer.concat([Buffer.from('glTF'),u32(2),u32(28+text.length+offset),
  u32(text.length),Buffer.from('JSON'),text,u32(offset),Buffer.from('BIN\0'), ...blocks])
writeFileSync('assets/nature/lakebed.glb', file)
