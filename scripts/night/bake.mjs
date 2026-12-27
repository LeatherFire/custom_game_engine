// Run from the engine root. The four atlases form one consistent lighting
// set. Keep generated files in a new staging directory until explicit install.
import {execFileSync} from 'node:child_process'
import {basename,join} from 'node:path'
import {existsSync,mkdirSync,readFileSync,writeFileSync,copyFileSync} from 'node:fs'
import {inputs,same,digest,lights,verify,validateChart} from './inventory.mjs'
import {instances,range} from './static.mjs'
import {parseArgs} from 'node:util'

const {values,positionals}=parseArgs({
  allowPositionals:true,options:{install:{type:'boolean'},samples:{type:'string',default:'192'},linear:{type:'boolean'}}
})
if(positionals.length!==1)throw Error('npm run night:bake -- NEW_FOLDER  |  --install FOLDER')
const [dir]=positionals
const file=name=>join(dir,name)
const json=name=>JSON.parse(readFileSync(file(name)))
const receipt='scripts/night/receipt.json'
const save=(path,data)=>writeFileSync(path,JSON.stringify(data,null,2)+'\n')
function checkScene(){
  const scene=json('scene.json')
  same(scene.range,range)
  same(scene.objects,instances(),'scene.json')
  same(json('practicals.json'),JSON.parse(readFileSync('scripts/night/practicals.json')),'practicals.json')
  return scene.layout
}
if(!values.install){
  const samples=Number(values.samples)
  if(!Number.isInteger(samples)||samples<1||samples>4096)throw Error('Invalid sample count')
  if(existsSync(dir))throw Error('Choose a new folder')
  mkdirSync(dir,{recursive:true})
  execFileSync(process.execPath,['scripts/night/make.mjs','--models','--layout'],{stdio:'inherit'})
  copyFileSync('.tools/night/scene.json',file('scene.json'))
  copyFileSync('scripts/night/practicals.json',file('practicals.json'))
  const snapshot=inputs()
  save(file('inputs.json'),{samples,snapshot})
  checkScene()
  const blender=process.env.BLENDER??'/Applications/Blender.app/Contents/MacOS/Blender'
  execFileSync(blender,['--background','--factory-startup','--disable-autoexec',
    '--threads','4','--python-exit-code','1','--python','scripts/bake/cycles.py',
    '--',file('scene.json'),file('practicals.json'),dir,'--samples',String(samples),'--denoise',...(values.linear?['--linear']:[])],{stdio:'inherit'})
  same(snapshot,inputs())
  console.log('Review '+dir+' before installing the new charts.')
} else {
  if(values.linear)throw Error('--linear is only for baking')
  const {snapshot,samples}=json('inputs.json')
  if(!Number.isInteger(samples)||samples<1||samples>4096)throw Error('Invalid sample count')
  same(snapshot,inputs())
  const atlases=checkScene()
  const lightmaps={}
  for(const path of lights){
    const name=basename(path)
    const {size}=atlases[name.replace(/-light\.png$/,'')]
    const png=readFileSync(file(name))
    validateChart(png,name,size)
    lightmaps[path]=digest(png)
  }
  for(const path of lights)copyFileSync(file(basename(path)),path)
  save(receipt,{...snapshot,bake:{samples,integrator:'Cycles',filter:'OIDN RTLightmap',encoding:'sRGB / linear alpha',atlases},lightmaps})
  console.log('I02 · checked '+verify()+' files')
}
