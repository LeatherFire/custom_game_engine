// Extract contact vertices from the woodland meshes. These assets only
// use flat scene roots with translation, yaw and scale. Refuse other layouts
// instead of silently sampling a different space from src/mesh.rs.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'

export function readNodes(name, nodeId, primitiveId) {
  const file = readFileSync(new URL(`../assets/nature/${name}.glb`, import.meta.url))
  assert.equal(file.toString('ascii',0,4), 'glTF')
  const end = 20 + file.readUInt32LE(12)
  const doc = JSON.parse(file.toString('utf8',20,end))
  function read(id, type) {
    const a = doc.accessors[id], view = doc.bufferViews[a.bufferView]
    const vec = type === 'VEC3'
    assert.equal(a.type,type)
    assert(vec ? a.componentType === 5126 : [5123,5125].includes(a.componentType))
    assert(view.buffer === 0 && !view.byteStride && !a.sparse && !a.normalized)
    const ArrayType = vec ? Float32Array : a.componentType === 5123 ? Uint16Array : Uint32Array
    const start = file.byteOffset + end + 8 + (view.byteOffset ?? 0) + (a.byteOffset ?? 0)
    return new ArrayType(file.buffer,start,a.count * (vec ? 3 : 1))
  }

  const roots = doc.scenes[doc.scene ?? 0].nodes
  if (nodeId !== undefined) assert(roots.includes(nodeId))
  return (nodeId === undefined ? roots : [nodeId]).map(id => {
    const node = doc.nodes[id]
    assert(!node.matrix && !node.children && !node.skin && !node.weights)
    const [tx,ty,tz] = node.translation ?? [0,0,0]
    const [sx,sy,sz] = node.scale ?? [1,1,1]
    const [qx,qy,qz,qw] = node.rotation ?? [0,0,0,1]
    assert(qx === 0 && qz === 0 && Math.abs(qy*qy + qw*qw - 1) < 1e-6)
    const c = 1 - 2*qy*qy, s = 2*qy*qw
    const vertices = [], indices = []
    const parts = doc.meshes[node.mesh].primitives
    for (const part of primitiveId === undefined ? parts : [parts[primitiveId]]) {
      assert((part.mode ?? 4) === 4 && !part.targets)
      const xyz = read(part.attributes.POSITION,'VEC3')
      const base = vertices.length
      for (const index of read(part.indices,'SCALAR')) {
        assert(index < xyz.length / 3)
        indices.push(base + index)
      }
      for (let i=0; i<xyz.length; i+=3) {
        const x = sx*xyz[i], z = sz*xyz[i+2]
        vertices.push([tx+c*x+s*z, ty+sy*xyz[i+1], tz-s*x+c*z])
      }
    }
    return {vertices, indices, origin: [tx,ty,tz]}
  })
}

const distance = ([x,,z],[u,,v]) => Math.hypot(x-u,z-v)
const rounded = x => Number(x.toFixed(6))

// A low vertex may be on a ledge above another face. Check the vertical
// ray from below against every non-edge-on triangle in this GLB node.
function checkUnderside(samples, vertices, indices) {
  for (let i=0; i<indices.length; i+=3) {
    const [ax,ay,az] = vertices[indices[i]]
    const [bx,by,bz] = vertices[indices[i+1]]
    const [cx,cy,cz] = vertices[indices[i+2]]
    const det = (bx-ax)*(cz-az)-(cx-ax)*(bz-az)
    if (Math.abs(det) < 1e-12) continue
    for (const [x,y,z] of samples) {
      const u = ((x-ax)*(cz-az)-(z-az)*(cx-ax))/det
      const v = ((z-az)*(bx-ax)-(x-ax)*(bz-az))/det
      if (u >= 0 && v >= 0 && u+v <= 1)
        assert(y <= (1-u-v)*ay + u*by + v*cy + 1e-6, 'Vertex above lower surface')
    }
  }
}

function footprint(name, {vertices,indices,origin}) {
  const points = [...new Set(indices)].map(i=>vertices[i]).sort((a,b)=>a[1]-b[1])
  const bottom = points[0][1], topPoint = points.at(-1)
  const pine = name === 'pine', stone = name === 'stone'
  // Include the six pine roots as well as the base ring. Ignore low fern
  // fronds away from the stems. Each stone is sampled independently.
  const band = (topPoint[1]-bottom) * (pine ? .02 : stone ? .2 : .055)
  const lower = points.filter(p=>p[1] <= bottom + band &&
    (name !== 'fern' || distance(p,origin) <= .1))
  assert.equal(lower[0][1],bottom)
  const samples = [lower[0]]
  // Greedy horizontal coverage, with a preference for deeper contacts.
  // Do not create synthetic samples on blades with only two base vertices.
  while (samples.length < (pine ? 16 : stone ? 12 : 5)) {
    let best, score = 0
    for (const p of lower) {
      const gap = Math.min(...samples.map(q=>distance(p,q)))
      const value = gap * (1 - (pine ? .12 : .65)*(p[1]-bottom)/band)
      if (value > score) { best=p; score=value }
    }
    if (!best) break
    samples.push(best)
  }
  assert(samples.length >= 2)
  checkUnderside(samples,vertices,indices)
  const mean = axis => samples.reduce((x,p)=>x+p[axis],0) / samples.length
  const centre = [mean(0),0,mean(2)]
  const radius = Math.max(...samples.map(p=>distance(p,centre)))
  return { topPoint:topPoint.map(rounded), bottom:rounded(bottom), radius:rounded(radius),
    points:samples.map(p=>p.map(rounded)) }
}

if (import.meta.main) {
  const names = ['pine','stone','grass','fern','flower']
  const data = names.map(name=>{
    const parts = readNodes(name).map(node=>footprint(name,node))
    return `  ${name}: [\n${parts.map(p=>'    '+JSON.stringify(p)+',').join('\n')}\n  ],`
  })
  const result = `// Generated by node scripts/footprint.mjs. One group per referenced GLB node.
// Model-space [x,y,z] in metres, lowest point first. Radius encloses samples
// around their XZ mean. The highest vertex includes foliage.
export type Footprint = {
  topPoint: [number, number, number]
  bottom: number
  radius: number
  points: [number, number, number][]
}
export const footprints: Record<'pine'|'stone'|'grass'|'fern'|'flower', Footprint[]> = {
${data.join('\n')}
}
`
  const target = new URL('../game/footprints.ts',import.meta.url)
  if (process.argv.includes('--check')) {
    assert(readFileSync(target,'utf8') === result, 'Run node scripts/footprint.mjs')
  } else writeFileSync(target,result)
}
