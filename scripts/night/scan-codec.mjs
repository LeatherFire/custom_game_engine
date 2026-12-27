// Optional offline source rebuild. The engine and games read final files only.
import {readFileSync,writeFileSync,existsSync,renameSync,mkdirSync} from 'node:fs'
import {dirname,join} from 'node:path'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import sources from './sources.json' with {type:'json'}

const directory=process.env.LUMA_NIGHT_SOURCES??'.tools/night/sources'
const maxBuffer=32*1024*1024
export function source(id,key) {
  const {url,sha256}=sources[id].files[key]
  const path=join(directory,key)
  if(key.includes('..')||key.startsWith('/')||!url.startsWith('https://dl.polyhaven.org/file/ph-assets/'))
    throw Error('Unknown source '+key)
  const download=!existsSync(path)&&process.argv.includes('--fetch')
  if(download){
    mkdirSync(dirname(path),{recursive:true})
    execFileSync('curl',['-fsSL','--proto','=https','--max-time','90','--retry','2',
      '-A','Luma Engine / CC0 asset rebuild (https://github.com/LeatherFire/custom_game_engine)',url,'-o',path+'.part'])
  }
  const data=readFileSync(download?path+'.part':path)
  if(createHash('sha256').update(data).digest('hex')!==sha256)throw Error('Unexpected content for '+key)
  if(download)renameSync(path+'.part',path)
  return data
}

export function decode(input,n) {
  const rgb=execFileSync('ffmpeg',['-v','error','-threads','1','-i','pipe:0','-vf','scale='+n+':'+n+
    ':flags=lanczos+accurate_rnd+full_chroma_int','-pix_fmt','rgb24','-frames:v','1','-f','rawvideo','pipe:1'],{input,maxBuffer})
  if(rgb.length!==n*n*3)throw Error('Invalid dimensions')
  return rgb
}
export function jpeg(n,input,q=2) {
  return execFileSync('ffmpeg',['-v','error','-f','rawvideo','-video_size',n+'x'+n,
    '-pix_fmt','rgb24','-i','pipe:0','-frames:v','1','-threads','1','-pix_fmt','yuvj444p','-c:v','mjpeg',
    '-q:v',String(q),'-flags','+bitexact','-f','image2pipe','pipe:1'],{input,maxBuffer})
}
