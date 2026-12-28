import {lettering} from './lettering.mjs'
import {builder} from '../interiors/geometry.mjs'
import {noise,png} from '../mesh-kit.mjs'
import {needles} from './pines.mjs'

export const paint={
  'amber-seat':['fa8b24',.1,.58],bucket:['183a55',.04,.59],charcoal:['2a3540',.26,.53],tinted:['24506a',.58,.175,'coat'],
  shell:['f6f1df',.28,.28,'coat'],glass:['14212b',.62,.12,'coat'],
  rubber:['242426',0,.86],seal:['12151a',.03,.72],trim:['31363a',.41,.46],
  dark:['171c20',.72,.33],rim:['48464a',.79,.29],
  silver:['8e9191',.75,.32],steel:['4b555b',.66,.43],
  brake:['7f0710',.3,.22,[1,.012,.002]],amber:['f39723',.3,.25,[1,.35,.036]],
  lamp:['dfedff',.22,.12,[.81,.93,1]],road:['90908e',0,.86],white:['f3ede3',.04,.68],
  red:['d9381b',.18,.43],blue:['05658c',.37,.37],line:['f1b231',.04,.66],
  cone:['fd5323',.1,.56],concrete:['bcb6a4',0,.95],
  turf:['65703c',0,.96],pale:['a2a368',0,.93],
  fence:['909294',.72,.51],fascia:['14202b',.28,.41],oxide:['c33a14',.35,.42],
  signal:['ed5820',.22,.355],panel:['1f3344',.44,.4],shadow:['12171a',.2,.45],
}
const linear=s=>s.match(/../g).map(hex=>(parseInt(hex,16)/255)**2.2)
function material(file,key) {
  if(['asphalt','gravel','slab','wet','ballast','soil'].includes(key)){
    const wet=key==='wet',brick=key==='slab',soil=key==='soil'
    const gravel=key==='gravel'||key==='ballast'
    const tex=file.mapped(key,512,gravel?1.1:brick?.29:.44,(u,v,d)=>{
      const p=noise(u,v,5),f=noise(u,v,33),n=noise(u,v,131)
      const groove=Math.abs(noise(u,v,4,3)-.55)
      const grain=(d*.62+n*.38-.49)
      const crack=(brick||soil||gravel)?0:(groove<.003?.173:groove<.006?.084:0)*Math.max(0,1.5*f-.37)
      const value=1+(soil?.61:.52)*grain+.14*(f-.5)+.2*(p-.5)-crack
      const col=soil?[128,126,77]:gravel?key==='ballast'?[141,131,116]:[174,133,83]:brick?[164,160,151]:wet?[55,61,68]:[70,71,73]
      const h=grain*.79+f*.13+p*.23-crack*1.8
      return [col.map(x=>x*value),wet?.14+.23*p+.04*grain:Math.min(1,.73+.24*grain+.145*f),0,wet?.4*h:h,.93+.08*grain-crack]
    })
    tex.tile=gravel?2.1:5.3
    return tex
  }
  if(key==='kerb'||key==='painted'||key==='aggregate'){
    const stone=key==='aggregate',road=key==='kerb'
    const b=file.mapped(key,256,stone?.91:.55,(u,v,d)=>{
      const grain=noise(u,v,117),fleck=noise(u,v,66)
      const stain=noise(u,v,8,4), wear=noise(u,v,5,52)
      const runoff=noise(u,v,53,7)
      const pit=Math.max(0,.39-.53*grain-.35*fleck-.32*d)
      const score=1-Math.min(1,Math.abs(noise(u,v,3,36)-.56)*19)
      const gouge=score*Math.max(0,noise(u,v,6)-.41)
      const grit=(grain-.5)*.44+(d-.5)*.63+.34*(fleck-.5)
      const scrape=Math.max(0,(wear*.66+stain*.51-.64)*2)*(.34+.76*d)
      const dirt=(.5-runoff)*.24+(.5-stain)*.26
      const stainDepth=stone?.97:road?.59:.38
      const dark=stainDepth*(.15+dirt+.35*grit+pit)+scrape*(stone?.17:.46)+gouge*.48
      const value=Math.max(.145,1-dark)
      const rgb=stone?[171,163,149]:[240,237,227]
      return [rgb.map(c=>c*value),Math.min(1,(stone?.85:road?.73:.44)+.24*grain-.06*d+.23*scrape),0,
        grit*stainDepth-pit*.73-.21*scrape-.39*gouge,1-pit*.44]
    })
    b.tile=stone?2.24:1.49
    return b
  }
  if(key==='bark'||key==='mulch'){
    const bark=key==='bark'
    const b=file.mapped(key,256,bark?1.34:.77,(u,v,d)=>{
      const offset=u+.053*noise(u,v,7,3)+.012*noise(u,v,17,8)
      const a=noise(offset,v,bark?31:14,bark?6:14)
      const f=noise(offset,v,bark?84:51,bark?26:54)
      const g=noise(u,v,124,bark?61:128)
      const crack=bark?Math.max(0,.19-Math.abs(a-.4+.23*(f-.5)))*2.5:0
      const height=.34*a+.17*f+.23*g+.26*d-crack
      const shade=.49+.94*height+.43*(d-.5)
      const c=bark?[81,70,59]:[104+29*f,113+18*a,74-21*g]
      return [c.map(k=>k*shade),.79+.17*a,0,height,.78+.22*height]
    })
    b.tile=bark?2.6:5.3
    return b
  }
  if(key==='chain'){
    const b=file.material('Diamond mesh',[1,1,1],.43,.66)
    const m=file.doc.materials[b.material]
    m.doubleSided=true
    m.alphaMode='MASK'
    m.alphaCutoff=.32
    m.pbrMetallicRoughness.baseColorTexture={index:0}
    return b
  }
  if(key==='foliage'){
    const b=file.material('White pine',[1,1,1],0,.96)
    const m=file.doc.materials[b.material]
    m.alphaMode='MASK'
    m.doubleSided=true
    m.alphaCutoff=.426
    m.pbrMetallicRoughness.baseColorTexture={index:file.doc.textures.length}
    return b
  }
  const [c,m,r,option]=paint[key]
  const batch=file.material(key,linear(c),m,r,option==='coat'?{KHR_materials_clearcoat:{
    clearcoatFactor:.85,clearcoatRoughnessFactor:.15}}:undefined)
  batch.tile=1
  if(option==='coat')file.doc.extensionsUsed=[...new Set([...(file.doc.extensionsUsed??[]),'KHR_materials_clearcoat'])]
  if(Array.isArray(option))file.doc.materials[batch.material].emissiveFactor=option
  return batch
}
export function model(name,make) {
  const g=builder(name,material)
  g.text=lettering(g)
  make(g)
  return g.file.encode({explicit:true,finish:({doc,view})=>{
    if(doc.materials.some(m=>m.name==='White pine')){
      const source=doc.images.push({bufferView:view(needles()),mimeType:'image/png'})-1
      const index=doc.textures.push({source})-1
      if(doc.materials.find(m=>m.name==='White pine').pbrMetallicRoughness.baseColorTexture.index!==index)
        throw Error("Unexpected tree atlas binding")
    }
    if(doc.materials.some(m=>m.name==='Diamond mesh')){
      if(doc.textures.length)throw Error("Unexpected wire atlas binding")
      const n=256,rgb=new Uint8ClampedArray(n*n*4)
      for(let y=0;y<n;y++)for(let x=0;x<n;x++){
        const a=Math.abs((x+y)%64-32),b=Math.abs((x-y+256)%64-32)
        const fade=Math.min(1,Math.max(0,3.1-Math.min(a,b)))
        const c=a<b?119:83
        rgb.set([c,c+6,c+11,fade*255],4*(y*n+x))
      }
      doc.images.push({bufferView:view(png(n,rgb)),mimeType:'image/png'})
      doc.textures.push({source:0})
    }
    doc.asset.copyright='Original Luma geometry and materials. MPL-2.0. See LICENSE.md.'
  }})
}
