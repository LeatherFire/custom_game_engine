import {mkdtempSync,writeFileSync} from 'node:fs'
import {join,relative} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {checkCargo} from './diagnostics/cargo.mjs'
import {create,directory,engine,json,readProject} from './projects/project.mjs'
import {resources} from './projects/resources.mjs'
import {prepare} from './projects/build.mjs'
import {execute,run} from './projects/run.mjs'

const help = `npm run luma -- create DİZİN --lang ts|rust [--name "Oyun Adı"]
npm run luma -- run [DİZİN] [--platform metal|web] [--port 5173 | --smoke] [--frame-gen]
npm run luma -- diagnose [DİZİN] [--platform metal|web|both] [--steps 8] [--watch]
npm run luma -- package [DİZİN] [--platform metal|web|both]

Proje içinde node luma.mjs run ile başla. Paketleme varsayılan olarak iki hedefi üretir.
Çalıştırma ve tanıda varsayılan Metal. --steps ve --watch yalnız TS tanısında kullanılır.
--frame-gen desteklenen Mac’lerde MetalFX ara karelerini açar. Varsayılan kapalıdır.
Yalnız güvendiğin oyunları derle. Cargo derleme betiklerini, tanı işlemi oyun kodunu çalıştırabilir.`

async function diagnose({root,game},platform,options) {
  if (game.language === 'ts') {
    const args = ['scripts/diagnostics/run.mjs','--project',root,'--platform',platform]
    if (options.steps) args.push('--steps',options.steps)
    if (options.watch) args.push('--watch')
    return execute(process.execPath,args,engine)
  }
  if (options.steps || options.watch) throw Error('--steps ve --watch yalnız TS tanısına ait.')
  const dir = directory(join(directory(join(root,'.luma')),'diagnostics'))
  const session = mkdtempSync(join(dir,'session-'))
  for (const target of targets(platform)) {
    const report = checkCargo(join(root,'Cargo.toml'),target)
    Object.assign(report,{project:game.title,projectId:game.id})
    try { resources(root,game) } catch (e) {
      report.issues.push({severity:'error',code:e.code ?? 'RESOURCE',path:e.path,message:e.message})
      report.status = 'error'
    }
    const file = join(directory(join(session,target)),'latest.json')
    writeFileSync(file,json(report))
    console.log(JSON.stringify({...report,file:relative(root,file)}))
    if (report.status === 'error') process.exitCode = 2
  }
}

const targets = platform => platform === 'both' ? ['metal','web'] : [platform]
export async function main(args=process.argv.slice(2)) {
  try {
    const {positionals:[cmd,source,...extra],values} = parseArgs({args,allowPositionals:true,options:{
      lang:{type:'string'},name:{type:'string'},platform:{type:'string'},port:{type:'string'},
      watch:{type:'boolean'},steps:{type:'string'},smoke:{type:'boolean'},'frame-gen':{type:'boolean'},help:{type:'boolean'},
    }})
    if (values.help || !cmd) return console.log(help)
    const allowed = {create:['lang','name'],run:['platform','port','smoke','frame-gen'],
      diagnose:['platform','watch','steps'],package:['platform']}
    if (!Object.hasOwn(allowed,cmd) || extra.length ||
        Object.keys(values).some(k => !allowed[cmd].includes(k))) throw Error(help)
    if (cmd === 'create') {
      if (!source) throw Error(help)
      const {root,game} = create(source,values.lang,values.name)
      console.log(JSON.stringify({project:game.title,projectId:game.id,language:game.language,root}))
      return
    }
    const platform = values.platform ?? (cmd === 'package' ? 'both' : 'metal')
    if (!['metal','web','both'].includes(platform) || (cmd === 'run' && platform === 'both')
        || ((values.smoke || values['frame-gen']) && platform !== 'metal') || (values.port !== undefined &&
          (platform !== 'web' || !/^\d+$/.test(values.port) || Number(values.port)>65535))) throw Error(help)
    const project = readProject(source ?? '.')
    if (cmd === 'diagnose') return await diagnose(project,platform,values)
    if (cmd === 'run') return await run(project,platform,values)
    const outputs = await prepare(project,targets(platform))
    console.log(JSON.stringify({project:project.game.title,projectId:project.game.id,outputs}))
  } catch (error) {
    console.error(error.message)
    process.exitCode = 1
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main()
