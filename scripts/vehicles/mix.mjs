// Validate stereo samples and the Kira targets that produced them. Raw
// buffers remain in the isolated fixture. Only numeric summaries are public.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {existsSync,readFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {load,save} from '../scenes/verify.mjs'

const hz=48000,rate=30,per=hz/rate*2
const round=x=>+x.toFixed(6)
const db=energy=>round(10*Math.log10(Math.max(1e-15,energy)))

export function streams(path,frames,w=1280,h=720){
  const tracks=JSON.parse(execFileSync('ffprobe',['-v','error','-show_entries',
    'stream=codec_type,codec_name,nb_frames,duration,width,height,r_frame_rate,sample_rate,channels','-of','json',path])).streams
  const video=tracks.find(t=>t.codec_type==='video')
  const audio=tracks.find(t=>t.codec_type==='audio')
  assert.deepEqual([video.codec_name,+video.nb_frames,video.width,video.height,video.r_frame_rate],
    ['h264',frames,w,h,'30/1'])
  assert.deepEqual([audio.codec_name,+audio.sample_rate,audio.channels],['aac',hz,2])
  assert(tracks.every(t=>Math.abs(+t.duration-frames/rate)<.002))
  return {sha256:sha(readFileSync(path)),frames,width:w,height:h,hz,channels:2,duration:+video.duration}
}

function levels(path,frames){
  const raw=readFileSync(path)
  assert.equal(raw.byteLength,per*frames*4)
  const data=new Float32Array(raw.buffer,raw.byteOffset,raw.length/4)
  let stereo=0,sum=0,peak=0
  const seconds=[]
  for(let i=0;i<data.length;i+=2){
    const l=data[i],r=data[i+1]
    peak=Math.max(peak,Math.abs(l),Math.abs(r))
    const energy=(l*l+r*r)*.5
    sum+=energy
    stereo+=(l-r)**2
    const second=Math.floor(i/(2*hz))
    seconds[second]=(seconds[second]??0)+energy
  }
  assert(peak>.02 && peak<1 && stereo>0 && sum>0)
  return {data,report:{sha256:sha(raw),peak:round(peak),rmsDb:db(2*sum/data.length),differenceDb:db(2*stereo/data.length),
    secondsDb:seconds.map((v,i)=>db(v/Math.min(hz,data.length/2-i*hz)))}}
}

export function compareMix(proof,sedan=false){
  const src=join(proof,'private')
  const [a,b]=['ts','rust'].map(k=>load(join(src,k+'-sound.json')))
  const n=a.length
  assert.equal(n,b.length)
  for (const k of ['ts','rust'])assert.equal(n,load(join(proof,k+'-metal.json')).frames-10)
  const [ts,rust]=['ts','rust'].map(k=>levels(join(src,k+'.f32le'),n))
  let squareError=0,maxRate=0,maxDb=0,maxAmplitude=0
  for(let i=0;i<ts.data.length;i++){
    const diff=ts.data[i]-rust.data[i]
    squareError+=diff**2
    maxAmplitude=Math.max(maxAmplitude,Math.abs(diff))
  }
  const voices={}
  for(const [frame,list] of a.entries()){
    assert.equal(list.length,b[frame].length)
    for(const [id,path,speed,gain] of list){
      const pair=b[frame].find(v=>v[0]===id)
      assert.equal(pair?.[1],path,'Mismatched voice at frame '+frame)
      assert(speed>0 && speed<=3 && Number.isFinite(gain))
      maxRate=Math.max(maxRate,Math.abs(pair[2]-speed))
      maxDb=Math.max(maxDb,Math.abs(pair[3]-gain))
      const v=voices[id]??={path,first:frame,frames:0,slowest:speed,fastest:speed,peakDb:gain}
      assert.equal(v.path,path)
      v.last=frame
      v.frames++
      v.slowest=Math.min(v.slowest,speed)
      v.fastest=Math.max(v.fastest,speed)
      v.peakDb=Math.max(v.peakDb,gain)
    }
  }
  const rmsError=Math.sqrt(squareError/ts.data.length)
  assert(maxRate<.0001 && maxDb<.002 && rmsError<.0005 && maxAmplitude<.01,
    JSON.stringify({maxRate,maxDb,rmsError,maxAmplitude}))
  const hits=Object.values(voices).filter(v=>v.path.endsWith('/landing.wav')).map(v=>v.first)
  for(const v of Object.values(voices))for(const k of ['slowest','fastest','peakDb'])v[k]=round(v[k])
  const filenames=new Set(Object.values(voices).map(v=>v.path))
  const starts=sedan?[1]:[1,5]
  for(const id of starts){
    const idle=voices[id],load=voices[id+1],tyre=voices[id+2]
    assert(idle.path.endsWith('idle.wav') && idle.first===0 && idle.fastest>1.5)
    assert(load.path.endsWith('load.wav') && load.fastest>1 && load.slowest<.6 && load.peakDb> -20)
    assert(tyre.path.endsWith('slip.wav') && tyre.frames>4 && tyre.fastest>tyre.slowest)
  }
  if(!sedan){
    assert.equal(filenames.size,6)
    const {airFrame,airSeconds}=load(join(proof,'ts-metal.json'))
    const impact=airFrame+Math.round(airSeconds*rate)-10
    assert(hits.includes(impact) && hits.every(i=>i<airFrame-10||i>=impact))
  }
  const file=join(proof,sedan?'regent.mp4':'circuit.mp4')
  const report={schema:1,sampleRate:hz,channels:2,fps:rate,frames:n,trimStartFrames:10,voices,hits,
    ts:ts.report,rust:rust.report,rmsError,maxAmplitude,maxRate,maxDb,
    movie:existsSync(file)?streams(file,n):null}
  save(join(proof,'audio.json'),report)
  console.log('Kira ·',n,'frames, peak',ts.report.peak,'· TS ↔ Rust rms',rmsError)
  return report
}
if(import.meta.main)compareMix(resolve(process.argv[2]),process.argv.includes('--sedan'))
