// node scripts/shrub.mjs · Dağ çalısı. Tüm ölçüler metre, renkler doğrusal.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {ease,field} from '../game/valley-field.ts'
import {coloredMesh,rgbaPng} from './land-image.mjs'

const {sin,cos,PI,hypot,exp,min,max,abs}=Math
let seed=763017
function random(lo,hi) {
  seed=(Math.imul(seed,1664525)+1013904223)>>>0
  return lo+(hi-lo)*seed/4294967296
}
const shift=(a,b,d=1)=>a.map((v,i)=>v+b[i]*d)
const scale=(a,d)=>a.map(v=>v*d)
const unit=a=>scale(a,1/hypot(...a))
const cross=([x,y,z],[u,v,w])=>[y*w-z*v,z*u-x*w,x*v-y*u]
const ray=(angle,radius=1,y=0)=>[cos(angle)*radius,y,sin(angle)*radius]
const part=(name,roughnessFactor)=>({positions:[],normals:[],colors:[],indices:[],
  material:{name,pbrMetallicRoughness:{metallicFactor:0,roughnessFactor}}})
const wood=part('Kabuk',.88)
const leaves=part('Dağ çalısı',.67)
Object.assign(leaves.material,{alphaMode:'MASK',alphaCutoff:.5,doubleSided:true})

// İki yaprak aynı dokuyu paylaşır. Dışarıda da yaprak rengini sürdürerek
// filtrelemede açık renkli bir saçak oluşmasını önle. RGB sRGB, alfa doğrusal.
function bladeMap(n) {
  const {noise}=field(9047521)
  const pixels=new Uint8ClampedArray(n*n*4)
  const line=d=>exp(-d*d)
  for(let j=0;j<n;j++) for(let i=0;i<n;i++) {
    const k=i<n/2?0:1
    const u=((i+.5)/n-.25-.5*k)/.22
    const v=((j+.5)/n-.04)/.92, t=max(0,min(1,v))
    const arch=sin(PI*t), mid=arch*.039*sin(6*t+2*k)
    const x=u-mid, d=abs(x)
    const tissue=noise(11*u+53*k,23*t)
    const tooth=(23+5*k)*t+.14*tissue+(x>0?.37:0)
    const scallop=tooth-Math.floor(tooth)
    const margin=.037*scallop**2+.021*noise(19*u,28*t)
    const width=arch*(.93-.05*k+.13*(.5-t)-margin)*ease((t-.013)/.14)
    const edge=max(width,.019*(1-t))-d
    const alpha=ease(.5+n*.22*edge)*ease(.5+n*.92*min(v,1-v))
    // Orta damar uçta incelir. İkincil damarlar kıvrılıp kenara doğru sönüyor.
    const spine=line(x/(.023-.017*t))
    const start=t-d*(.101+.081*d)+.006*tissue
    const phase=(9+k)*start+(x<0?.18:-.1)+.15*sin(25*start+k)
    const branch=phase-Math.round(phase)
    const vein=line(branch/(.043-.017*t))*ease(8*start)*ease(edge*6)
    const grain=noise(64*u+37*k,128*t)
    const cells=noise(32*u+8*tissue,56*t+3*grain)
    const patches=noise(3*u,7*t+k*21)
    const rim=line(edge/.035)
    const light=15*patches+11*tissue+6*grain+8*cells+5*sin(2*PI*phase)
      +53*spine+26*vein-12*rim-12*line((x-.029)/.025)
    const warm=13*patches+16*rim+13*spine
    pixels.set([175+light+warm,195+light,166+light-warm,255*alpha],4*(j*n+i))
  }
  return rgbaPng(n,pixels)
}
leaves.image=bladeMap(512)
leaves.uvs=[]

function vertex(part,p,n,c) {
  part.positions.push(...p)
  part.normals.push(...n)
  part.colors.push(...c,255)
}

// Taban ve dallar aynı merkez eğrisine bağlı. Yerel ekseni her halkaya
// taşıyarak eğri boyunca kesitin aniden dönmesini önle.
function branch(points,sides,base,tip) {
  let axis=[1,0,0]
  const stripe=Array.from({length:sides},()=>random(.73,1.18))
  points.forEach((p,k)=>{
    const t=k/(points.length-1), r=base+(tip-base)*t
    const tangent=unit(shift(points[k+1]??p,points[k-1]??p,-1))
    const side=unit(cross(tangent,axis))
    axis=cross(side,tangent)
    const start=wood.positions.length/3
    for(let i=0;i<sides;i++) {
      const a=i*2*PI/sides, n=shift(scale(axis,cos(a)),side,sin(a))
      const color=scale([25+16*t,13+12*t,6+4*t],stripe[i])
      vertex(wood,shift(p,n,r),n,color)
      if(k) {
        const u=start+i,v=start+(i+1)%sides
        wood.indices.push(u-sides,v-sides,u, v-sides,v,u)
      }
    }
  })
  const end=wood.positions.length/3-sides
  const cap=end+sides
  const normal=unit(shift(points.at(-1),points.at(-2),-1))
  for(let i=end;i<cap;i++) vertex(wood,wood.positions.slice(i*3,i*3+3),normal,[43,26,12])
  for(let i=1;i<sides-1;i++) wood.indices.push(cap,cap+i,cap+i+1)
}

// Yedi köşe yaprağın sapını, iki kavisli kenarını, orta damarını ve ucunu
// tanımlar. Uçlar olgunlaştıkça sarkar, dış sürgünler daha açık renklidir.
const faces=[[0,1,3],[0,3,2],[1,4,3],[2,3,5],[3,4,6],[3,6,5]]
function leaf(origin,angle,growth,tint) {
  const forward=unit(ray(angle,1,random(-.5,.68)+growth*.59))
  const across=ray(angle-PI/2)
  const side=unit(shift(across,cross(forward,across),random(-.85,.85)))
  const up=cross(forward,side)
  const length=random(.086,.128)*(1.16-.34*growth)
  const width=length*random(.196,.296)
  const fold=random(.21,.51), twist=random(-.21,.21)
  function edge(t,sign) {
    const height=width*(.24-fold+(t-.5)*sign*twist*3)
    const p=shift(origin,forward,t*length)
    return shift(shift(p,side,sign*width*random(.77,1)),up,height)
  }
  const points=[origin,edge(.32,-1),edge(.32,1),
    shift(shift(origin,forward,.51*length),up,.29*width),edge(.72,-1),edge(.72,1),
    shift(shift(origin,forward,length),up,(growth-.82)*width*.86)]
  const interior=Math.min(1,hypot(origin[0],origin[2])*1.6+origin[1]*.99)
  const gold=Math.max(0,growth+tint+random(-.3,.08))
  const color=scale([25+40*gold,55+44*gold,13+11*gold],(.24+.76*interior)*random(.65,1.17))
  const normals=points.map(()=>[0,0,0])
  const start=leaves.positions.length/3
  for(const [a,b,c] of faces) {
    const n=cross(shift(points[b],points[a],-1),shift(points[c],points[a],-1))
    for(const i of [a,b,c]) normals[i]=shift(normals[i],n)
    leaves.indices.push(start+a,start+b,start+c)
  }
  const light=[.49,.76,.85,1.16,.96,.92,1.12]
  points.forEach((p,i)=>vertex(leaves,p,unit(normals[i]),scale(color,light[i])))
  const center=start%2?.25:.75, span=start%4<2?.22:-.22
  for(const [u,t] of [[0,0],[-1,.32],[1,.32],[0,.51],[-1,.72],[1,.72],[0,1]]) {
    leaves.uvs.push(center+span*u,.04+.92*t)
  }
}

function shoot(base,angle,reach,rise) {
  const path=[base]
  for(let i=1;i<=3;i++) {
    const t=i/3
    path.push(shift(base,ray(angle+(1-t)*.48,reach*t,rise*t*(.43+.57*t))))
  }
  branch(path,3,.0034,.0008)
  const tint=random(-.32,.24)
  for(let i=0;i<9;i++) {
    const t=i===8 ? 3 : .39+i*.31
    const j=Math.min(2,Math.floor(t))
    const p=shift(path[j],shift(path[j+1],path[j],-1),t-j)
    leaf(p,angle+i*2.4+random(-.23,.23),i/8,tint)
  }
}

// Tek kökten farklı yüksekliklere uzanan dallar.
const root=[[0,-.12,0],[0,0,0],[.003,.052,.002],[-.008,.12,.009]]
branch(root,8,.026,.014)
for(let i=0;i<12;i++) {
  const layer=i<5?0:i<9?1:2
  const base=root[1+layer]
  const a=i*2.4+random(-.21,.21), bend=random(-.72,.72)
  const reach=[.32,.25,.116][layer]*random(.87,1.09)
  const rise=[.19,.35,.439][layer]*random(.84,1.1)
  const path=Array.from({length:6},(_,j)=>{
    const t=j/5
    return shift(base,ray(a+bend*(1-t),reach*t,rise*(t+(.05+.12*sin(i*3.7))*sin(t*PI))))
  })
  branch(path,4,.011,.0036)
  for(let j=0;j<5;j++) {
    const direction=j===4 ? a : a+(j%2?1:-1)*random(.53,1.34)
    shoot(path[[2,3,3,4,5][j]],direction,random(.084,.156),random(.063,.15))
  }
}
const triangles=(wood.indices.length+leaves.indices.length)/3
assert(triangles<5000)
assert(leaves.uvs.every(v=>v>=0 && v<=1))
const mesh=coloredMesh('Dağ çalısı',[wood,leaves])
const path='assets/nature/shrub.glb'
if(process.argv.includes('--check')) {
  assert(mesh.equals(readFileSync(path)), 'Dağ çalısı üreticiyle eşleşmiyor')
} else writeFileSync(path,mesh)
console.log('Yaprak',leaves.positions.length/21,'üçgen',triangles,'bayt',mesh.length)
