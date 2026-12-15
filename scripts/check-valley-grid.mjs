// Offline verification. Read the actual GLB, including its topology, rather
// than inferring a watertight mesh from the height function alone.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {bake} from './valley-land.mjs'
import {field,sample,tileCells as side,valleySeed,xs,zs} from '../game/valley-field.ts'

const hash = bytes => createHash('sha256').update(bytes).digest('hex')
const triangles = (xs.length-1)*(zs.length-1)*2
function decode(file) {
  const end = file.readUInt32LE(12)+20
  const doc = JSON.parse(file.subarray(20,end))
  const bin = file.subarray(end+8)
  const prim = doc.meshes[0].primitives[0]
  function buffer(id) {
    const v = doc.bufferViews[doc.accessors[id].bufferView]
    return bin.subarray(v.byteOffset,v.byteOffset+v.byteLength)
  }
  const {POSITION,NORMAL}=prim.attributes
  const positions = buffer(POSITION), normals=buffer(NORMAL)
  return {doc, bin, positions, normals, indices:buffer(prim.indices)}
}
function rebuild(seed) {
  const start=performance.now()
  const file=bake(seed)(2*side*side)
  const elapsed=performance.now()-start
  const {positions,normals}=decode(file)
  console.log([seed,elapsed.toFixed(3),hash(positions),hash(normals)].join('\t'))
  return {positions,normals}
}
console.log('seed\tbuild_ms\tpositions_sha256\tnormals_sha256')
const a = rebuild(valleySeed), b = rebuild(valleySeed), other = rebuild(valleySeed+1)
const tiled = decode(readFileSync('assets/nature/valley.glb'))
const single = decode(readFileSync('.tools/valley/single.glb'))
for(const channel of ['positions','normals']) {
  assert(a[channel].equals(b[channel]))
  assert(a[channel].equals(tiled[channel]))
  assert(!a[channel].equals(other[channel]))
}
assert(tiled.bin.equals(single.bin))
assert.equal(tiled.doc.asset.extras.seed,valleySeed)
assert.equal(single.doc.nodes[0].extensions.LUMA_terrain.trianglesPerTile,triangles)
assert.equal(tiled.doc.nodes[0].extensions.LUMA_terrain.trianglesPerTile,2*side*side)
single.doc.nodes[0].extensions.LUMA_terrain.trianglesPerTile=2*side*side
assert.deepEqual(single.doc,tiled.doc)
const p = new Float32Array(tiled.positions.buffer,tiled.positions.byteOffset,tiled.positions.length/4)
const n = new Float32Array(tiled.normals.buffer,tiled.normals.byteOffset,tiled.normals.length/4)
const indices = new Uint32Array(tiled.indices.buffer,tiled.indices.byteOffset,tiled.indices.length/4)
assert.equal(indices.length,triangles*3)
const nx=(xs.length-1)/side, nz=(zs.length-1)/side
const uses=new Uint8Array(p.length/3)
let cursor=0
for(let tz=0;tz<nz;tz++) for(let tx=0;tx<nx;tx++) {
  const ids=new Set()
  for(let z=tz*side;z<(tz+1)*side;z++) for(let x=tx*side;x<(tx+1)*side;x++) {
    const first=z*xs.length+x, next=first+xs.length
    for(const expected of [first,next,first+1,first+1,next,next+1]) {
      const id=indices[cursor++]
      assert.equal(id,expected)
      ids.add(id)
    }
  }
  assert.equal(ids.size,(side+1)**2)
  for(const id of ids) uses[id]++
}
assert.equal(cursor,indices.length)
const {height}=field(valleySeed)
let edge=0, corner=0, maxError=0
for(let j=0;j<zs.length;j++) for(let i=0;i<xs.length;i++) {
  const id=j*xs.length+i
  const share=(i>0 && i<nx*side && i%side===0 ? 2 : 1)*(j>0 && j<nz*side && j%side===0 ? 2 : 1)
  assert.equal(uses[id],share)
  assert.equal(p[3*id],xs[i])
  assert.equal(p[3*id+2],zs[j])
  assert(Math.abs(Math.hypot(n[3*id],n[3*id+1],n[3*id+2])-1)<1e-6 && n[3*id+1]>0)
  if(share===1) continue
  if(share===4) corner++
  else edge++
  maxError=Math.max(maxError,Math.abs(sample(height,xs[i],zs[j])-p[3*id+1]))
}
assert(maxError<1e-6)
assert.throws(()=>sample(height,xs[0]-1,0),RangeError)
console.log('tiles',nx*nz,'vertices',uses.length,'triangles',triangles,'shared_by_2',edge,
  'shared_by_4',corner,'max_boundary_error_m',maxError,'shared_binary_sha256',hash(tiled.bin))
