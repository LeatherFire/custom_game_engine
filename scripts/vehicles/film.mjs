// Join two self-contained streams by timestamp without retiming the cameras.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {sha} from '../diagnostics/compile.mjs'
import {engine,json} from '../projects/project.mjs'

const notice='Vela GT adapts Car Concept by Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, CC BY 4.0, https://creativecommons.org/licenses/by/4.0/ . Changes and sources: https://github.com/LeatherFire/custom_game_engine/blob/main/assets/vehicles/LICENSE.md'

export function reel(root,document,proof){
  const dir=mkdtempSync(join(proof,'shoot-'))
  const film=join(proof,'studio.mp4')
  try{
    for(const id of ['kora','coupe']){
      execFileSync(join(engine,'target/release/examples/vehicle_studio'),[dir,document,id,'studio','reel'],{
        cwd:root,stdio:'inherit',env:{...process.env,VEHICLE_STUDIO_EV:id==='kora'?'0.24':'0.11'}})
    }
    writeFileSync(join(dir,'cuts.txt'),'file kora.mp4\nfile coupe.mp4\n')
    execFileSync('ffmpeg',['-nostdin','-loglevel','error','-n','-f','concat','-i','cuts.txt',
      '-c','copy','-metadata','title=Luma · Kora 4×4 / Vela GT','-metadata','comment='+notice,
      '-movflags','+faststart',film],{cwd:dir,stdio:'inherit'})
    const clip=JSON.parse(execFileSync('ffprobe',['-loglevel','error','-show_streams','-of','json',film]))
    assert.equal(clip.streams.length,1)
    const {width,height,nb_frames,avg_frame_rate}=clip.streams[0]
    assert.deepEqual([width,height,Number(nb_frames),avg_frame_rate],[1920,1080,960,'30/1'])
    // A continuous track shot uses every 120 Hz step, played back at 30 Hz.
    execFileSync(join(engine,'target/release/examples/vehicle_studio'),[dir,document,'kora','pit','travel'],{
      cwd:root,stdio:'inherit',env:{...process.env,VEHICLE_STUDIO_EV:'0'}})
    const travel=join(proof,'travel.mp4')
    execFileSync('ffmpeg',['-nostdin','-loglevel','error','-n','-i','travel.mp4','-c','copy',
      '-metadata','title=Luma · Kora 4×4 · Rear suspension · 1/4 speed','-metadata','comment='+notice,
      '-movflags','+faststart',travel],{cwd:dir,stdio:'inherit'})
    const b=JSON.parse(execFileSync('ffprobe',['-loglevel','error','-show_streams','-of','json',travel]))
    assert.equal(b.streams.length,1)
    const cut=b.streams[0]
    assert.deepEqual([cut.width,cut.height,Number(cut.nb_frames),cut.avg_frame_rate],[1920,1080,600,'30/1'])
    copyFileSync(join(dir,'travel.json'),join(proof,'travel.json'))
  }finally{rmSync(dir,{recursive:true})}
}

export function showcase(root,document,proof){
  const film=join(proof,'showcase.mp4')
  execFileSync(join(engine,'target/release/examples/vehicle_studio'),[proof,document,'regent','showcase'],
    {cwd:root,stdio:'inherit'})
  const {streams}=JSON.parse(execFileSync('ffprobe',['-loglevel','error','-show_streams','-of','json',film]))
  assert.equal(streams.length,1)
  const [{width,height,codec_name,avg_frame_rate,nb_frames,duration}]=streams
  const frames=Number(nb_frames),seconds=Number(duration)
  assert.deepEqual([width,height,codec_name,avg_frame_rate,frames,seconds],[1920,1080,'h264','30/1',1080,36])
  writeFileSync(join(proof,'showcase.json'),json({width,height,fps:30,frames,seconds,sha256:sha(readFileSync(film))}))
}
