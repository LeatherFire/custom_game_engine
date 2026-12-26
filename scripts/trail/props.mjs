// Kıyı Nöbeti · Oyuna ait sabit modeller. Three.js yalnız çevrimdışı geometri üretir.
// Yerel +Z oyuncuya bakar. Aynı iskele parçası ve korkuluklar sahnede tekrar kullanılır.
import {BoxGeometry, CylinderGeometry, TorusGeometry, SphereGeometry, Color, Box3} from 'three'
import {RoundedBoxGeometry} from 'three/examples/jsm/geometries/RoundedBoxGeometry.js'
import {crc32, deflateSync} from 'node:zlib'
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'

const pi = Math.PI
const u32 = n => { const b=Buffer.alloc(4); b.writeUInt32BE(n); return b }
function pngChunk(type, data) {
  const bytes=Buffer.concat([Buffer.from(type),data])
  return Buffer.concat([u32(data.length),bytes,u32(crc32(bytes))])
}
function wood() {
  const w=512, h=128, pixels=Buffer.alloc((3*w+1)*h)
  let seed=4017
  const noise=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/2**32)-.5
  for (let y=0;y<h;y++) {
    let v=0
    for (let x=0;x<w;x++) {
      const dx=x-178, dy=y-46
      const r=Math.hypot(dx/2.4,dy)
      const phase=y+.85*Math.sin(x/89+y/23)+dy*.48*Math.exp(-r*r/460)
      v=.89*v+noise()*7
      const f=v+noise()*12+12*Math.sin(phase*2.7)+8*Math.sin(phase*.49)
        + Math.exp(-r*r/157)*(23*Math.sin(r*2.6)-52)
      const i=y*(3*w+1)+3*x+1
      pixels[i]=199+f; pixels[i+1]=151+f; pixels[i+2]=106+f
    }
  }
  const hdr=Buffer.concat([u32(w),u32(h),Buffer.from([8,2,0,0,0])])
  return Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),pngChunk('IHDR',hdr),
    pngChunk('IDAT',deflateSync(pixels)),pngChunk('IEND',Buffer.alloc(0))])
}

// Tek düğüm, malzeme başına bir aralık. İşaretin tüm parçaları aynı seçim kimliğini alır.
function geometry(name) {
  const groups = new Map()
  function add(mesh,color,kind,x,y,z,rx=0,ry=0,rz=0) {
    mesh.rotateX(rx).rotateY(ry).rotateZ(rz).translate(x,y,z)
    if(!groups.has(kind)) groups.set(kind,{xyz:[],n:[],uv:[],rgb:[],idx:[]})
    const g=groups.get(kind), base=g.xyz.length/3
    const {position,normal,uv}=mesh.attributes
    g.xyz.push(...position.array)
    g.n.push(...normal.array)
    const tint=new Color(color)
    for(let i=0;i<position.count;i++) {
      g.rgb.push(tint.r,tint.g,tint.b)
      if (kind==='wood') g.uv.push(uv.getX(i),uv.getY(i))
    }
    const indices=mesh.index?.array
    for(let i=0;i<(indices?.length ?? position.count);i++) g.idx.push(base+(indices?indices[i]:i))
    mesh.dispose()
  }
  function box(x,y,z,w,h,d,c,k='paint',a=0) {
    add(new BoxGeometry(w,h,d),c,k,x,y,z,0,0,a)
  }
  function tube(x,y,z,r,h,c,k='metal',face=false,sides=32) {
    add(new CylinderGeometry(r,r,h,sides),c,k,x,y,z,face ? pi/2 : 0)
  }
  function file() {
    const chunks=[],bufferViews=[],accessors=[],materials=[],primitives=[]
    let bytes=0
    const view=(data,target)=>{
      const i=bufferViews.push({buffer:0,byteOffset:bytes,byteLength:data.byteLength,target})-1
      const pad=(4-data.byteLength%4)%4
      chunks.push(data,Buffer.alloc(pad))
      bytes+=data.byteLength+pad
      return i
    }
    function put(values,size,extra={}) {
      const indexed=size===1
      const array=indexed ? new Uint32Array(values) : new Float32Array(values)
      const bufferView=view(Buffer.from(array.buffer),indexed?34963:34962)
      return accessors.push({bufferView,componentType:indexed?5125:5126,
        type:indexed?'SCALAR':'VEC'+size,count:values.length/size,...extra})-1
    }
    const images=groups.has('wood') ? {images:[{bufferView:view(wood()),mimeType:'image/png'}],textures:[{source:0}]} : {}
    for(const [kind,g] of groups) {
      const bounds=new Box3().setFromArray(new Float32Array(g.xyz))
      const material=materials.push({name:kind,pbrMetallicRoughness:{
        metallicFactor:kind==='metal' ? .78 : 0,roughnessFactor:kind==='metal' ? .32 : .67,
        baseColorTexture:kind==='wood'?{index:0}:undefined},
        emissiveFactor:kind==='light'?[1,.43,.085]:undefined})-1
      const attributes={POSITION:put(g.xyz,3,{min:bounds.min.toArray(),max:bounds.max.toArray()}),
        NORMAL:put(g.n,3),COLOR_0:put(g.rgb,3)}
      if(g.uv.length) attributes.TEXCOORD_0=put(g.uv,2)
      primitives.push({attributes,indices:put(g.idx,1),material})
    }
    const doc={asset:{version:'2.0',generator:'Luma · Kıyı Nöbeti'},scene:0,
      scenes:[{nodes:[0]}],nodes:[{name,mesh:0}],meshes:[{name,primitives}],materials,...images,
      accessors,bufferViews,buffers:[{byteLength:bytes}]}
    const json=Buffer.from(JSON.stringify(doc))
    const body=Buffer.concat([json,Buffer.alloc((4-json.length%4)%4,32)])
    const header=Buffer.alloc(20),bin=Buffer.alloc(8)
    header.write('glTF');header.writeUInt32LE(2,4);header.writeUInt32LE(28+body.length+bytes,8)
    header.writeUInt32LE(body.length,12);header.write('JSON',16)
    bin.writeUInt32LE(bytes);bin.write('BIN',4)
    return Buffer.concat([header,body,bin,...chunks])
  }
  return {add,box,tube,file}
}

const brass='#e8ad64', steel='#26383f', teal='#14616a', pearl='#fff0c3', brown='#583623'
function deck() {
  const {add,tube,file}=geometry('Sedir')
  for(let i=0;i<8;i++) {
    const z=(i-3.5)*.25
    const tone=['#d6c9c5','#f4e2d6','#ead8c9','#e2dbd4','#d7d7d3'][i%5]
    add(new RoundedBoxGeometry(1.994,.081,.243,1,.008),tone,'wood',0,-.0405,z,0,i%2*pi,0)
    for(const x of [-.9,.9]) tube(x,.001,z,.016,.005,steel,'metal',false,8)
  }
  return file()
}
function rail() {
  const {tube,add,box,file}=geometry('Küpeşte')
  for (const x of [-.93,.93]) {
    tube(x,-.59,0,.068,2.74,brown,'paint',false,10)
    tube(x,.754,0,.079,.055,brass)
    tube(x,.67,0,.074,.075,teal,'paint')
    tube(x,.29,0,.072,.048,steel)
  }
  add(new RoundedBoxGeometry(1.97,.064,.097,1,.02),'#9a603d','paint',0,.61,0)
  box(0,.33,0,1.83,.026,.032,'#d4b689')
  return file()
}

function sign(i) {
  const {tube,add,box,file}=geometry(['Çam','Dalga','Güneş'][i])
  const y=1.58
  tube(0,.74,0,.095,1.48,brown,'paint',false,12)
  for(const h of [.21,.29,1.05,1.13]) tube(0,h,0,.112,.04,brass)
  tube(0,.665,0,.102,.68,teal,'paint',false,12)
  tube(0,y,0,.454,.17,steel,'metal',true,48)
  tube(0,y,.09,.436,.046,brass,'metal',true,48)
  tube(0,y,.115,.388,.02,teal,'paint',true,48)
  add(new TorusGeometry(.357,.008,6,54),brass,'metal',0,y,.137)
  for(let n=0;n<8;n++) {
    const a=n*pi/4
    tube(.412*Math.cos(a), y+.412*Math.sin(a),.118,.012,.016,steel,'metal',true,8)
  }
  if (i===0) {
    box(0,y-.015,.135,.038,.435,.02,pearl)
    for(let j=0;j<3;j++) for(const dir of [-1,1]) {
      box((.061+j*.017)*dir,y+.147-j*.119,.157,.203+j*.033,.044,.025,pearl,'paint',-dir*.81)
    }
  } else if(i===1) {
    for(const h of [-.117,0,.117]) for(let j=0;j<16;j++) {
      const a=j/16,b=(j+1)/16
      const f=t=>h+.042*Math.sin(t*2*pi)
      box(.46*((a+b)*.5-.5),y+(f(a)+f(b))*.5,.15,.043,.033,.026,pearl,'paint',Math.atan2(f(b)-f(a),.46/16))
    }
  } else {
    tube(0,y,.15,.121,.033,pearl,'paint',true)
    for(let j=0;j<12;j++) {
      const a=j*pi/6
      box(.224*Math.cos(a),y+.224*Math.sin(a),.15,.115,.032,.026,pearl,'paint',a)
    }
  }
  // En üstteki kehribar işaret uzaktan da okunur.
  tube(0,y+.469,0,.083,.082,brass)
  add(new SphereGeometry(.072,12,8),'#ffc778','light',0,y+.549,0)
  return file()
}
export function props(dir) {
  for(const [i,name] of ['pine-mark','wave-mark','sun-mark'].entries()) writeFileSync(join(dir,name+'.glb'),sign(i))
  writeFileSync(join(dir,'cedar.glb'),deck())
  writeFileSync(join(dir,'rail.glb'),rail())
}
