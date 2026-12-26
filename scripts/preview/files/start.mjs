// Only the Web directory is served. No installation or external server required.
import {execFile} from 'node:child_process'
import {once} from 'node:events'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {serve,projectPort} from './Engine/scripts/projects/serve.mjs'

const {values}=parseArgs({options:{port:{type:'string'},open:{type:'boolean'}}})
const port=Number(values.port??projectPort('luma-preview'))
if(!Number.isInteger(port)||port<0||port>65535)throw Error('Port 0–65535')
const dir=fileURLToPath(new URL('Web/',import.meta.url))
try {
  const server=await serve(dir,port)
  const url='http://127.0.0.1:'+server.address().port+'/'
  console.log('Luma Engine  '+url+'\nCtrl+C  Durdur / Stop')
  for(const signal of ['SIGINT','SIGTERM']) process.once(signal,()=>server.close())
  if(values.open&&process.platform==='darwin') execFile('open',[url],error=>{if(error) console.warn(url)})
  await once(server,'close')
} catch(error) {
  if(error.code!=='EADDRINUSE') throw error
  console.error('Port '+port+' is busy. Close the other preview or use node start.mjs --port 5180.\n'+
    'Diğer önizlemeyi kapatın veya node start.mjs --port 5180 kullanın. Yeni port ayrı kayıt tutar.')
  process.exitCode=1
}
