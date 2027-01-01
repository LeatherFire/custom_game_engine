// J06. Yalnız editörün seçilmiş motorundan çalışır. Projenin luma.mjs
// dosyasını içe aktarma. Katalog taraması ve güven kararı native tarafta.
import {realpathSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {create,engine,readProject,stat,text} from './project.mjs'
import {versions,doctor,nodeRequirement} from '../preview/doctor.mjs'

function requireEngine(path,source) {
  if (!stat(path)?.isFile() || realpathSync(path)!==realpathSync(join(engine,source))) {
    throw Error('Proje farklı bir motora bağlı. Ayarlar bölümünde doğru motor klasörünü seçin. · Select the matching engine in Settings.')
  }
}

export function verify({root,game},expected) {
  if (!game.id || game.schema!==1 || game.id!==expected.id || game.title!==expected.title ||
      game.language!==expected.language || root!==expected.path) {
    throw Error('Proje kimliği değişti. Yeniden açın. · Project identity changed. Reopen the project.')
  }
  if (game.language==='ts') {
    const config=JSON.parse(text(join(root,'tsconfig.json')))
    const paths=config.compilerOptions?.paths?.luma
    if (!Array.isArray(paths) || paths.length!==1) throw Error('tsconfig.json · compilerOptions.paths.luma')
    requireEngine(resolve(root,config.compilerOptions.baseUrl??'.',paths[0]),'ts/engine.ts')
  } else {
    // J01 şablonunun yol bağımlılığı. Bağımlılık çözmek veya build.rs
    // çalıştırmak zorunda kalmadan yanlış SDK'yı reddet.
    const dep=text(join(root,'Cargo.toml')).match(/^luma-engine\s*=\s*\{\s*path\s*=\s*("(?:[^"\\]|\\.)*")\s*[,}]/m)
    if (!dep) throw Error('Cargo.toml · luma-engine.path')
    requireEngine(resolve(root,JSON.parse(dep[1]),'Cargo.toml'),'Cargo.toml')
    const lock=text(join(root,'Cargo.lock')).match(/^name = "luma-engine"\s+version = "([^"]+)"/m)
    if (lock?.[1]!==versions().core) throw Error('Cargo.lock · Luma sürümü farklı. · Engine version mismatch.')
  }
}

export async function dispatch(request) {
  const {task,project,platform,version,frameGen}=request
  if (versions().core!==version) throw Error('Editör ve motor sürümleri farklı. · Engine version mismatch.')
  if (task==='doctor') {
    const result=doctor()
    if (!stat(join(engine,'node_modules/esbuild/package.json'))?.isFile() ||
        !stat(join(engine,'node_modules/typescript/package.json'))?.isFile()) result.issues.push('npm ci')
    console.log('Luma '+result.preview+' · Node '+result.node+' · Rust '+result.rust+' · wasm-bindgen '+(result.wasmBindgen??'–'))
    if(result.issues.length) throw Error(result.issues.join('\n'))
    return
  }
  if (task==='create') {
    const {path,language,title}=project
    if (request.template==='island') create(path,language,title)
    else if (request.template==='lamp') (await import('../ui/create.mjs')).demo(path,language,title)
    else if (request.template==='pier') (await import('../pier/create.mjs')).createPier(path,language,title)
    else if (request.template==='studio') (await import('../scenes/create.mjs')).createStudio(path,language,title)
    else if (request.template==='regent') (await import('../vehicles/regent.mjs')).createRegent(path,language,title)
    else if (request.template==='playground') (await import('../vehicles/playground.mjs')).createPlayground(path,language,title)
    else if (request.template==='circuit') (await import('../vehicles/create.mjs')).createCircuit(path,language,title)
    else if (request.template==='rooms') (await import('../interiors/create.mjs')).rooms(path,undefined,title,language)
    else if (request.template==='shore' && language==='ts') (await import('../trail/create.mjs')).trail(path,undefined,title)
    else throw Error('Şablon ve dil uyuşmuyor. · Invalid template or language.')
    const info=readProject(path)
    verify(info,{path,title:info.game.title,id:info.game.id,language})
    return
  }
  if (!['run','diagnose','package'].includes(task) || !['metal','web','both'].includes(platform) ||
      (task==='run' && platform==='both') || (frameGen && !(task==='run' && platform==='metal'))) {
    throw Error('Invalid project operation')
  }
  const {main}=await import('../luma.mjs')
  verify(readProject(project.path),project)
  await main([task,project.path,'--platform',platform,...(frameGen?['--frame-gen']:[])])
}

// Older Node versions do not expose import.meta.main. Exiting successfully
// without starting the requested job would give the editor a false success.
if (nodeRequirement) {
  console.error(nodeRequirement)
  process.exitCode=1
} else if (import.meta.main) {
  // A synchronous publication completes or rolls back before processing
  // cancellation. The parent also signals Cargo, the player and web server.
  process.on('SIGTERM',()=>{process.exitCode=130})
  try {await dispatch(JSON.parse(process.argv[2]))}
  catch (error) {console.error(error.message);process.exitCode=1}
}
