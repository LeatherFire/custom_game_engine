// UI07 · Proje kurulunca düzenleme yalnız sahne dosyasında devam eder.
import {copyFileSync,mkdirSync,writeFileSync} from 'node:fs'
import {dirname,join} from 'node:path'
import {parseArgs} from 'node:util'
import {create,engine,json} from '../projects/project.mjs'
import {resources,sidecars,sceneFile} from '../projects/resources.mjs'
import {loft} from '../../game/interiors.ts'

export function aim([x,y,z]){
  return [Math.atan2(y,Math.hypot(x,z)),Math.atan2(-x,-z),0]
}
export function camera(position,target,fov){
  const delta=target.map((a,i)=>a-position[i])
  return {id:'camera',transform:{position,rotation:aim(delta)},camera:{fov,distance:Math.hypot(...delta)}}
}
export function studio(){
  const chairs=[]
  const nodes=[{id:'seating',name:'Oturma alanı'}]
  const tags=new Set()
  loft({
    model(path,{position,yaw,size}){
      const stem=path.split('/').at(-1).split('.')[0]
      let id=stem
      for(let i=2; tags.has(id);i++) id=stem+'-'+i
      tags.add(id)
      const n={id,transform:{position,rotation:[0,yaw,0],scale:[size,size,size]},mesh:{model:path}}
      if(stem==='moss-chair'){
        n.parent='seating'
        n.id='chair-east'
        chairs.push(n,{...n,id:'chair-west',transform:{...n.transform,position:[-2.14,.023892,-.09],rotation:[0,.94,0]}})
      }else nodes.push(n)
    },
    sun({direction,intensity}){
      nodes.push({id:'sun',sun:{intensity},transform:{rotation:aim(direction.map(x=>-x))}})
    },
    camera({position,target,fov}){nodes.push(camera(position,target,fov))}
  })
  nodes.push({id:'pendant',transform:{position:[-1.19,1.86,-.79]},light:{kind:'point',intensity:1.8,range:3.1,shadow:true}},
    {id:'reading',transform:{position:[1.26,2.66,.32],rotation:aim([-.15,-1.8,-.7])},light:{kind:'spot',color:'#ffdbad',intensity:5,range:4,angleDeg:33,shadow:true}})
  return {schema:1,nodes:[...chairs,...nodes]}
}

export function project(dir,language,title,documents,assets,credits,code,id,guide,input,embedded=new Map()){
  const {root,game}=create(dir,language,title,{starterCharacter:false,id})
  const write=(path,body)=>writeFileSync(join(root,path),body)
  const copy=(from,to=from)=>{
    mkdirSync(dirname(join(root,to)),{recursive:true})
    copyFileSync(join(engine,from),join(root,to))
  }
  mkdirSync(join(root,'scenes'))
  game.scenes=Object.keys(documents)
  if(input) game.input=input
  for(const [name,doc] of Object.entries(documents))write(sceneFile(name),json(doc))
  const files=new Set()
  for(const [path,license] of assets){
    game.assets.push({path,license})
    files.add(path)
    if(embedded.has(path))continue
    if(/\.gl(b|tf)$/i.test(path))for(const sidecar of sidecars(path,join(engine,path)))files.add(sidecar)
  }
  for(const file of files){
    if(embedded.has(file)){
      mkdirSync(dirname(join(root,file)),{recursive:true})
      write(file,embedded.get(file))
    }else copy(file)
  }
  for(const [path,target] of credits)copy(path,target)
  const rust=language==='rust'
  const entry=rust?'src/lib.rs':'src/main.ts'
  copy(code+(rust?'.rs':'.ts'),entry)
  write('Game.json',json(game))
  write('README.md','# '+game.title+'\n\nLuma Editor → Proje Merkezi → Projeyi Aç → Sahneyi düzenle / main.\n\n'+
    'Luma Editor → Projects → Open Project → Edit scene / main.\n\n'+guide+'\n\n'+
    'Sahne dosyaları scenes/ altında. Kaydetmeden önce değişiklikleri gözden geçir. '+entry+' içindeki yükleme çağrısı aynı sahneyi açar.\n\n'+
    '    node luma.mjs run\n    node luma.mjs run --platform web\n    node luma.mjs diagnose --platform both\n    node luma.mjs package\n')
  write('NOTICE.md','# '+game.title+'\n\nOriginal Luma examples use MPL 2.0. Asset attributions and adaptation notes are provided in the bundled licences.\n\n'+credits.map(([,p])=>'- '+p).join('\n')+'\n')
  resources(root,game)
  return root
}
export function createStudio(dir,language='ts',title='Sahne Atölyesi',id){
  const main=studio()
  const paths=[...new Set(main.nodes.flatMap(n=>n.mesh?[n.mesh.model]:[]))]
  const assets=paths.map(p=>[p,p.startsWith('assets/interiors/')?'licenses/interiors.md':'licenses/woodland.md'])
  return project(dir,language,title,{main},assets,[['assets/interiors/LICENSE.md','licenses/interiors.md'],['assets/nature/LICENSE.md','licenses/woodland.md']],'scripts/scenes/game',id,
    'Oturma grubunu editörde taşı ve kaydet. Oyunda doğudaki koltuğu döndürmek için tıkla. Tekrar tıklayarak eski konumuna getir.\n\n'+
    'Rearrange the seats in the editor and save. Click in the running game to turn the east chair. Click again to return it.')
}
if(import.meta.main){
  const {positionals,values}=parseArgs({allowPositionals:true,options:{lang:{type:'string',default:'ts'}}})
  if(positionals.length!==1)throw Error('npm run scene:demo -- DİZİN [--lang ts|rust]')
  console.log(createStudio(positionals[0],values.lang))
}
