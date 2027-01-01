// node scripts/vehicles/h16-quality.mjs BEFORE AFTER NEW_REPORT.json
// examples/drive_quality.rs produces the same 15 full frames in either mode.
// Hash the ordered sample names and decoded pixels, never paths or PNG metadata.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {readFileSync,readdirSync,realpathSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'

const [before,after,output]=process.argv.slice(2)
assert(output && process.argv.length===5,'h16-quality.mjs BEFORE AFTER NEW_REPORT.json')
assert.notEqual(realpathSync(before),realpathSync(after),'Two separate runs required')
const names=dir=>readdirSync(dir).filter(n=>/\.(png|bin)$/i.test(n)).sort()
const original=names(before)
const plain=original.includes('green110.bin')
const full=[24,99,149,183,187,198,212,224,236,248,264,297,305,320,350].map(n=>'f'+n+'.png')
const crops=plain?Array.from({length:250},(_,i)=>'green'+(110+i)+'.bin')
  :Array.from({length:215},(_,i)=>'crop'+(145+i)+'.png')
const expected=full.concat(crops).sort()
assert.deepEqual(original,expected,'Incomplete drive_quality baseline')
assert.deepEqual(names(after),expected,'Different drive_quality samples')

function decode(bytes,width,height,channels){
  const size=width*height*channels
  if(channels===1){
    assert.equal(bytes.length,size)
    return bytes
  }
  assert.equal(bytes.toString('hex',0,8),'89504e470d0a1a0a')
  assert.equal(bytes.readUInt32BE(16),width)
  assert.equal(bytes.readUInt32BE(20),height)
  assert.equal(bytes.readUInt16BE(24),0x0806,'Expected RGBA8')
  const pixels=execFileSync('ffmpeg',['-nostdin','-v','error','-threads','1','-i','pipe:0',
    '-frames:v','1','-threads','1','-pix_fmt','rgba','-f','rawvideo','pipe:1'],
    {input:bytes,maxBuffer:size+65536})
  assert.equal(pixels.length,size)
  return pixels
}

function compare(files,width,height,channels=4){
  const hashes=[createHash('sha256'),createHash('sha256')]
  let changedPixels=0,peak=0,firstDifference=null
  for(const name of files){
    const left=readFileSync(join(before,name)),right=readFileSync(join(after,name))
    const a=decode(left,width,height,channels)
    const b=left.equals(right)?a:decode(right,width,height,channels)
    hashes[0].update(name+'\0').update(a)
    hashes[1].update(name+'\0').update(b)
    if(a.equals(b))continue
    firstDifference??=name
    for(let i=0;i<a.length;i+=channels){
      let delta=0
      for(let c=0;c<channels;c++)delta=Math.max(delta,Math.abs(a[i+c]-b[i+c]))
      if(delta)changedPixels++
      peak=Math.max(peak,delta)
    }
  }
  const [beforeSHA256,afterSHA256]=hashes.map(h=>h.digest('hex'))
  return {count:files.length,width,height,channels,pixels:files.length*width*height,
    changedPixels,peak,firstDifference,beforeSHA256,afterSHA256}
}

const frames=compare(full,1280,720)
const strips=plain?compare(crops,526,232,1):compare(crops,436,265)
const identical=frames.changedPixels===0 && strips.changedPixels===0
writeFileSync(output,JSON.stringify({plain,identical,frames,crops:strips},null,2)+'\n',{flag:'wx'})
console.log('H16 ·',frames.count,'frames,',strips.count,'crops,',frames.changedPixels+strips.changedPixels,'different pixels')
if(!identical)process.exitCode=1
