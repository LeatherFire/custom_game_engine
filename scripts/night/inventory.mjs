// The asset dependency graph is the same one J01 packages. Hash only
// sources that affect reconstruction, not the camera path or the HUD.
import {createHash} from 'node:crypto'
import {crc32} from 'node:zlib'
import {readFileSync,readdirSync} from 'node:fs'
import {join} from 'node:path'
import {engine} from '../projects/project.mjs'
import {sidecars} from '../projects/resources.mjs'
import {models} from './models.mjs'
import {props} from './collection.mjs'
import {sounds} from './sound.mjs'
import {instances,range} from './static.mjs'

export const files=()=>[
  ...Object.keys({...models,...props}).map(key=>'assets/night/'+key+'.glb'),
  ...sounds.map(key=>'assets/night/'+key+'.wav')
]
export const lights=['unit','fixtures','soft','props'].map(k=>'assets/night/maps/'+k+'-light.png')
export const digest=bytes=>createHash('sha256').update(bytes).digest('hex')
const read=path=>readFileSync(join(engine,path))
const hashes=list=>Object.fromEntries(list.sort().map(path=>[path,digest(read(path))]))

export function inputs() {
  const all=new Set(files())
  for(const path of files())if(path.endsWith('.glb')) {
    for(const map of sidecars(path,join(engine,path)))all.add(map)
  }
  for(const file of lights)if(!all.delete(file))throw Error('Unused baked lighting '+file)
  const lamps=JSON.parse(read('scripts/night/practicals.json'))
  const targets=instances().filter(item=>!lamps.exclude.includes(item.id))
    .map(({path,matrix})=>[path,matrix])
  return {
    schema:1,range,placement:digest(JSON.stringify(targets)),
    sources:hashes(['scripts/bake/cycles.py','scripts/bake/denoise.py','scripts/bake/irradiance.py',
      ...['practicals.json','sources.json','scans.mjs','scan-codec.mjs','library.mjs','collection.mjs',
        'drape.py',...readdirSync(join(engine,'scripts/night/fabric')).filter(f=>f.endsWith('.bin')).map(f=>'fabric/'+f)]
        .map(name=>'scripts/night/'+name)]),
    assets:hashes([...all])
  }
}
export function same(expected,actual,name='night') {
  if(expected===actual)return
  if(actual&&expected&&typeof actual==='object'&&typeof expected==='object'){
    const keys=new Set([...Object.keys(expected),...Object.keys(actual)])
    for(const k of keys)same(expected[k],actual[k],name+'/'+k)
    return
  }
  throw Error('I02 · değişen girdi veya çıktı '+name+' · scripts/night/README.md')
}
export function validateChart(png, name, size) {
  if(!size||png.length<45||png.toString('hex',0,8)!=='89504e470d0a1a0a'||
    png.toString('ascii',12,16)!=='IHDR'||png.readUInt32BE(16)!==size||png.readUInt32BE(20)!==size||
    png[24]!==8||![2,6].includes(png[25])||png.toString('ascii',png.length-8,png.length-4)!=='IEND')
    throw Error('Expected RGB8 or RGBA8 chart '+name+' at '+size+' × '+size)
  let pixels=false
  // Refuse a truncated or corrupt staging file before replacing any of
  // the four live maps, including failures in the middle of a large IDAT.
  for(let at=8;at<png.length;) {
    if(at+12>png.length)throw Error('Incomplete chart '+name)
    const end=at+8+png.readUInt32BE(at)
    if(end+4>png.length||crc32(png.subarray(at+4,end))!==png.readUInt32BE(end))
      throw Error('Damaged chart '+name)
    if(png.toString('ascii',at+4,at+8)==='IDAT'&&end>at+8)pixels=true
    at=end+4
  }
  if(!pixels)throw Error('Missing pixels in chart '+name)
}
export function verify(){
  const {bake,lightmaps,...snapshot}=JSON.parse(read('scripts/night/receipt.json'))
  if(!Number.isInteger(bake.samples)||bake.samples<1||bake.samples>4096||bake.encoding!=='sRGB / linear alpha')
    throw Error('Invalid lightmap receipt')
  same(snapshot,inputs())
  same(lightmaps,hashes([...lights]))
  for(const name of lights) {
    const png=read(name)
    const size=bake.atlases[name.split('/').at(-1).slice(0,-10)]?.size
    validateChart(png,name,size)
  }
  return Object.keys(snapshot.assets).length+lights.length
}
if(import.meta.main)console.log('I02 · '+verify()+' files, transforms and charts match')
