// Regenerate the original I01 library from the repository root with Node 25.
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {bakeMaps} from './surfaces.mjs'
import {builder} from './geometry.mjs'

const root=fileURLToPath(new URL('../../assets/interiors/',import.meta.url))
const {values:{check,maps,models},positionals}=parseArgs({allowPositionals:true,
  options:{check:{type:'boolean'},maps:{type:'boolean'},models:{type:'boolean'}}})
if(maps&&models) throw Error('Use no flag to build both maps and geometry')
function emit(name,data) {
  const file=join(root,name)
  if(check) {
    if(!readFileSync(file).equals(data)) throw Error('Regenerate '+name)
  } else {
    mkdirSync(dirname(file),{recursive:true})
    writeFileSync(file,data)
  }
}
if(!models) {
  bakeMaps(emit,maps&&positionals.length?positionals:undefined)
  console.log('I01 · PBR maps '+(check?'verified':'written'))
}
if(!maps) {
  const {models:library}=await import('./models.mjs')
  const keys=positionals.length?positionals:Object.keys(library)
  for(const id of keys) {
    if(!Object.hasOwn(library,id)) throw Error('No such model: '+id)
    const [name,build]=library[id]
    const g=builder(name)
    build(g)
    const data=g.file.encode({explicit:true})
    emit(id+'.glb',data)
    const count=g.file.batches.reduce((n,m)=>n+m.idx.length/3,0)
    console.log([id, count+' triangles', g.file.batches.length+' materials',data.length+' B'].join(' · '))
  }
}
