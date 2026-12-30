import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'

export function movie(path,id,frames,hit) {
  const {streams,format}=JSON.parse(execFileSync('ffprobe',['-loglevel','error','-show_streams','-show_format','-of','json',path]))
  const [v,a]=streams
  assert.deepEqual([streams.length,v.width,v.height,v.avg_frame_rate,+v.nb_frames],[2,1280,720,'30/1',frames])
  assert.deepEqual([a.channels,+a.sample_rate],[2,48000])
  assert(Math.abs(+v.duration- +a.duration)<.04)
  if(id==='coupe')assert.match(format.tags.comment,/Eric Chadwick.*Darmstadt Graphics Group.*CC BY 4.0/)
  // The exported sound is the ordinary engine mix. Check for a non-silent
  // collision and recovery without interpreting it as a hardware recording.
  const mix=execFileSync('ffmpeg',['-nostdin','-v','error','-threads','1','-i',path,'-map','0:a','-f','f32le','-'],{maxBuffer:8<<20})
  const peak=(start,end)=>{
    let max=0
    for(let i=start*12800;i<end*12800;i+=4)max=Math.max(max,Math.abs(mix.readFloatLE(i)))
    return max
  }
  const levels=[peak(hit-26,hit-10),peak(hit-1,hit+7),peak(frames-17,frames-1)]
  assert(levels.every(n=>n>.001 && n<=1.05),String(levels))
  console.log(id,frames,'frames, approach / hit / reset',levels.map(n=>n.toFixed(3)))
}
