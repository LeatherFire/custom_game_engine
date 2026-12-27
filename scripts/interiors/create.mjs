// J01 uses the same assets, loaders and player as any independent game.
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join} from 'node:path'
import {parseArgs} from 'node:util'
import {rustRooms} from './rust.mjs'
import {create,engine,json} from '../projects/project.mjs'
import {resources,sidecars} from '../projects/resources.mjs'
import {models} from './models.mjs'

export function rooms(dir,id,title='İki Oda',language='ts'){
  const {root,game}=create(dir,language,title,{starterCharacter:false,id})
  const write=(name,contents)=>writeFileSync(join(root,name),contents)
  const copy=(name,to=name)=>{
    const file=join(root,to)
    mkdirSync(dirname(file),{recursive:true})
    copyFileSync(join(engine,name),file)
  }
  if(language==='rust'){
    copy('scripts/interiors/demo.rs','src/lib.rs')
    write('src/rooms.rs',rustRooms())
  }else{
    const source=readFileSync(join(engine,'game/interiors.ts'),'utf8')
    write('src/rooms.ts',source.replace("'../ts/engine'","'luma'"))
    copy('scripts/interiors/demo.ts','src/main.ts')
  }
  const help=readFileSync(join(engine,'scripts/interiors/README.md'),'utf8')
  write('README.md',help.replace('# İki Oda','# '+game.title)
    .replace(/<!-- (ts|rust) -->([\s\S]*?)<!-- end -->/g,(_,lang,part)=>language===lang?part.trim():'')
    .replace(/\n{3,}/g,'\n\n'))
  copy('assets/interiors/LICENSE.md','licenses/interiors.md')
  copy('assets/nature/LICENSE.md','licenses/woodland.md')
  write('NOTICE.md','# İki Oda · Luma\n\nThe original scene, models and textures use MPL 2.0. See licenses/interiors.md, '+
    'licenses/woodland.md and the packaged engine notices.\n')
  const pine='assets/nature/pine.glb'
  const files=new Set()
  // The standalone record row is an extra editor prop. It is not used here.
  for(const path of [pine,...Object.keys(models).filter(id=>id!=='records').map(id=>'assets/interiors/'+id+'.glb')]){
    game.assets.push({path,license:path===pine?'licenses/woodland.md':'licenses/interiors.md'})
    files.add(path)
    for(const texture of sidecars(path,join(engine,path)))files.add(texture)
  }
  for(const path of files)copy(path)
  write('Game.json',json(game))
  resources(root,game)
  return root
}

if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{lang:{type:'string',default:'ts'}}})
  if(positionals.length!==1)throw Error('npm run room:demo -- DİZİN [--lang ts|rust]')
  console.log(rooms(positionals[0],undefined,'İki Oda',values.lang))
}
