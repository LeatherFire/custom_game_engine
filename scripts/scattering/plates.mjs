// M06-C · Aynı ön yüz, kamera ve UV'ler. Hacimli örneğin altı yüzü kapalı.
// Yaprak/portakal adını veya dokularını taklit eden bir test malzemesi gerekmez.
import {rgbaPng} from '../land-image.mjs'

export const samples = phase => phase==='scatter' ? ['thin','wedge'] : ['plain','zero','thin','wedge','orange','plant']
export const lights = ['front','back']
export const extension = 'KHR_materials_diffuse_transmission'

export function plate(id) {
  const solid = id === 'wedge'
  const material = {
    name:id, doubleSided:!solid,
    pbrMetallicRoughness:{baseColorFactor:[0.48,0.48,0.48,1],metallicFactor:0,roughnessFactor:0.9},
  }
  const doc = {
    asset:{version:'2.0',generator:'Luma M06-C'}, scene:0, scenes:[{nodes:[0]}],
    nodes:[{name:'Levha',mesh:0}], materials:[material],
    meshes:[{primitives:[{material:0,attributes:{POSITION:0,NORMAL:1,TEXCOORD_0:2}}]}],
  }
  const width = 1.32, low = 0.4, high = 2.1
  const points = [[-width,low,0],[width,low,0],[width,high,0],[-width,high,0]]
  const positions = [], normals = [], uvs = []
  function face(indices,normal) {
    for (const i of [0,1,2,0,2,3]) {
      const p = points[indices[i]]
      positions.push(...p)
      normals.push(...normal)
      uvs.push((p[0]+width)/(2*width),(high-p[1])/(high-low))
    }
  }
  face([0,1,2,3],[0,0,1])
  if (solid) {
    // Gerçek kalınlık solda 20 mm, sağda 400 mm. G dokusu da aynı rampadır.
    points.push(...points.map(([x,y])=>[x,y,x<0?-0.02:-0.4]))
    const slope = 0.38/(2*width), inv = 1/Math.hypot(slope,1)
    face([5,4,7,6],[-slope*inv,0,-inv])
    face([4,0,3,7],[-1,0,0])
    face([1,5,6,2],[1,0,0])
    face([4,5,1,0],[0,-1,0])
    face([3,2,6,7],[0,1,0])
  }
  const count = positions.length/3
  const data = Buffer.from(Float32Array.from([...positions,...normals,...uvs]).buffer)
  doc.buffers = [{byteLength:data.length,uri:'data:application/octet-stream;base64,'+data.toString('base64')}]
  doc.bufferViews = [0,3,6].map((offset,i)=>({buffer:0,byteOffset:4*count*offset,byteLength:4*count*(i===2?2:3),target:34962}))
  doc.accessors = [0,1,2].map(bufferView=>({bufferView,componentType:5126,count,type:bufferView===2?'VEC2':'VEC3'}))
  const extreme = f => [0,1,2].map(i=>Math.fround(f(...points.map(p=>p[i]))))
  Object.assign(doc.accessors[0],{min:extreme(Math.min),max:extreme(Math.max)})

  function texture(pixel) {
    const n = 96, pixels = Buffer.alloc(n*n*4)
    for (let y=0;y<n;y++) for (let x=0;x<n;x++) {
      pixels.set(pixel((x+0.5)/n,(y+0.5)/n),4*(y*n+x))
    }
    const source = (doc.images??=[]).push({uri:'data:image/png;base64,'+rgbaPng(n,pixels).toString('base64')})-1
    const index = (doc.textures??=[]).push({source})-1
    return {index}
  }
  if (id !== 'plain') {
    const scatter = {diffuseTransmissionFactor:id==='zero'?0:0.85}
    material.extensions = {[extension]:scatter}
    if (solid) {
      material.extensions.KHR_materials_volume = {
        thicknessFactor:0.4, thicknessTexture:texture(u=>[0,Math.round(255*(0.05+0.95*u)),255,255]),
        attenuationDistance:0.15, attenuationColor:[0.72,0.18,0.02],
      }
    } else {
      // Miktar dokusunda RGB, renk dokusunda A bilerek sıfırdır.
      scatter.diffuseTransmissionTexture = texture(u=>[0,0,0,[0,128,255][Math.floor(3*u)]])
      scatter.diffuseTransmissionColorTexture = texture((u,v)=>v<0.5?[255,255,255,0]:[255,86,23,0])
    }
    doc.extensionsUsed = Object.keys(material.extensions)
  }
  return Buffer.from(JSON.stringify(doc))
}
