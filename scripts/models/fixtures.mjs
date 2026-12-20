// Bilinen üç köşe. Test başına tek bir kusur. Üçüncü taraf dosyaları değiştirilmez.
export function fixtures() {
  const positions = new Float32Array([-1,0,0, 1,0,0, 0,1,0, 0,0, 1,0, 0,1])
  const base = {
    asset:{version:'2.0'}, scene:0, scenes:[{nodes:[0]}], nodes:[{name:'Pano',mesh:0}],
    meshes:[{primitives:[{attributes:{POSITION:0,TEXCOORD_0:1},material:0}]}],
    materials:[{name:'Yüzey',pbrMetallicRoughness:{baseColorTexture:{index:0}}}],
    textures:[{source:0}],
    images:[{uri:'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII='}],
    buffers:[{uri:'data:application/octet-stream;base64,'+Buffer.from(positions.buffer).toString('base64'),byteLength:60}],
    bufferViews:[{buffer:0,byteLength:36,target:34962},{buffer:0,byteOffset:36,byteLength:24,target:34962}],
    accessors:[{bufferView:0,componentType:5126,count:3,type:'VEC3',min:[-1,0,0],max:[1,1,0]},
      {bufferView:1,componentType:5126,count:3,type:'VEC2'}]
  }
  const samples = []
  function add(id,name,code,mutate) {
    const data=structuredClone(base)
    mutate(data)
    samples.push({id,name,code,bytes:Buffer.from(JSON.stringify(data))})
  }
  add('missing','Eksik doku','RESOURCE_MISSING',d=>{d.images[0].uri='missing.png'})
  add('index','Geçersiz malzeme indisi','INVALID_INDEX',d=>{d.meshes[0].primitives[0].material=42})
  add('required','Zorunlu uzantı','UNSUPPORTED_REQUIRED_EXTENSION',d=>{
    d.extensionsUsed=d.extensionsRequired=['KHR_materials_unlit']
    d.materials[0].extensions={KHR_materials_unlit:{}}
  })
  add('corrupt','Hasarlı PNG','TEXTURE_DECODE',d=>{d.images[0].uri='data:image/png;base64,AAECAw=='})
  return samples
}
