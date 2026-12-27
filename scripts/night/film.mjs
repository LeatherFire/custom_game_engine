// Capture in-engine, with a fixed game clock. The H.264 streams contain
// only rendered samples. Encoding speed is independent of the game clock.
import assert from 'node:assert/strict'
import {execFileSync,spawn} from 'node:child_process'
import {once} from 'node:events'
import {mkdirSync,statSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {pipeline} from 'node:stream/promises'
import {duration} from '../../game/night-camera.ts'
import {verify} from './inventory.mjs'

const [dir,width='3840',fps='60',...extra]=process.argv.slice(2)
if(!dir||!['1920','2560','3840'].includes(width)||!['30','60'].includes(fps)||extra.length)
  throw Error('npm run night:film -- NEW_DIRECTORY [1920|2560|3840] [30|60]')
const run=(cmd,...args)=>execFileSync(cmd,args,{stdio:'inherit'})
const path=file=>join(dir,file)
const steps=duration*60,height=Number(width)*9/16
const ff=['-nostdin','-n','-v','error']
const grade=['-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-color_range','tv']
const encode=['-c:v','libx264','-preset','medium','-threads','4','-pix_fmt','yuv420p','-g','90',...grade]
const checkExit=async p=>{
  const [code,signal]=await once(p,'close')
  if(code!==0)throw Error(p.spawnfile+' '+String(signal??code))
}
verify()
run(process.execPath,'scripts/bundle.mjs')
run('cargo','build','--locked','--release','--features','audio-check','--example','night_check')
const target=JSON.parse(execFileSync('cargo',['metadata','--locked','--format-version=1','--no-deps'])).target_directory
mkdirSync(dir)
const name=join(target,'release/examples/night_check')
const film=spawn(name,[dir,'film','30',String(steps),width,fps],{stdio:['ignore','pipe','inherit']})
const codec=spawn('ffmpeg',[...ff,'-f','rawvideo','-pixel_format','rgba','-video_size',width+'x'+height,
  '-framerate',fps,'-i','pipe:0','-an','-vf','scale=out_color_matrix=bt709:out_range=tv',
  ...encode,'-crf','14',path('picture.mp4')],{stdio:['pipe','ignore','inherit']})
try{
  await Promise.all([checkExit(film),checkExit(codec),pipeline(film.stdout,codec.stdin)])
}finally{
  for(const child of [film,codec])if(child.exitCode===null)child.kill()
}
assert.equal(statSync(path('mix.f32le')).size,steps*800*2*4)
run('ffmpeg',...ff,'-i',path('picture.mp4'),'-f','f32le','-ar','48000','-ac','2','-i',path('mix.f32le'),
  '-map','0:v','-map','1:a','-c:v','copy','-c:a','aac','-b:a','256k',
  '-af','volume=4dB,afade=t=in:d=0.32,afade=t=out:st='+(duration-1)+':d=1',
  '-movflags','+faststart',path('night.mp4'))
const outputs=[['night.mp4',Number(width),height,+fps]]
if(width!=='1920'){
  run('ffmpeg',...ff,'-i',path('night.mp4'),'-vf','select=not(mod(n\\,'+(+fps/30)+')),scale=1920:1080:flags=lanczos','-r','30',
    ...encode,'-crf','16','-c:a','copy','-movflags','+faststart',path('night-1080.mp4'))
  outputs.push(['night-1080.mp4',1920,1080,30])
}
const records=[]
for(const [file,w,h,rate] of outputs){
  const {streams}=JSON.parse(execFileSync('ffprobe',['-v','error','-show_streams','-of','json',path(file)]))
  const [video,audio]=streams
  assert.equal(streams.length,2)
  assert.deepEqual([video.width,video.height,video.codec_name,video.avg_frame_rate,+video.nb_frames],
    [w,h,'h264',rate+'/1',rate*duration])
  assert.deepEqual([audio.channels,+audio.sample_rate,audio.codec_name],[2,48000,'aac'])
  for(const track of streams)assert(Math.abs(Number(track.duration)-duration)<.022)
  run('ffmpeg',...ff,'-xerror','-i',path(file),'-f','null','-')
  records.push({file,bytes:statSync(path(file)).size,width:w,height:h,fps:rate,frames:+video.nb_frames,seconds:duration})
}
writeFileSync(path('film.json'),JSON.stringify(records,null,2)+'\n')
console.table(records)
