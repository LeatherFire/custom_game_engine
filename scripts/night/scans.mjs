// Optional offline rebuild of CC0 texture sets and props.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {clamp} from './craft.mjs'
import {decode,jpeg,source} from './scan-codec.mjs'

// Convert photographed values to a neutral tintable base and preserve
// the correlation of height, wear, gloss and dirt. All dimensions in texels.
const layout={
  cast:    ['scuffed_cement',1024,208,1.55,.678,.5,1.18],
  seal:    ['painted_concrete_02',1024,206,2.51,.394,.87,1.15],
  slate:   ['smooth_concrete_floor',1024,210,1.56,.293,1.37,1.685],
  coating: ['blue_metal_plate',1024,213,1.24,.453,1.02,1.45],
  brushed: ['metal_plate_02',768,221,1.13,.381,.64,.79],
  twill:   ['denim_fabric_05',768,218,1.39,.79,.94,1.27],
  terry:   ['knitted_fleece',768,211,1.18,.769,1.,1.12],
  hide:    ['brown_leather',768,216,.97,.379,.61,.74]
}
const byte=x=>Math.min(255,Math.max(0,Math.round(x)))
function mean(map) {
  const m=[0,0,0]
  for(let i=0;i<map.length;i++)m[i%3]+=map[i]
  return m.map(x=>x*3/map.length)
}
export function scans(write) {
  for(const [name,[id,n,key,gain,rough,strength,relief]] of Object.entries(layout)){
    const [color,orm,normal]=['','_arm','_nor_gl'].map(s=>decode(source(id,id+s+'.jpg'),n))
    const [r,g,b]=mean(color),[,finish]=mean(orm)
    for(let i=0;i<color.length;i+=3) {
      const dl=.221*(color[i]-r)+.704*(color[i+1]-g)+.075*(color[i+2]-b)
      let v=key+gain*dl
      const metal=name==='brushed'||name==='coating'
      const wear=metal?clamp((Math.abs(dl)-18)*.052)*clamp((238-orm[i])*.132):0
      const mark=name==='slate'?-.0058*dl:metal?.0016*dl:0
      v-=61*wear
      color[i]=byte(v+(.08*(color[i]-r)))
      color[i+1]=byte(v)
      color[i+2]=byte(v+(.08*(color[i+2]-b)))
      orm[i]=byte(255-.57*(255-orm[i]))
      orm[i+1]=byte(255*clamp(rough+mark-.14*wear)+(orm[i+1]-finish)*strength)
      orm[i+2]=name==='brushed'?byte(orm[i+2]):name==='coating'?byte(27+222*wear):name==='slate'?19:0
      const x=(normal[i]-127.5)*relief,y=(normal[i+1]-127.5)*relief,z=normal[i+2]-127.5
      const s=127.5/Math.max(.01,Math.hypot(x,y,z))
      normal[i]=byte(127.5+x*s)
      normal[i+1]=byte(127.5+y*s)
      normal[i+2]=byte(127.5+z*s)
    }
    for(const [key,map] of Object.entries({albedo:color,orm,normal}))
      write('maps/'+name+'-'+key+'.jpg',jpeg(n,map))
  }
}
if(import.meta.main) {
  const write=(name,bytes)=>writeFileSync(join('assets/night',name),bytes)
  scans(write)
  const {instances,range}=await import('./static.mjs')
  const {buildLibrary}=await import('./library.mjs')
  buildLibrary(write,instances(),range)
}
