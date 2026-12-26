// Arşiv ve yeniden açılan kopya doğrulanana kadar çıktıyı ayrı bir dizinde tut.
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {createReadStream,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,writeFileSync} from 'node:fs'
import {join,resolve,delimiter} from 'node:path'
import {fileURLToPath} from 'node:url'
import {doctor} from './doctor.mjs'
import {buildPaths} from '../projects/distribution.mjs'

const engine=realpathSync(fileURLToPath(new URL('../../',import.meta.url)))
const run=(cwd,file,args,env=process.env)=>execFileSync(file,args,{cwd,env,stdio:'inherit'})
const git=(...args)=>execFileSync('git',args,{cwd:engine,encoding:'utf8'}).trim()
export async function shaFile(path) {
  const hash=createHash('sha256')
  for await(const bytes of createReadStream(path)) hash.update(bytes)
  return hash.digest('hex')
}
export function manifest(root,privatePaths=[]) {
  root=resolve(root)
  const files=[]
  const paths=privatePaths.filter(p=>p && p.length>3).map(p=>Buffer.from(p+'/'))
  const seen=new Set()
  for(const file of readdirSync(root,{recursive:true,withFileTypes:true})){
    const path=join(file.parentPath,file.name)
    const name=path.slice(root.length+1).normalize('NFC')
    if(/[\\\r\n]/.test(name)||seen.has(name)||(!file.isDirectory()&&!file.isFile()))
      throw Error('Geçersiz arşiv yolu · '+name)
    if(/(^|\/)(\.DS_Store|\.tools|\.env(?:\..*)?|target|node_modules|\.git|\.luma)(\/|$)|\.(pem|p12|key)$/i.test(name))
      throw Error('Dağıtıma ait olmayan dosya · '+name)
    seen.add(name)
    if(file.isDirectory()) continue
    const bytes=readFileSync(path)
    if(paths.some(value=>bytes.includes(value))) throw Error('Yerel yol bulundu · '+name)
    files.push(createHash('sha256').update(bytes).digest('hex')+'  '+name)
  }
  return files.sort((a,b)=>a.slice(66)<b.slice(66)?-1:1).join('\n')+'\n'
}
export function destination(parent,name) {
  const folder=join(realpathSync(parent),name)
  for(const path of [folder,folder+'.zip',folder+'.zip.sha256']){
    if(lstatSync(path,{throwIfNoEntry:false})) throw Error('Mevcut çıktı korunuyor · '+path)
  }
  return folder
}
async function build(output) {
  if(realpathSync(git('rev-parse','--show-toplevel'))!==engine) throw Error('Git deposunun kökündeki motoru kullanın.')
  const source=git('rev-parse','HEAD')
  const tools=doctor()
  if(tools.issues.length)throw Error(tools.issues.join('\n'))
  const name='Luma-'+tools.preview+'-macos-arm64'
  mkdirSync(output,{recursive:true})
  const parent=realpathSync(output)
  const folder=destination(parent,name)
  console.log('Kaynak · '+source+' · yalnız Git kaydındaki dosyalar')
  const work=mkdtempSync(join(parent,'.luma-'))
  const kit=join(work,name)
  const sdk=join(kit,'Engine')
  const zip=kit+'.zip', unpack=join(work,'unpack')
  const env={...process.env,CARGO_TARGET_DIR:join(sdk,'target')}
  if(existsSync(join(engine,'.tools/wasm-bindgen'))) env.PATH=join(engine,'.tools')+delimiter+env.PATH
  // J01 her oyuncuyu ve Mac editörünü kontrol eder. Burada bütün arşivi de tara.
  const paths=buildPaths(work,engine)
  try {
    mkdirSync(sdk,{recursive:true})
    const tar=join(work,'engine.tar')
    run(engine,'git',['archive','--format=tar','--output='+tar,source],{...env,GIT_LFS_SKIP_SMUDGE:'1'})
    run(sdk,'tar',['-xf',tar])
    const snapshot=JSON.parse(execFileSync(process.execPath,['scripts/preview/doctor.mjs'],{cwd:sdk,env,encoding:'utf8'}))
    if(snapshot.preview!==tools.preview || snapshot.issues.length) throw Error('Sürüm ve derleme araçlarını kontrol edin.')
    run(sdk,'npm',['ci','--no-audit','--no-fund'],env)
    run(sdk,process.execPath,['scripts/preview/assemble.mjs',source],env)
    // Yalnız bu iş için oluşturulan Cargo ve npm klasörlerini ayır.
    for(const dir of ['node_modules','target','dist']) rmSync(join(sdk,dir),{recursive:true,force:true})
    const hashes=manifest(kit,paths)
    writeFileSync(join(kit,'SHA256SUMS'),hashes,{flag:'wx'})
    run(kit,process.execPath,['verify.mjs'])
    run(work,'ditto',['-c','-k','--keepParent',kit,zip])
    mkdirSync(unpack)
    run(work,'ditto',['-x','-k',zip,unpack])
    run(join(unpack,name),process.execPath,['verify.mjs'])
    const digest=await shaFile(zip)
    writeFileSync(zip+'.sha256',digest+'  '+name+'.zip\n',{flag:'wx'})
    destination(parent,name)
    for(const suffix of ['', '.zip', '.zip.sha256']) renameSync(kit+suffix,folder+suffix)
    console.log('Luma · '+folder+'\nSHA-256  '+digest)
  } finally { rmSync(work,{recursive:true,force:true}) }
}
if(import.meta.main ?? (process.argv[1] && resolve(process.argv[1])===fileURLToPath(import.meta.url))) {
  const output=process.argv[2]
  if(!output || output.startsWith('--') || process.argv.length!==3) {
    console.log('npm run preview -- "../Luma Releases"\n'+
      'Geçerli Git kaydından Apple Silicon uygulamalarını ve WebGPU oyunlarını oluşturur.\n'+
      'Builds the committed Apple Silicon apps and WebGPU games in a new folder and ZIP.\n'+
      'npm run preview:doctor')
    if(output!=='--help') process.exitCode=1
  } else {
    try { await build(resolve(output)) }
    catch(error) { console.error(error.message); process.exitCode=1 }
  }
}
