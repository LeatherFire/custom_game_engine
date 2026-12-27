// Measure comparisons in 8-bit RGB, ignoring PNG encoding and ancillary chunks.
import {execFileSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {join} from 'node:path'
import {json} from '../projects/project.mjs'

export function pixels(file,data=readFileSync(file)){
  assert.equal(data.subarray(0,8).toString('hex'),'89504e470d0a1a0a')
  const width=data.readUInt32BE(16),height=data.readUInt32BE(20)
  const rgb=execFileSync('ffmpeg',['-nostdin','-v','error','-threads','1','-i',file,
    '-pix_fmt','rgb24','-f','rawvideo','pipe:1'],{maxBuffer:16*1024*1024})
  if(rgb.length!==width*height*3) throw Error('Unexpected size')
  return {width,height,rgb}
}

function compare(left,right){
  const {width,height,rgb}=left
  assert.equal(width,right.width)
  assert.equal(height,right.height)
  let sum=0,max=0,any=0,gt3=0,gt10=0,gt32=0
  for(let i=0;i<rgb.length;i+=3){
    let m=0
    for(let j=i;j<i+3;j++){
      const d=Math.abs(rgb[j]-right.rgb[j])
      m=Math.max(m,d)
      sum+=d
    }
    if(m)any++
    if(m>3)gt3++
    if(m>10)gt10++
    if(m>32)gt32++
    max=Math.max(max,m)
  }
  return {width,height,mae:+(sum/rgb.length).toFixed(6),max,any,gt3,gt10,gt32}
}

// Use the same diagnostic step on both targets. The live web menu and
// movement captures depend on real time and are checked separately.
if(import.meta.main){
  const [old,kit]=process.argv.slice(2)
  assert(kit,'Usage: node scripts/preview/frames.mjs previous-evidence current-evidence')
  const result={}
  for(const game of ['rooms','ts','shore']){
    const frame=(root,target)=>pixels(join(root,'diagnose-'+game+'-'+target+'.png'))
    const metal=frame(kit,'metal'),web=frame(kit,'web')
    result[game]={
      metal:compare(frame(old,'metal'),metal),
      web:compare(frame(old,'web'),web),
      targets:compare(metal,web),
    }
  }
  process.stdout.write(json(result))
}
