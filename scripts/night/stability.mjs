// Preserve 1:1 crops from 16 consecutive game frames. Each row is a moment
// in time. The two sample strips suffice for an independent measurement.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {hash} from '../interiors/inspect.mjs'
import {pixelsAt} from '../interiors/frames.mjs'

const frames=16,w=192,h=128
const tiles=[[686,746],[1430,240],[1414,461],[1172,322]]
const width=w*tiles.length,height=h*frames
const offsets={
  table:[769,780,81,35],mug:[709,764,63,69],pass:[812,837,54,26],
  wall:[1506,254,85,102],armour:[1460,472,114,109],plan:[1180,331,162,104],
}
const path=(dir,id)=>join(dir,id+'.png')
function pack(dir,source,id){
  const out=Buffer.alloc(3*width*height)
  for(let n=0;n<frames;n++){
    const frame=pixelsAt(source,'still'+String(n+1).padStart(2,'0'))
    for(const [j,[x,y]] of tiles.entries())for(let row=0;row<h;row++){
      const start=3*(x+(y+row)*1920)
      frame.copy(out,3*((n*h+row)*width+j*w),start,start+3*w)
    }
  }
  execFileSync('ffmpeg',['-v','error','-n','-f','rawvideo','-pix_fmt','rgb24','-s',width+'x'+height,'-i','pipe:0','-frames:v','1',path(dir,id)],{input:out})
}
function measure(file){
  const rgb=execFileSync('ffmpeg',['-v','error','-i',file,'-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:3*width*height+8192})
  assert.equal(rgb.length,3*width*height)
  const luma=p=>.2126*rgb[3*p]+.7152*rgb[3*p+1]+.0722*rgb[3*p+2]
  const round=x=>+x.toFixed(4)
  const regions={}
  for(const [name,[left,top,dx,dy]] of Object.entries(offsets)){
    const col=tiles.findIndex(([x,y])=>x<left&&y<top&&left+dx<x+w&&top+dy<y+h)
    assert(col>=0)
    const [x,y]=tiles[col]
    const count=dx*dy*frames
    let peaks=0,energy=0,time=0,gradient=0
    for(let i=0;i<frames;i++)for(let v=0;v<dy;v++)for(let u=0;u<dx;u++){
      const p=(i*h+top-y+v)*width+col*w+left-x+u
      const value=luma(p)
      let peak=0
      for(let a=-1;a<=1;a++)for(let b=-1;b<=1;b++)if(a||b)peak=Math.max(peak,luma(p+a+b*width))
      if(value>peak+8)peaks++
      if(i)time+=(value-luma(p-h*width))**2
      gradient+=(value-luma(p-1))**2
      energy+=value
    }
    regions[name]={average:round(energy/count),peaks,gradient:round(Math.sqrt(gradient/count)),
      temporal:round(Math.sqrt(time/(dx*dy*(frames-1))))}
  }
  return regions
}
const [flag,target='output/night/stability',before,after]=process.argv.slice(2)
const record=flag==='--record'
const name=join(target,'results.json')
if(record){
  mkdirSync(target)
  pack(target,before,'before')
  pack(target,after,'after')
}
const stored=record?null:JSON.parse(readFileSync(name))
function run(id){
  const file=path(target,id)
  const regions=record||flag==='--pixels'?measure(file):stored[id].regions
  return {sha256:hash(file),regions}
}
const result={frames,w,h,tiles,offsets,before:run('before'),after:run('after')}
for(const k of ['table','wall']){
  const a=result.before.regions[k],b=result.after.regions[k]
  assert(b.temporal<a.temporal&&b.peaks<a.peaks)
}
if(record){
  console.table(result.before.regions)
  console.table(result.after.regions)
  writeFileSync(name,JSON.stringify(result,null,2)+'\n')
}else assert.deepEqual(result,stored)
console.log('I02 · two strips of '+frames+' frames, '+Object.keys(offsets).length+' regions')
