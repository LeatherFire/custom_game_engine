// Compare rendered views to a silent frame-by-frame replay. The fixed-rate
// review film is separate from the live presentation probe in editor-live.mjs.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {driveIntervals} from './editor-live.mjs'
import {gunzipSync} from 'node:zlib'
import {mkdirSync,readFileSync,writeFileSync,statSync,unlinkSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {engine} from '../projects/project.mjs'

const [project,dest]=process.argv.slice(2)
const check=project==='--check'
assert((check&&!dest)||(!check&&project&&dest),'drag.mjs REGENT NEW_OUTPUT | --check')
const out=check?join(engine,'output/handling/drag'):resolve(dest)
const raw=join(out,'orbit.rgba'),mp4=join(out,'orbit.mp4')
const width=2112,height=1528,frames=270
const ff=(...args)=>execFileSync('ffmpeg',['-nostdin','-loglevel','error','-threads','1','-filter_threads','1',...args],{maxBuffer:width*height*4})
if(!check){
  mkdirSync(out)
  const trace=JSON.parse(gunzipSync(readFileSync(join(engine,'output/handling/repeat.gz'))))
  writeFileSync(join(out,'intervals.json'),JSON.stringify(driveIntervals(trace)),{flag:'wx'})
  execFileSync('cargo',['test','--locked','--release','--features','editor,diagnostics,audio-check',
    '--bin','luma-engine','_look_with_metal','--','--ignored','--nocapture','--test-threads=1'],
    {cwd:engine,stdio:'inherit',env:{...process.env,LUMA_VEHICLE_TEST_PROJECT:resolve(project),
      LUMA_VEHICLE_CAPTURE:out,LUMA_DRAG_MOVIE:'1'}})
  assert.equal(statSync(raw).size,width*height*4*frames)
  ff('-n','-f','rawvideo','-pixel_format','rgba','-video_size',width+'x'+height,'-framerate','30','-i',raw,
    '-an','-pix_fmt','yuv420p','-c:v','libx264','-crf','15','-preset','fast','-threads','3',
    '-g','90','-movflags','+faststart','-metadata','title=Luma Editor | Regent LX | Camera drag',
    '-metadata','comment=Offline Metal frames, 30 fps review. Independent of measured display rates.',mp4)
}
const {streams}=JSON.parse(execFileSync('ffprobe',['-v','error','-show_streams','-of','json',mp4]))
const [v]=streams
assert.deepEqual([streams.length,v.width,v.height,Number(v.nb_frames),v.avg_frame_rate],[1,width,height,frames,'30/1'])
const pixels=(...args)=>ff(...args,'-frames:v','1','-f','rawvideo','-pix_fmt','rgb24','-')
for(const [view,name] of ['chase','seat','studio'].entries()){
  for(const [key,at] of [['start',24],['look',57],['return',101]]){
    const number=view*90+at-12
    const actual=pixels('-i',mp4,'-vf','select=eq(n\\,'+number+')')
    const source=pixels('-i',join(out,name+'-'+key+'.png'))
    assert.equal(actual.length,width*height*3)
    assert.equal(source.length,actual.length)
    let diff=0
    for(let i=0;i<actual.length;i++)diff+=Math.abs(actual[i]-source[i])
    const mean=diff/actual.length
    assert(mean<3,name+' '+key+' · encoded image differs by '+mean)
    console.log(name,key,number,mean.toFixed(3))
  }
}
if(!check)unlinkSync(raw)
