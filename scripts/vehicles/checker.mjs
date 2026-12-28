// Original metric test surface. The editor, Metal and WebGPU read the same
// indexed glTF, including a small periodic albedo. One collider, no tile seams.
import {meshFile,png} from '../mesh-kit.mjs'

export const span=8192
const repeat=4
function pattern(n){
  const rgb=new Uint8Array(n*n*3)
  const edge=(x,size)=>Math.abs(x-Math.round(x/size)*size)
  for(let j=0;j<n;j++)for(let i=0;i<n;i++){
    const x=(i+.5)*repeat/n,z=(j+.5)*repeat/n
    const a=edge(x,1),b=edge(z,1)
    const dark=(Math.floor(x/2)+Math.floor(z/2))%2
    const tile=dark?104:137
    const line=Math.min(a,b)<.006
    const cross=Math.min(a,b)<.009 && Math.max(a,b)<.065
    const c=cross?195:line?tile+17:tile
    rgb.set([c-3,c,c+4],3*(i+j*n))
  }
  return png(n,rgb)
}
export function checker(){
  const file=meshFile('Luma · Metric grid')
  const b=file.material('Graphite · 2 m',[1,1,1],0,.73)
  const h=span/2
  for(const [x,z] of [[-h,h],[h,h],[h,-h],[-h,-h]]){
    b.p.push(x,.125,z)
    b.n.push(0,1,0)
    b.uv.push(x/repeat,z/repeat)
  }
  b.idx.push(0,1,2,0,2,3)
  file.doc.materials[0].pbrMetallicRoughness.baseColorTexture={index:0}
  return file.encode({explicit:true,finish:({doc,view})=>{
    doc.asset.copyright='Luma · MPL-2.0'
    doc.textures.push({source:0})
    doc.images.push({bufferView:view(pattern(512)),mimeType:'image/png'})
  }})
}
